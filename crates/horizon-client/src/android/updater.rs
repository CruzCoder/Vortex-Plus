//! In-app GitHub release update detection and trusted browser update handoff for Android.
use serde_json::Value;
use std::{
    net::ToSocketAddrs,
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

pub const CURRENT_VERSION: &str = "1.2.0";
pub const REPO: &str = "CruzCoder/Vortex-Plus";
pub const OWNER_GITHUB_URL: &str = "https://github.com/CruzCoder";
pub const WEBSITE_DOWNLOADS_URL: &str = "https://cruzcoder.github.io/Vortex-Plus/#downloads";
pub const WEBSITE_MANIFEST_URL: &str = "https://cruzcoder.github.io/Vortex-Plus/latest-release.json";

#[derive(Clone, Debug, PartialEq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub title: String,
    pub changelog: String,
    pub download_url: Option<String>,
    pub asset_name: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available(ReleaseInfo),
    Downloading {
        progress: f32,
        downloaded: u64,
        total: u64,
    },
    Downloaded {
        path: PathBuf,
        version: String,
    },
    Error(String),
    Dismissed,
}

static HOME_DIR: OnceLock<PathBuf> = OnceLock::new();
static CACHED_PACKAGE_NAME: OnceLock<String> = OnceLock::new();
static CACHED_VERSION_NAME: OnceLock<String> = OnceLock::new();
static CACHED_DEVICE_ABIS: OnceLock<Vec<String>> = OnceLock::new();
static LAST_PERSISTED_VERSION: Mutex<String> = Mutex::new(String::new());
static STATUS: Mutex<Option<UpdateStatus>> = Mutex::new(None);
static LAST_INFO: Mutex<Option<ReleaseInfo>> = Mutex::new(None);
static CHECKING: AtomicBool = AtomicBool::new(false);
static AUTO_CHECK_STARTED: AtomicBool = AtomicBool::new(false);
static AUTO_PROMPT_ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_CHECK_UP_TO_DATE: AtomicBool = AtomicBool::new(false);
/// The APK most recently downloaded for a client, waiting for the installer.
static CLIENT_APK: Mutex<Option<PathBuf>> = Mutex::new(None);
/// `(done, total)` bytes of the client download in flight; `total == 0` when idle.
static CLIENT_TRANSFER: Mutex<(u64, u64)> = Mutex::new((0, 0));

struct PreferIpv4Resolver;
impl ureq::Resolver for PreferIpv4Resolver {
    fn resolve(&self, netloc: &str) -> std::io::Result<Vec<std::net::SocketAddr>> {
        let mut addrs: Vec<_> = netloc.to_socket_addrs()?.collect();
        // Many mobile networks hang on IPv6 AAAA records; try IPv4 addresses first.
        addrs.sort_by_key(|a| u8::from(!a.is_ipv4()));
        Ok(addrs)
    }
}

pub fn init_home(home: &Path) {
    let _ = HOME_DIR.set(home.to_path_buf());
    init_android_identity();
}

/// Captures Android `packageName`, `versionName`, and `Build.SUPPORTED_ABIS` while
/// running on the main thread (where thread-local `crate::APP` is bound) so background
/// `UpdateChecker` threads have accurate device identity.
pub fn init_android_identity() {
    #[cfg(target_os = "android")]
    {
        if CACHED_PACKAGE_NAME.get().is_none() {
            let found: Option<String> = crate::platform::with_context(|env, activity| {
                let obj = env
                    .call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])?
                    .l()?;
                if obj.is_null() {
                    return Ok(String::new());
                }
                let s: jni::objects::JString<'_> = obj.into();
                Ok(String::from(env.get_string(&s)?))
            });
            if let Some(pkg) = found
                && !pkg.trim().is_empty()
            {
                let _ = CACHED_PACKAGE_NAME.set(pkg);
            }
        }
        if CACHED_VERSION_NAME.get().is_none() {
            let found: Option<String> = crate::platform::with_context(|env, activity| {
                let obj = env
                    .call_method(activity, "versionName", "()Ljava/lang/String;", &[])?
                    .l()?;
                if obj.is_null() {
                    return Ok(String::new());
                }
                let s: jni::objects::JString<'_> = obj.into();
                Ok(String::from(env.get_string(&s)?))
            });
            if let Some(v) = found
                && !v.trim().is_empty()
            {
                let _ = CACHED_VERSION_NAME.set(v);
            }
        }
        if CACHED_DEVICE_ABIS.get().is_none() {
            let found: Option<Vec<String>> = crate::platform::with_context(|env, _activity| {
                let build_cls = env.find_class("android/os/Build")?;
                let abis_obj = env
                    .get_static_field(&build_cls, "SUPPORTED_ABIS", "[Ljava/lang/String;")?
                    .l()?;
                if abis_obj.is_null() {
                    return Ok(Vec::new());
                }
                let arr: jni::objects::JObjectArray<'_> = abis_obj.into();
                let len = env.get_array_length(&arr)?;
                let mut out = Vec::with_capacity(len.max(0) as usize);
                for i in 0..len {
                    let elem = env.get_object_array_element(&arr, i)?;
                    if !elem.is_null() {
                        let s: jni::objects::JString<'_> = elem.into();
                        if let Ok(java_str) = env.get_string(&s) {
                            out.push(String::from(java_str).to_ascii_lowercase());
                        }
                    }
                }
                Ok(out)
            });
            if let Some(abis) = found
                && !abis.is_empty()
            {
                let _ = CACHED_DEVICE_ABIS.set(abis);
            }
        }
    }
}

fn seen_version_file() -> Option<PathBuf> {
    HOME_DIR
        .get()
        .map(|h| h.join("updater-seen-version.txt"))
}

fn is_version_seen(version: &str) -> bool {
    let clean = version.trim();
    if clean.is_empty() {
        return false;
    }
    let Some(file) = seen_version_file() else {
        return false;
    };
    std::fs::read_to_string(file)
        .map(|s| s.trim() == clean)
        .unwrap_or(false)
}

fn persist_seen_version(version: &str) {
    let clean = version.trim();
    if clean.is_empty() {
        return;
    }
    {
        let mut last = LAST_PERSISTED_VERSION.lock().unwrap_or_else(|e| e.into_inner());
        if *last == clean {
            return;
        }
        *last = clean.to_owned();
    }
    if let Some(file) = seen_version_file() {
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(file, clean);
    }
}

pub fn should_auto_prompt() -> bool {
    AUTO_PROMPT_ACTIVE.load(Ordering::Relaxed)
}

pub fn mark_auto_prompt_shown() {
    if let Some(info) = last_release_info() {
        persist_seen_version(&info.version);
    }
}

pub fn last_check_up_to_date() -> bool {
    LAST_CHECK_UP_TO_DATE.load(Ordering::Relaxed)
}

pub fn last_downloaded_path() -> Option<PathBuf> {
    None
}

pub fn get_status() -> UpdateStatus {
    STATUS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or(UpdateStatus::Idle)
}

pub fn last_release_info() -> Option<ReleaseInfo> {
    LAST_INFO
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

pub fn set_status(new_status: UpdateStatus) {
    if let UpdateStatus::Available(ref info) = new_status {
        *LAST_INFO.lock().unwrap_or_else(|e| e.into_inner()) = Some(info.clone());
    }
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(new_status);
}

pub fn dismiss() {
    AUTO_PROMPT_ACTIVE.store(false, Ordering::Relaxed);
    if let Some(info) = last_release_info() {
        persist_seen_version(&info.version);
    }
    set_status(UpdateStatus::Dismissed);
}

/// Returns the installed Android `packageName` (`vp.net.voltplus` or `vp.net.voltplus.debug`).
pub fn installed_package_name() -> String {
    if let Some(pkg) = CACHED_PACKAGE_NAME.get() {
        return pkg.clone();
    }
    init_android_identity();
    if let Some(pkg) = CACHED_PACKAGE_NAME.get() {
        return pkg.clone();
    }
    "vp.net.voltplus".to_owned()
}

/// Returns the installed APK's `versionName` via Android's PackageManager, falling back to `CURRENT_VERSION`.
pub fn installed_version_name() -> String {
    if let Some(v) = CACHED_VERSION_NAME.get() {
        return v.clone();
    }
    init_android_identity();
    if let Some(v) = CACHED_VERSION_NAME.get() {
        return v.clone();
    }
    CURRENT_VERSION.to_owned()
}

/// Parses version string into numeric tuple (major, minor, patch, prerelease).
pub fn parse_version(raw: &str) -> (u32, u32, u32, u32) {
    let clean = raw.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split(&['.', '-', '+'][..]);
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let build = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch, build)
}

/// Returns true if `remote` is strictly higher than `current`.
pub fn is_newer_version(remote: &str, current: &str) -> bool {
    let current_base = if (current.contains("-debug.") || current.contains("-dev."))
        && !remote.contains("-debug.")
        && !remote.contains("-dev.")
    {
        current.split('-').next().unwrap_or(current)
    } else {
        current
    };
    parse_version(remote) > parse_version(current_base)
}

/// Queries Android's `Build.SUPPORTED_ABIS` via JNI, falling back to compile-time `target_arch`.
fn device_abis() -> Vec<String> {
    if let Some(abis) = CACHED_DEVICE_ABIS.get() {
        return abis.clone();
    }
    init_android_identity();
    if let Some(abis) = CACHED_DEVICE_ABIS.get() {
        return abis.clone();
    }
    if cfg!(target_arch = "aarch64") {
        vec!["arm64-v8a".into(), "armeabi-v7a".into()]
    } else if cfg!(target_arch = "arm") {
        vec!["armeabi-v7a".into()]
    } else if cfg!(target_arch = "x86_64") {
        vec!["x86_64".into(), "x86".into()]
    } else if cfg!(target_arch = "x86") {
        vec!["x86".into()]
    } else {
        vec!["universal".into()]
    }
}

/// Scores a release `.apk` asset filename against the current device's supported ABIs.
/// Returns `0` for any APK targeting an incompatible ABI so wrong-ABI APKs are never offered.
pub fn score_apk_for_abis(asset_name: &str, abis: &[String]) -> u32 {
    score_apk_for_abis_and_pkg(asset_name, abis, false)
}

fn score_apk_for_abis_and_pkg(asset_name: &str, abis: &[String], is_debug_pkg: bool) -> u32 {
    let lower = asset_name.to_ascii_lowercase();
    if !lower.ends_with(".apk") {
        return 0;
    }
    let asset_is_debug = lower.contains("-debug") || lower.contains(".debug") || lower.contains("_debug");
    if is_debug_pkg != asset_is_debug {
        return 0;
    }
    let has_arm64 = lower.contains("arm64-v8a") || lower.contains("arm64") || lower.contains("aarch64");
    let has_armv7 = lower.contains("armeabi-v7a") || lower.contains("armv7") || lower.contains("armeabi");
    let has_x86_64 = lower.contains("x86_64") || lower.contains("amd64");
    let has_x86 = !has_x86_64 && (lower.contains("-x86") || lower.contains("_x86") || lower.contains(".x86"));
    let is_universal = lower.contains("universal");
    let has_any_abi = has_arm64 || has_armv7 || has_x86_64 || has_x86;

    if is_universal {
        // Universal APK merges arm64-v8a + armeabi-v7a; preferred over a secondary ABI fallback,
        // while an exact primary ABI build (`100`) always wins.
        let arm_or_generic = abis.iter().any(|a| a.contains("arm")) || abis.iter().any(|a| a == "universal");
        return if arm_or_generic { 50 } else { 0 };
    }
    if !has_any_abi {
        return 10;
    }
    for (idx, abi) in abis.iter().enumerate() {
        let matched = match abi.as_str() {
            "arm64-v8a" | "aarch64" => has_arm64,
            "armeabi-v7a" | "armeabi" | "armv7" => has_armv7,
            "x86_64" | "amd64" => has_x86_64,
            "x86" | "i686" => has_x86,
            _ => false,
        };
        if matched {
            return if idx == 0 {
                100
            } else {
                30u32.saturating_sub((idx as u32) * 5)
            };
        }
    }
    0
}

/// The published APK for `name`'s project, whichever release is current — the newest asset
/// that fits this phone, with no "is it newer than what I have" filter: a player adding a
/// client wants the build, not an upgrade from a version this app happens to know.
pub fn client_release_apk(repo: &str) -> Result<(String, String, u64), String> {
    let abis = device_abis();
    let agent = ureq::AgentBuilder::new()
        .resolver(PreferIpv4Resolver)
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(15))
        .build();
    let url = format!("https://api.github.com/repos/{repo}/releases");
    let val: Value = agent
        .get(&url)
        .set("User-Agent", "VortexPlus-Android/ClientDownload")
        .set("Accept", "application/vnd.github.v3+json")
        .call()
        .map_err(|e| format!("Could not reach {repo}'s releases: {e}"))?
        .into_json()
        .map_err(|e| format!("{repo}'s release list is not JSON: {e}"))?;
    let releases = val.as_array().ok_or("The release list was empty.")?;
    for release in releases {
        if release["draft"].as_bool() == Some(true) {
            continue;
        }
        let tag = release["tag_name"].as_str().unwrap_or("").trim();
        let Some(assets) = release["assets"].as_array() else {
            continue;
        };
        let mut best: Option<(u32, &str, u64)> = None;
        for asset in assets {
            let name = asset["name"].as_str().unwrap_or("");
            let score = score_apk_for_abis(name, &abis);
            let size = asset["size"].as_u64().unwrap_or(0);
            if score > best.map_or(0, |(s, _, _)| s) {
                best = Some((score, name, size));
            }
        }
        if let Some((_, asset_name, size)) = best {
            let url = format!("https://github.com/{repo}/releases/download/{tag}/{asset_name}");
            return Ok((tag.to_owned(), url, size));
        }
    }
    Err(format!("{repo} has no Android APK published yet."))
}

/// The GitHub repository whose releases carry `name`'s APK, when the client publishes one on
/// GitHub. A client whose builds live only on its own site or the Play Store has no entry here.
pub fn client_apk_source(name: &str) -> Option<&'static str> {
    match name {
        "Amethyst Android" => Some("AngelAuraMC/Amethyst-Android"),
        "Zalith Launcher 2" => Some("ZalithLauncher/ZalithLauncher2"),
        "Fold Craft Launcher" => Some("FCL-Team/FoldCraftLauncher"),
        // RK Client's page is a GitHub profile, not a release repo; Flarial, Atlas and Phoenix
        // ship through the Play Store or their own site, which the sheet's links open.
        _ => None,
    }
}

/// Downloads an APK into the app's private storage and returns its path. The bytes come from
/// the project's own release page over https; the file is only ever offered to Android's
/// package installer (the player confirms), never run or repacked.
pub fn download_client_apk(url: &str, file_name: &str) -> Result<PathBuf, String> {
    if !url.starts_with("https://github.com/") {
        return Err("Only a GitHub release URL can be downloaded.".into());
    }
    let safe: String = file_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' })
        .collect();
    // The same private home the game uses for its saves: app-private on Android, so no other
    // app can read the download, and the installer reaches it only through the read grant.
    let dir = horizon_client_render::logging::private_home().join("client-downloads");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the download folder: {e}"))?;
    let path = dir.join(if safe.is_empty() { "client.apk".to_owned() } else { safe });
    std::thread::Builder::new()
        .name("ClientDownload".into())
        .spawn(move || {
            let result = (|| -> Result<(), String> {
                let body = ureq::AgentBuilder::new()
                    .resolver(PreferIpv4Resolver)
                    .timeout_connect(Duration::from_secs(15))
                    .timeout_read(Duration::from_secs(120))
                    .build()
                    .get(&url)
                    .set("User-Agent", "VortexPlus-Android/ClientDownload")
                    .call()
                    .map_err(|e| format!("The download failed: {e}"))?;
                let total = body
                    .header("Content-Length")
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
                let part = path.with_extension("apk.part");
                let mut file = std::fs::File::create(&part)
                    .map_err(|e| format!("Could not write the APK: {e}"))?;
                let mut reader = body.into_reader();
                let mut buffer = vec![0u8; 64 * 1024];
                let mut done = 0u64;
                set_transfer(done, total);
                loop {
                    use std::io::{Read, Write};
                    let read = reader.read(&mut buffer).map_err(|e| format!("Transfer broke: {e}"))?;
                    if read == 0 {
                        break;
                    }
                    file.write_all(&buffer[..read]).map_err(|e| format!("Could not write the APK: {e}"))?;
                    done += read as u64;
                    set_transfer(done, total.max(done));
                }
                file.flush().map_err(|e| format!("Could not finish the APK: {e}"))?;
                drop(file);
                // An APK is a zip: the first bytes are its signature, not HTML or a redirect.
                let head = std::fs::read(&part).map_err(|e| format!("Could not read the APK: {e}"))?;
                if head.len() < 22 || &head[..2] != b"PK" {
                    let _ = std::fs::remove_file(&part);
                    return Err("What arrived is not an APK. Try the project's page instead.".into());
                }
                std::fs::rename(&part, &path).map_err(|e| format!("Could not keep the APK: {e}"))?;
                Ok(())
            })();
            match result {
                Ok(()) => {
                    *CLIENT_APK.lock().unwrap_or_else(|e| e.into_inner()) = Some(path.clone());
                    log::info!("Client APK ready at {}", path.display());
                }
                Err(error) => {
                    log::warn!("Client APK download failed: {error}");
                    *CLIENT_APK.lock().unwrap_or_else(|e| e.into_inner()) = None;
                }
            }
            set_transfer(0, 0);
        })
        .map_err(|e| format!("Could not start the download: {e}"))?;
    Ok(path)
}

/// The last client APK that finished downloading, for the installer.
pub fn client_apk_ready() -> Option<PathBuf> {
    CLIENT_APK.lock().ok().and_then(|slot| slot.clone())
}

fn set_transfer(done: u64, total: u64) {
    if let Ok(mut slot) = CLIENT_TRANSFER.lock() {
        *slot = (done, total);
    }
}

/// `(bytes done, bytes total)` of the download in flight; `(0, 0)` when there is none.
pub fn client_transfer_state() -> (u64, u64) {
    CLIENT_TRANSFER.lock().map(|slot| *slot).unwrap_or((0, 0))
}

/// Hands a finished APK to Android's package installer. The player still confirms the install;
/// this app never installs anything silently.
pub fn install_client_apk(path: &Path) -> bool {
    #[cfg(target_os = "android")]
    {
        let shown: Option<bool> = crate::platform::with_context(|env, activity| {
            let path_str = env.new_string(path.to_string_lossy())?;
            let cls = env.get_object_class(activity)?;
            let val = env.call_static_method(
                &cls,
                "installApk",
                "(Landroid/content/Context;Ljava/lang/String;)Z",
                &[
                    jni::objects::JValue::Object(activity),
                    jni::objects::JValue::Object(&path_str.into()),
                ],
            )?;
            Ok(val.z().unwrap_or(false))
        });
        shown.unwrap_or(false)
    }
    #[cfg(not(target_os = "android"))]
    {
        log::info!("Would install {}", path.display());
        true
    }
}

fn parse_github_release_json(
    val: &Value,
    installed_ver: &str,
    abis: &[String],
    is_debug_pkg: bool,
) -> Option<ReleaseInfo> {
    if val["draft"].as_bool() == Some(true) || val["prerelease"].as_bool() == Some(true) {
        return None;
    }

    let tag = val["tag_name"].as_str().unwrap_or("").trim().to_owned();
    let name = val["name"].as_str().unwrap_or(&tag).trim().to_owned();
    let changelog = val["body"]
        .as_str()
        .unwrap_or("New release with improvements and fixes.")
        .trim()
        .to_owned();

    let remote_ver = tag.trim_start_matches('v').trim_start_matches('V');
    if remote_ver.is_empty() || !is_newer_version(remote_ver, installed_ver) {
        return None;
    }

    let mut download_url = None;
    let mut asset_name = String::new();
    let mut size_bytes = 0u64;

    if let Some(assets) = val["assets"].as_array() {
        let mut best_score = 0u32;
        for asset in assets {
            let a_name = asset["name"].as_str().unwrap_or("");
            let Some(a_url) = asset["browser_download_url"].as_str() else {
                continue;
            };
            if !a_url.starts_with(&format!("https://github.com/{REPO}/")) {
                continue;
            }
            let score = score_apk_for_abis_and_pkg(a_name, abis, is_debug_pkg);
            if score > best_score {
                best_score = score;
                asset_name = a_name.to_owned();
                download_url = Some(a_url.to_owned());
                size_bytes = asset["size"].as_u64().unwrap_or(0);
            }
        }
    }

    download_url.as_ref()?;
    Some(ReleaseInfo {
        version: remote_ver.to_owned(),
        tag_name: tag,
        title: name,
        changelog,
        download_url,
        asset_name,
        size_bytes,
    })
}

fn parse_pages_manifest_json(
    val: &Value,
    installed_ver: &str,
    abis: &[String],
    is_debug_pkg: bool,
) -> Option<ReleaseInfo> {
    if is_debug_pkg {
        return None;
    }
    if val["status"].as_str() != Some("ready") {
        return None;
    }
    let tag = val["tag_name"].as_str().unwrap_or("").trim().to_owned();
    let version = val["version"]
        .as_str()
        .unwrap_or(&tag)
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V')
        .to_owned();
    if tag.is_empty() || version.is_empty() || !is_newer_version(&version, installed_ver) {
        return None;
    }
    let title = val["name"].as_str().unwrap_or(&tag).trim().to_owned();
    let changelog = val["notes"]
        .as_str()
        .unwrap_or("New release available.")
        .trim()
        .to_owned();
    let assets_obj = val["assets"].as_object()?;
    let mut best_score = 0u32;
    let mut best_name = String::new();
    let mut best_size = 0u64;
    for (_key, entry) in assets_obj {
        let Some(filename) = entry["filename"].as_str() else {
            continue;
        };
        let score = score_apk_for_abis_and_pkg(filename, abis, is_debug_pkg);
        if score > best_score {
            best_score = score;
            best_name = filename.to_owned();
            best_size = entry["size_bytes"].as_u64().unwrap_or(0);
        }
    }
    if best_score == 0 || best_name.is_empty() {
        return None;
    }
    let download_url = format!("https://github.com/{REPO}/releases/download/{tag}/{best_name}");
    Some(ReleaseInfo {
        version,
        tag_name: tag,
        title,
        changelog,
        download_url: Some(download_url),
        asset_name: best_name,
        size_bytes: best_size,
    })
}

/// Fetches the latest published GitHub Release (never drafts or prereleases) and selects
/// the best ABI-compatible APK asset for the currently installed package identity.
/// Falls back to the Vortex+ Pages release manifest if GitHub API is rate-limited.
pub fn check_for_update() -> Result<Option<ReleaseInfo>, String> {
    let installed_ver = installed_version_name();
    let is_debug_pkg = installed_package_name().ends_with(".debug");
    let abis = device_abis();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let agent = ureq::AgentBuilder::new()
        .resolver(PreferIpv4Resolver)
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(12))
        .build();
    match agent
        .get(&url)
        .set("User-Agent", &format!("VortexPlus-Android/{installed_ver}"))
        .set("Accept", "application/vnd.github.v3+json")
        .call()
    {
        Ok(resp) => {
            let val: Value = resp
                .into_json()
                .map_err(|e| format!("Invalid release JSON response: {e}"))?;
            Ok(parse_github_release_json(&val, &installed_ver, &abis, is_debug_pkg))
        }
        Err(api_err) => {
            if let Ok(pages_resp) = agent
                .get(WEBSITE_MANIFEST_URL)
                .set("User-Agent", &format!("VortexPlus-Android/{installed_ver}"))
                .call()
                && let Ok(val) = pages_resp.into_json::<Value>()
            {
                return Ok(parse_pages_manifest_json(
                    &val,
                    &installed_ver,
                    &abis,
                    is_debug_pkg,
                ));
            }
            match api_err {
                ureq::Error::Status(404, _) => Err("No published releases found yet.".to_owned()),
                other => Err(format!("Could not reach GitHub Releases: {other}")),
            }
        }
    }
}

/// One downloadable build of a third-party client: the project's own release page (never a
/// download of ours) and whether this device can install it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientBuild {
    pub name: String,
    pub page: &'static str,
    /// Every build the project publishes for phones, the page's own link included.
    pub links: Vec<(&'static str, &'static str)>,
    /// The phone's own architecture, in the words the page uses (e.g. "arm64-v8a").
    pub abi: String,
    /// The Android version the project asks for, when it says so.
    pub min_android: &'static str,
}

/// Builds for a client by its name on the Clients page (`None` when that client has no
/// downloadable Android build of its own: desktop-only entries, and the launcher's own extras).
///
/// The links are the projects' own release pages and the Play Store listings their sites point
/// at. Vortex+ opens them in the browser; it never hosts, mirrors or repackages any of them, so
/// what a player installs is exactly what the project published.
pub fn client_builds(name: &str) -> Option<ClientBuild> {
    let abi = device_abis().first().cloned().unwrap_or_else(|| "arm64-v8a".into());
    let (page, links, min_android): (&'static str, &[(&'static str, &'static str)], &'static str) =
        match name {
            "Amethyst Android" => (
                "https://github.com/AngelAuraMC/Amethyst-Android",
                &[
                    ("Latest release (APK)", "https://github.com/AngelAuraMC/Amethyst-Android/releases/latest"),
                    ("All releases", "https://github.com/AngelAuraMC/Amethyst-Android/releases"),
                ],
                "8.0",
            ),
            "Zalith Launcher 2" => (
                "https://zalithlauncher.cn",
                &[
                    ("Official download page", "https://zalithlauncher.cn"),
                    ("Source and releases", "https://github.com/ZalithLauncher/ZalithLauncher2/releases"),
                ],
                "8.0",
            ),
            "Fold Craft Launcher" => (
                "https://fcl-team.github.io/en/download",
                &[
                    ("Downloads by device", "https://fcl-team.github.io/en/download"),
                    ("Source and releases", "https://github.com/FCL-Team/FoldCraftLauncher/releases"),
                ],
                "8.0",
            ),
            "Phoenix Mobile" => (
                "https://phoenixclient.ir/en",
                &[("Phoenix Mobile (alpha)", "https://phoenixclient.ir/en")],
                "9.0",
            ),
            "RK Client" => (
                "https://github.com/rkmc-gamerz",
                &[("Project page", "https://github.com/rkmc-gamerz")],
                "8.0",
            ),
            "Flarial Client" => (
                "https://flarial.xyz",
                &[
                    ("Flarial for Android", "https://flarial.xyz"),
                    ("Play Store listing", "https://play.google.com/store/apps/details?id=com.flarial.client"),
                ],
                "9.0",
            ),
            "Atlas Client" => (
                "https://atlasclient.net",
                &[
                    ("Play Store listing", "https://play.google.com/store/apps/details?id=net.atlasclient.atlaspe"),
                    ("Site downloads", "https://atlasclient.net"),
                ],
                "9.0",
            ),
            _ => return None,
        };
    Some(ClientBuild {
        name: name.to_owned(),
        page,
        links: links.to_vec(),
        abi,
        min_android,
    })
}

/// Opens a client's build page in Android's browser/Play Store. Only the links this file holds
/// for the catalogue's own clients are accepted, so no caller can hand it an arbitrary URL.
pub fn open_client_build(name: &str, url: &str) -> bool {
    let Some(build) = client_builds(name) else {
        return false;
    };
    let allowed = build.page == url || build.links.iter().any(|(_, link)| *link == url);
    if !allowed {
        log::warn!("Refused to open a client build link outside the catalogue: {url}");
        return false;
    }
    // The projects' own sites, their release pages and the Play Store listings. Only the URLs
    // this file holds for the catalogue are ever handed to the opener.
    #[cfg(target_os = "android")]
    {
        crate::platform::open_url(url)
    }
    #[cfg(not(target_os = "android"))]
    {
        log::info!("Would open client build: {url}");
        true
    }
}

/// Automatic startup/in-game check: runs at most once per process and only raises
/// the auto-popup once per remote release version.
pub fn check_in_background() {
    init_android_identity();
    if AUTO_CHECK_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    run_check(true);
}

/// Manual check from Settings -> About: always queries GitHub and surfaces the
/// result inline without triggering an unexpected popup.
pub fn check_manual_in_background() {
    init_android_identity();
    run_check(false);
}

fn run_check(auto_prompt: bool) {
    if CHECKING.swap(true, Ordering::SeqCst) {
        return;
    }
    if !auto_prompt {
        LAST_CHECK_UP_TO_DATE.store(false, Ordering::Relaxed);
        set_status(UpdateStatus::Checking);
    }
    std::thread::Builder::new()
        .name("UpdateChecker".into())
        .spawn(move || {
            match check_for_update() {
                Ok(Some(info)) => {
                    log::info!("New update available: {}", info.version);
                    LAST_CHECK_UP_TO_DATE.store(false, Ordering::Relaxed);
                    let already_seen = is_version_seen(&info.version);
                    if auto_prompt && !already_seen {
                        AUTO_PROMPT_ACTIVE.store(true, Ordering::Relaxed);
                    }
                    set_status(UpdateStatus::Available(info));
                }
                Ok(None) => {
                    log::info!("Vortex+ is up to date ({})", installed_version_name());
                    *LAST_INFO.lock().unwrap_or_else(|e| e.into_inner()) = None;
                    AUTO_PROMPT_ACTIVE.store(false, Ordering::Relaxed);
                    if !auto_prompt {
                        LAST_CHECK_UP_TO_DATE.store(true, Ordering::Relaxed);
                    }
                    set_status(UpdateStatus::Idle);
                }
                Err(err) => {
                    log::warn!("Update check failed: {err}");
                    if !auto_prompt {
                        set_status(UpdateStatus::Error(err));
                    }
                }
            }
            CHECKING.store(false, Ordering::SeqCst);
        })
        .ok();
}

fn open_trusted_update_url(url: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        let opened: Option<bool> = crate::platform::with_context(|env, activity| {
            let j_url = env.new_string(url)?;
            let cls = env.get_object_class(activity)?;
            let val = env.call_static_method(
                &cls,
                "openUpdateUrl",
                "(Landroid/content/Context;Ljava/lang/String;)Z",
                &[
                    jni::objects::JValue::Object(activity),
                    jni::objects::JValue::Object(&j_url.into()),
                ],
            )?;
            Ok(val.z().unwrap_or(false))
        });
        opened.unwrap_or(false)
    }
    #[cfg(not(target_os = "android"))]
    {
        log::info!("Would open trusted update URL: {url}");
        true
    }
}

/// Hands off the update to the user's browser on the official GitHub Release or
/// Vortex+ website so the app itself never requests `REQUEST_INSTALL_PACKAGES`.
pub fn download_and_install_in_background(info: ReleaseInfo, home: PathBuf) {
    init_home(&home);
    persist_seen_version(&info.version);

    let url = info
        .download_url
        .clone()
        .filter(|u| {
            u.starts_with(&format!("https://github.com/{REPO}/"))
                || u.starts_with("https://cruzcoder.github.io/Vortex-Plus/")
        })
        .unwrap_or_else(|| WEBSITE_DOWNLOADS_URL.to_owned());

    if open_trusted_update_url(&url) {
        AUTO_PROMPT_ACTIVE.store(false, Ordering::Relaxed);
        *LAST_INFO.lock().unwrap_or_else(|e| e.into_inner()) = Some(info);
        set_status(UpdateStatus::Dismissed);
    } else {
        set_status(UpdateStatus::Error(
            "Could not open browser for update. Visit cruzcoder.github.io/Vortex-Plus".into(),
        ));
    }
}

/// Re-opens the official update URL when an already-seen release action is triggered.
pub fn trigger_install(_apk_path: &Path) {
    let url = last_release_info()
        .and_then(|info| info.download_url)
        .filter(|u| {
            u.starts_with(&format!("https://github.com/{REPO}/"))
                || u.starts_with("https://cruzcoder.github.io/Vortex-Plus/")
        })
        .unwrap_or_else(|| WEBSITE_DOWNLOADS_URL.to_owned());

    if open_trusted_update_url(&url) {
        AUTO_PROMPT_ACTIVE.store(false, Ordering::Relaxed);
        set_status(UpdateStatus::Dismissed);
    } else {
        set_status(UpdateStatus::Error(
            "Could not open browser for update. Visit cruzcoder.github.io/Vortex-Plus".into(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_android_client_has_builds_and_desktop_ones_do_not() {
        for (_, client) in horizon_client::client_catalog::clients::rows_where(Some(true)) {
            let build = client_builds(client.name)
                .unwrap_or_else(|| panic!("{} has no builds", client.name));
            assert!(!build.links.is_empty(), "{} has no link", client.name);
            // Every link is https and is one of the project's own pages.
            for (label, url) in &build.links {
                assert!(url.starts_with("https://"), "{}: {label} {url}", client.name);
            }
            assert_eq!(build.page, client.url, "{}: sheet page is the card's", client.name);
        }
        // A desktop-only client has no phone builds, and an unknown name is refused.
        assert!(client_builds("Lunar Client").is_none());
        assert!(client_builds("Nobody's Client").is_none());
        assert!(!open_client_build("Lunar Client", "https://www.lunarclient.com"));
        assert!(!open_client_build(
            "Amethyst Android",
            "https://example.com/not-a-project-page"
        ));
    }

    #[test]
    fn the_launcher_only_opens_this_repositorys_own_urls() {
        let pages = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../packaging/android/java/dev/horizon/android/HorizonActivity.java"
        ))
        .unwrap();
        // The Java guard and this file agree on the repository the builds come from.
        assert!(pages.contains("https://github.com/CruzCoder/Vortex-Plus/"));
        assert!(pages.contains("https://cruzcoder.github.io/Vortex-Plus/"));
        assert!(!pages.contains("decreased890-del"));
        assert_eq!(REPO, "CruzCoder/Vortex-Plus");
    }

    #[test]
    fn version_parsing_and_comparison() {
        assert_eq!(parse_version("1.0"), (1, 0, 0, 0));
        assert_eq!(parse_version("1.0.0"), (1, 0, 0, 0));
        assert_eq!(parse_version("v1.0.1"), (1, 0, 1, 0));
        assert_eq!(parse_version("1.2.3-dev.4"), (1, 2, 3, 4));

        assert!(is_newer_version("1.0.1", "1.0"));
        assert!(is_newer_version("v1.1.0", "1.0.0"));
        assert!(is_newer_version("2.0.0", "1.9.9"));
        assert!(is_newer_version("1.0.1", "1.0-debug.66.734d3d5"));
        assert!(!is_newer_version("1.0", "1.0-debug.66.734d3d5"));
        assert!(!is_newer_version("1.0.0", "1.0.0"));
        assert!(!is_newer_version("0.9.9", "1.0.0"));
    }

    #[test]
    fn abi_and_package_matching_rejects_mismatched_builds() {
        let abis = vec!["arm64-v8a".to_owned(), "armeabi-v7a".to_owned()];
        assert_eq!(score_apk_for_abis_and_pkg("Vortex-Plus.245.abc-arm64-v8a.apk", &abis, false), 100);
        assert_eq!(score_apk_for_abis_and_pkg("Vortex-Plus-Debug.66.abc-arm64-v8a.apk", &abis, false), 0);
        assert_eq!(score_apk_for_abis_and_pkg("Vortex-Plus-Debug.66.abc-arm64-v8a.apk", &abis, true), 100);
        assert_eq!(score_apk_for_abis_and_pkg("Vortex-Plus.245.abc-arm64-v8a.apk", &abis, true), 0);
    }

    #[test]
    fn pages_manifest_fallback_selects_matching_release_apk() {
        let abis = vec!["arm64-v8a".to_owned(), "armeabi-v7a".to_owned()];
        let val = serde_json::json!({
            "status": "ready",
            "tag_name": "v1.2",
            "version": "1.2",
            "name": "Vortex+ 1.2",
            "notes": "Bug fixes",
            "assets": {
                "arm64": { "filename": "Vortex-Plus-arm64-v8a.apk", "size_bytes": 59_000_000 },
                "armv7": { "filename": "Vortex-Plus-armeabi-v7a.apk", "size_bytes": 54_000_000 },
                "universal": { "filename": "Vortex-Plus-universal.apk", "size_bytes": 99_000_000 }
            }
        });
        let info = parse_pages_manifest_json(&val, "1.0", &abis, false).expect("release parsed");
        assert_eq!(info.version, "1.2");
        assert_eq!(info.asset_name, "Vortex-Plus-arm64-v8a.apk");
        assert_eq!(
            info.download_url.as_deref(),
            Some("https://github.com/CruzCoder/Vortex-Plus/releases/download/v1.2/Vortex-Plus-arm64-v8a.apk")
        );
        assert!(parse_pages_manifest_json(&val, "1.2", &abis, false).is_none());
        assert!(parse_pages_manifest_json(&val, "1.0", &abis, true).is_none());
    }
}
