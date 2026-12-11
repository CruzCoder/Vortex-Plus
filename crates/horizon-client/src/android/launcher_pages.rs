use super::*;
use crate::catalog::SettingsCategory;
use horizon_client::{
    gfx::Renderer,
    osk::Output,
    ui_theme::{Icon, color},
};
use std::sync::atomic::Ordering;
use winit::{
    event::{KeyEvent, Touch},
    keyboard::{KeyCode, PhysicalKey},
};

thread_local! {
    static ACTIVE_SLIDER_DRAG: std::cell::Cell<Option<(Action, f32, f32)>> = const { std::cell::Cell::new(None) };
    static SLIDER_TRACK_TARGETS: std::cell::RefCell<Vec<([f32; 4], Action, f32, f32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Centralized dynamic theme accessors backed by `horizon_client::ui_theme::active_theme()`.
#[inline]
fn my3_bg() -> u32 {
    horizon_client::ui_theme::active_theme().bg_solid
}
#[inline]
fn my3_surface() -> u32 {
    horizon_client::ui_theme::active_theme().surface
}
#[inline]
fn my3_card_bg() -> u32 {
    horizon_client::ui_theme::active_theme().surface_dim
}
#[inline]
fn my3_card_border() -> u32 {
    color::with_alpha(horizon_client::ui_theme::active_theme().border, 0.42)
}
#[inline]
fn my3_surface_high() -> u32 {
    horizon_client::ui_theme::active_theme().surface_bright
}
#[inline]
fn my3_border() -> u32 {
    color::with_alpha(horizon_client::ui_theme::active_theme().border, 0.52)
}
#[inline]
fn my3_nav_active() -> u32 {
    horizon_client::ui_theme::active_theme().surface_selected
}
#[inline]
fn my3_accent() -> u32 {
    horizon_client::ui_theme::active_theme().accent
}
#[inline]
fn my3_accent_soft() -> u32 {
    horizon_client::ui_theme::active_theme().accent_soft
}
#[inline]
fn my3_on_accent() -> u32 {
    horizon_client::ui_theme::active_theme().on_accent
}
#[inline]
fn my3_track() -> u32 {
    horizon_client::ui_theme::active_theme().surface_dim
}
#[inline]
fn my3_pause_bg() -> u32 {
    horizon_client::ui_theme::active_theme().surface_bright
}
#[inline]
fn my3_cancel_bg() -> u32 {
    color::with_alpha(horizon_client::ui_theme::active_theme().danger, 0.28)
}
#[inline]
fn my3_text() -> u32 {
    horizon_client::ui_theme::active_theme().text_primary
}
#[inline]
fn my3_muted() -> u32 {
    horizon_client::ui_theme::active_theme().text_muted
}

/// Smooth 60fps UI animation state across navigation, pages, accordions, theme previews, progress bars, and modals.
/// Automatically respects `motion::reduced_motion()` on low-end Android hardware.
/// Width of the brand pill in the top left: the V mark, the name and the build line.
const BRAND_W: f32 = 178.0;
/// Width of a section pill in the right-hand dock.
const DOCK_W: f32 = 150.0;
/// The Winter Event's snowfall seed: one flurry, the same on every phone and every launch.
const SNOW_SEED: u64 = 0x5749_4E54_4552_2026;

pub(crate) struct AnimState {
    pub last_tick: std::time::Instant,
    pub last_page: Page,
    pub last_category: SettingsCategory,
    pub last_has_modal: bool,
    pub nav_pill_y: f32,
    pub nav_pill_vel: f32,
    pub target_nav_y: f32,
    pub page_fade: f32,
    pub page_slide: f32,
    pub sub_tab_t: f32,
    pub toast_anim: f32,
    /// The status line the toast is showing, and how long it has been up. A note stays a few
    /// seconds and then leaves, so one page's message cannot sit over the next.
    pub toast_text: String,
    pub toast_hold: f32,
    /// The status line already raised, so a note is shown once when it is set rather than for as
    /// long as the page keeps it.
    pub status_seen: String,
    pub suppress_status_once: bool,
    pub progress_smooth: f32,
    pub modal_anim: f32,
    pub shimmer_phase: f32,
    pub section_expand: [f32; 3],
    pub theme_pulse: f32,
    pub intro_start: Option<std::time::Instant>,
    pub intro_elapsed: f32,
    pub intro_done: bool,
    pub reveal_start: Option<std::time::Instant>,
    pub switches: std::collections::HashMap<String, f32>,
    pub scene_offset: [f32; 2],
    pub scene_shift: f32,
    /// Seconds the music page has been open, for its cards' entrance. Reset when it opens.
    pub music_age: f32,
    /// A free-running clock the page's breathing glow reads; it never resets.
    pub music_clock: f32,
    /// The Winter Event's snowfall: seeded once, stepped only while the event is on.
    pub snow: Option<horizon_client::launcher_fx::Snow>,
    /// The last screen size the scene was drawn at, so the snow can be seeded to it.
    pub scene_size: [f32; 2],
    /// The last frame's delta, clamped, for effects that step outside `step` (the snow).
    pub last_tick_dt: f32,
    /// Whether the snow is falling: a page with weather is never a static page.
    pub snow_on: bool,
    /// Seconds since the launcher first drew a frame. The deferred startup work is timed from
    /// it, so the launcher's first seconds belong to drawing rather than to decoding.
    pub up_for: f32,
    /// The launcher's own frame times and what they say about this phone. Fed on every drawn
    /// frame; only Auto reads it.
    pub frame_window: horizon_client::launcher_profile::FrameWindow,
    /// What Auto would pick from the last measurement, refreshed a few times a second.
    pub tier: horizon_client::launcher_profile::AutoTier,
    /// How many times the pacer has asked for a wait, so Auto's own rest can be told apart
    /// from the pacer's.
    pub tier_samples: u32,
    /// Set while the music page is drawn settled (paused, entrance over, Auto asked for it), so
    /// the page is not treated as a moving page.
    pub music_settled: bool,
}

impl Default for AnimState {
    fn default() -> Self {
        Self {
            last_tick: std::time::Instant::now(),
            last_page: Page::Play,
            last_category: SettingsCategory::Overview,
            last_has_modal: false,
            nav_pill_y: 62.0,
            nav_pill_vel: 0.0,
            target_nav_y: 62.0,
            page_fade: 1.0,
            page_slide: 0.0,
            sub_tab_t: 1.0,
            toast_anim: 1.0,
            toast_text: String::new(),
            toast_hold: 0.0,
            status_seen: String::new(),
            suppress_status_once: false,
            progress_smooth: 0.0,
            modal_anim: 0.0,
            shimmer_phase: 0.0,
            section_expand: [0.0; 3],
            theme_pulse: 1.0,
            intro_start: Some(std::time::Instant::now()),
            intro_elapsed: 0.0,
            intro_done: false,
            reveal_start: None,
            switches: std::collections::HashMap::new(),
            scene_offset: [0.0; 2],
            scene_shift: 0.0,
            music_age: 0.0,
            music_clock: 0.0,
            snow: None,
            scene_size: [0.0, 0.0],
            last_tick_dt: 0.0,
            snow_on: false,
            up_for: 0.0,
            frame_window: horizon_client::launcher_profile::FrameWindow::default(),
            tier: horizon_client::launcher_profile::AutoTier::Full,
            tier_samples: 0,
            music_settled: false,
        }
    }
}

impl AnimState {
    pub fn step(
        &mut self,
        page: Page,
        category: SettingsCategory,
        target_nav_y: f32,
        has_modal: bool,
        sections: [bool; 3],
    ) {
        let now = std::time::Instant::now();
        let intro_t0 = *self.intro_start.get_or_insert(now);
        self.intro_elapsed = now.duration_since(intro_t0).as_secs_f32();
        let raw_dt = now
            .duration_since(self.last_tick)
            .as_secs_f32()
            .clamp(0.001, 0.08);
        self.last_tick = now;
        self.last_tick_dt = raw_dt;
        // The startup clock runs from the first frame the launcher draws, not from `new`, so a
        // slow first launch cannot spend the deferral before there is anything to show. It is
        // advanced before the reduced-motion early return, so deferred work still starts.
        self.up_for += raw_dt;
        self.target_nav_y = target_nav_y;

        if horizon_client::ui_theme::motion::reduced_motion() {
            self.intro_done = true;
            self.last_page = page;
            self.last_category = category;
            self.last_has_modal = has_modal;
            self.nav_pill_y = target_nav_y;
            self.page_fade = 1.0;
            self.page_slide = 0.0;
            self.modal_anim = if has_modal { 1.0 } else { 0.0 };
            self.theme_pulse = 1.0;
            for i in 0..3 {
                self.section_expand[i] = if sections[i] { 1.0 } else { 0.0 };
            }
            return;
        }

        let page_changed =
            page != self.last_page || (page == Page::Settings && category != self.last_category);
        let modal_changed = has_modal != self.last_has_modal;
        self.last_has_modal = has_modal;

        if page_changed {
            self.last_page = page;
            self.last_category = category;
            self.page_fade = 0.0;
            self.page_slide = 18.0;
            self.toast_hold = 0.0;
            self.toast_anim = 0.0;
            self.suppress_status_once = true;
        }
        if modal_changed && has_modal {
            self.modal_anim = 0.0;
        }

        // Clamp first transition frame dt to 16ms so an idle gap before a tap never
        // consumes most of the entrance animation before the first frame renders.
        let dt = if page_changed || modal_changed {
            raw_dt.min(0.016)
        } else {
            raw_dt
        };

        let speed = (dt * 14.0).min(1.0);
        horizon_client::ui_theme::motion::step_spring_damper(
            &mut self.nav_pill_y,
            &mut self.nav_pill_vel,
            target_nav_y,
            380.0,
            26.0,
            dt,
        );
        self.page_fade = (self.page_fade + dt * 7.5).min(1.0);
        self.page_slide *= (1.0 - speed).max(0.0);
        self.sub_tab_t = (self.sub_tab_t + dt * 7.0).min(1.0);
        if self.toast_hold > 0.0 {
            self.toast_hold -= dt;
            self.toast_anim = (self.toast_anim + dt * 6.5).min(1.0);
        } else {
            self.toast_anim = (self.toast_anim - dt * 3.2).max(0.0);
        }
        let modal_target = if has_modal { 1.0 } else { 0.0 };
        self.modal_anim += (modal_target - self.modal_anim) * (dt * 14.0).min(1.0);
        self.theme_pulse = (self.theme_pulse + dt * 6.5).min(1.0);
        for i in 0..3 {
            let target = if sections[i] { 1.0 } else { 0.0 };
            self.section_expand[i] += (target - self.section_expand[i]) * (dt * 14.0).min(1.0);
        }
        self.shimmer_phase = (self.shimmer_phase + dt * 0.95) % 1.0;
        // Auto reads the window a few times a second rather than every frame: the readout and
        // the tier should not flicker on one slow frame.
        self.tier_samples = self.tier_samples.wrapping_add(1);
        if self.tier_samples % 15 == 0 {
            self.tier = horizon_client::launcher_profile::tier_for(
                self.frame_window.mean_ms(),
                self.frame_window.p95_ms(),
            );
        }
        self.music_clock += dt;
        if page == Page::Music {
            self.music_age += dt;
        } else {
            self.music_age = 0.0;
        }
    }

    /// Raises the status toast for `text` and keeps it up for four seconds.
    pub fn toast(&mut self, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        if self.toast_text != text {
            self.toast_text.clear();
            self.toast_text.push_str(text);
            self.toast_anim = 0.0;
        }
        self.toast_hold = 4.0;
    }

    pub fn trigger_page_transition(&mut self) {
        if !horizon_client::ui_theme::motion::reduced_motion() {
            self.last_tick = std::time::Instant::now();
            self.page_fade = 0.0;
            self.page_slide = 18.0;
        }
    }

    pub fn trigger_theme_pulse(&mut self) {
        if !horizon_client::ui_theme::motion::reduced_motion() {
            self.last_tick = std::time::Instant::now();
            self.theme_pulse = 0.0;
        }
    }

    pub fn step_switch(&mut self, key: &str, on: bool, dt: f32) -> f32 {
        if horizon_client::ui_theme::motion::reduced_motion() {
            return if on { 1.0 } else { 0.0 };
        }
        let target = if on { 1.0 } else { 0.0 };
        let entry = self.switches.entry(key.to_string()).or_insert(target);
        if (*entry - target).abs() > 0.001 {
            *entry += (target - *entry) * (dt * 16.0).min(1.0);
            if (*entry - target).abs() < 0.005 {
                *entry = target;
            }
        }
        *entry
    }

    pub fn is_active(&self) -> bool {
        if !self.intro_done || self.reveal_start.is_some_and(|t| t.elapsed().as_secs_f32() < 1.6) {
            return true;
        }
        if horizon_client::ui_theme::motion::reduced_motion() {
            return false;
        }
        self.page_fade < 0.99
            || self.page_slide.abs() > 0.35
            || (self.scene_shift - if self.last_page == Page::Play { 0.0 } else { 1.0 }).abs() > 0.005
            || (self.nav_pill_y - self.target_nav_y).abs() > 0.25
            || self.nav_pill_vel.abs() > 0.5
            || self.sub_tab_t < 0.99
            || self.toast_anim < 0.99
            || (self.modal_anim > 0.01 && self.modal_anim < 0.99)
            || self.theme_pulse < 0.99
            || self.section_expand.iter().any(|v| *v > 0.01 && *v < 0.99)
            || self.switches.values().any(|v| *v > 0.005 && *v < 0.995)
            // Falling snow redraws the page every frame; a still field does not.
            || (self.snow_on && !horizon_client::ui_theme::motion::reduced_motion())
            // The music page breathes while it is open, unless it has settled: then the page
            // may rest and only a tap brings it back.
            || (self.last_page == Page::Music && !self.music_settled)
    }
}

pub(crate) struct DashboardTutorial {
    pub active: bool,
    pub started: bool,
    pub closing: bool,
    pub step: usize,
    pub alpha: f32,
    pub card_t: f32,
    pub card_vel: f32,
    pub spot_rect: [f32; 4],
    pub spot_vel: [f32; 4],
    pub pulse_t: f32,
    pub skip_rect: [f32; 4],
    pub last_tick: std::time::Instant,
}

impl Default for DashboardTutorial {
    fn default() -> Self {
        Self {
            active: false,
            started: false,
            closing: false,
            step: 0,
            alpha: 0.0,
            card_t: 0.0,
            card_vel: 0.0,
            spot_rect: [0.0; 4],
            spot_vel: [0.0; 4],
            pulse_t: 0.0,
            skip_rect: [0.0; 4],
            last_tick: std::time::Instant::now(),
        }
    }
}

impl DashboardTutorial {
    pub const STEP_COUNT: usize = 15;

    pub fn is_animating(&self) -> bool {
        self.active
    }

    pub fn start(&mut self, initial_spot: [f32; 4]) {
        self.active = true;
        self.started = true;
        self.closing = false;
        self.step = 0;
        self.alpha = if horizon_client::ui_theme::motion::reduced_motion() { 1.0 } else { 0.02 };
        self.card_t = if horizon_client::ui_theme::motion::reduced_motion() { 1.0 } else { 0.0 };
        self.card_vel = 0.0;
        self.spot_rect = initial_spot;
        self.spot_vel = [0.0; 4];
        self.pulse_t = 0.0;
        self.last_tick = std::time::Instant::now();
    }

    pub fn step_motion(&mut self, target_spot: [f32; 4]) {
        let now = std::time::Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().clamp(0.001, 0.05);
        self.last_tick = now;
        if horizon_client::ui_theme::motion::reduced_motion() {
            self.spot_rect = target_spot;
            self.spot_vel = [0.0; 4];
            self.card_t = 1.0;
            self.card_vel = 0.0;
            if self.closing {
                self.alpha = 0.0;
                self.active = false;
                self.closing = false;
            } else {
                self.alpha = 1.0;
            }
            return;
        }
        self.pulse_t = (self.pulse_t + dt) % 62.8318;
        if self.closing {
            self.alpha = (self.alpha - dt * 5.2).max(0.0);
            if self.alpha <= 0.005 {
                self.alpha = 0.0;
                self.active = false;
                self.closing = false;
            }
        } else {
            self.alpha = (self.alpha + dt * 4.4).min(1.0);
        }
        self.card_t = (self.card_t + dt * 3.8).min(1.0);
        for i in 0..4 {
            horizon_client::ui_theme::motion::step_spring_damper(
                &mut self.spot_rect[i],
                &mut self.spot_vel[i],
                target_spot[i],
                260.0,
                24.0,
                dt,
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Page(Page),
    SceneGyro(i8),
    OpenWallpapers,
    CloseWallpapers,
    ToggleHideUi,
    DownloadWallpaper(usize),
    EquipWallpaper(usize),
    ClearWallpaper,
    UploadCustomWallpaper,
    UiOpacityDelta(i8),
    SettingsCat(SettingsCategory),
    Play,
    PauseInstall,
    CancelInstall,
    OpenRoadGame,
    CloseRoadGame,
    RoadMove(i8, i8),
    RestartRoadGame,
    PauseCatalogDownload,
    /// Close the card an install leaves behind.
    DismissInstallReceipt,
    /// Show `shaderpacks` / `resourcepacks` / `horizon-mods` in the system file manager. A
    /// `&'static str` from `receipt.folder_name`, so `Action` stays `Copy` for every other target.
    OpenInstalledFolder(&'static str),
    /// Open Vortex Settings, from the row in Settings.
    OpenVortexSettings,
    /// Press one of its cards, by index into `vortex_page::ROWS`.
    VortexCard(u8),
    /// One card of the clients page, by index into `vortex_launcher_kit::clients::ALL`.
    OpenClient(u8),
    /// Open the clients page.
    OpenClients,
    /// The Clients page's filter chip: `None` all, `Some(true)` Android, `Some(false)` desktop.
    ClientsFilter(Option<bool>),
    /// Opens a client's download sheet (its index in the catalogue).
    OpenClientBuild(u8),
    /// Opens one of a client's own build links (`(client index, link index)`).
    OpenClientLink(u8, u8),
    /// Closes the download sheet.
    CloseClientBuild,
    /// Downloads that client's APK into the launcher (index in the catalogue).
    DownloadClient(u8),
    /// Hands one client's finished APK (index in the catalogue) to Android's installer.
    InstallClientApk(u8),
    /// The theme shelf: open it, and one card on it.
    OpenThemeShelf,
    ThemeShelfPick(horizon_client::ui_theme::ThemePreset),
    CancelCatalogDownload,
    Search,
    ShaderSource(crate::shader_catalog::Origin),
    ModSource(crate::shader_catalog::Origin),
    SetCompilerMode(crate::catalog::CompilerMode),
    CompilerRunQuery,
    CompilerPortLocal(usize),
    Field(&'static str),
    FinishNameEdit,
    Install(usize),
    OpenProject(usize),
    OpenBundledProject(&'static str),
    CloseProjectModal,
    SelectModalVersion(usize),
    InstallModalProject,
    Import(horizon_client::content_files::Kind),
    OpenFolder(horizon_client::content_files::Kind),
    ToggleSection(usize),
    ToggleLocal(usize),
    DeleteLocal(usize),
    ConfirmDeleteLocal,
    ConfirmExit,
    Next,
    Previous,
    Profile,
    Logs,
    RecordPerformance,
    ExportPerformance,
    ExportDiagnostics,
    Account,
    AddAccount,
    SignIn,
    ElySignIn,
    MicrosoftAccount,
    OfflineAccount,
    SubmitEly,
    SavedAccounts,
    SavedPage(bool),
    SelectAccount(usize),
    SelectOffline,
    WardrobeKind(bool),
    WardrobeSelect(usize),
    WardrobeImport,
    WardrobeCloud,
    WardrobeUpload,
    WardrobeActivateCape(usize),
    WardrobeUseCloud,
    WardrobeModel,
    WardrobeRotate(i8),
    WardrobeZoom(bool),
    WardrobeHideCape,
    DeviceSignIn,
    CopyLoginCode,
    CancelLogin,
    ReviewApp,
    Repository,
    Discord,
    SignOut,
    LoginLink,
    CloseLogin,
    Renderer,
    RenderScale,
    ChooseRenderScale(crate::display::RenderScale),
    UiScale,
    ChooseUiScale(u32),
    Orientation,
    InputHost,
    ChooseInputHost(crate::catalog::InputHost),
    ChooseOrientation(crate::catalog::Orientation),
    ChooseRenderer(crate::catalog::RendererMode),
    ChooseProfile(u32),
    ChooserHighlight(usize),
    ChooserConfirm,
    Dismiss,
    Immersive,
    Cutout,
    KeepScreenOn,
    Aspect,
    ChooseAspect(crate::display::Aspect),
    DisplayHz,
    ChooseDisplayHz(u16),
    CacheBudget,
    ChooseCacheBudget(u32),
    ToggleBundled(&'static str),
    WorldFiles,
    ScreenshotFiles,
    GameFiles,
    WorkerLimit,
    ChooseWorkerLimit(u32),
    PerformanceHints,
    GpuProfile,
    // Video settings actions (options.txt)
    RenderScaleDelta(i32),
    // Replay Mod browser & settings
    SetReplaysSubTab(crate::catalog::ReplaysSubTab),
    PlayReplay(usize),
    DeleteReplay(usize),
    PlayRenderedReplay(usize),
    DeleteRenderedReplay(usize),
    OpenRawReplaysFolder,
    OpenRenderedReplaysFolder,
    RefreshReplays,
    ReplayToggleAutoSp,
    ReplayToggleAutoMp,
    ReplayToggleRecordSelf,
    // Inventory (World / Server / Screenshot) & CurseForge Worlds
    SetInventorySubTab(crate::catalog::InventorySubTab),
    RefreshWorlds,
    PlayWorld(usize),
    InspectWorld(usize),
    CloseWorldInspection,
    DeleteWorld(usize),
    ImportWorldZip,
    ImportWorldFolder,
    JoinServer(usize),
    DeleteServer(usize),
    AddServer,
    RefreshScreenshots,
    ExportScreenshot(usize),
    DeleteScreenshot(usize),
    OpenScreenshotsFolder,
    SearchDiscoverWorlds,
    InstallDiscoverWorld(usize),
    RenderDistDelta(i32),
    SimDistDelta(i32),
    CycleMaxFps,
    CycleGraphicsPreset,
    ToggleVsync,
    ToggleSmoothLighting,
    CycleClouds,
    ToggleMenuBlur,
    FovDelta(f32),
    // Animation & Diagnostics Modal actions
    ToggleLauncherAnimations,
    /// The launcher's own click sound (the "bubble"), on or off.
    ToggleClickSound,
    /// Winter Event: snow over the launcher. Off puts everything back as it was.
    ToggleWinterEvent,
    /// The launcher measures its own frames and steps its effects down to match the phone.
    ToggleAutoPerf,
    /// Empties the frame window, so the readout starts measuring again from here.
    PerfResetFrames,
    /// Opens the most recently played world, right from Home.
    ContinueLastWorld,
    ToggleGameAnimations,
    ToggleGestureControls,
    ToggleShaderCompatibility,
    ToggleDiscordPresence,
    CloseDiagnosticsSummary,
    OpenReportsFolder,
    // Experimental settings actions
    ToggleSuperPerf,
    ToggleBatteryPerf,
    ToggleMaxFpsMode,
    ToggleZeroLatencyTouch,
    ToggleFastChunkUpload,
    // Controls & Control Editor actions
    OpenControlEditor,
    CloseControlEditor,
    ControlProfileChooser,
    ChooseControlProfile(u32),
    SaveControlProfileAsNew,
    ExportControlProfile,
    ImportControlProfile,
    OpenExperimentalZalithStudio,
    MouseSensDelta(f32),
    TouchSensDelta(f32),
    VirtualMouseSpeedDelta(f32),
    ButtonScaleDelta(f32),
    ToggleControlScheme,
    SelectControlMode(horizon_client::touch::ControlStyle),
    ActivateStudioPreset(horizon_client::touch::ControlStyle, u32),
    DeleteStudioPreset(horizon_client::touch::ControlStyle, u32),
    CopyActivePreset,
    EditActivePresetMeta,
    ConfirmReplaceDuplicatePreset,
    CancelReplaceDuplicatePreset,
    ToggleSplitControls,
    ToggleSprintLatch,
    ToggleLeftHanded,
    ToggleInvertY,
    ToggleGyro,
    GyroSensDelta(f32),
    ToggleVirtualMouseEnabled,
    ToggleOverlayButton,
    PointerSizeDelta(f32),
    PointerOpacityDelta(f32),
    SelectCursorIcon(horizon_client::touch::CursorIcon),
    ResetMouseCustomization,
    CycleJoystickZone,
    ToggleTouchVibrate,
    ToggleAutoJump,
    ToggleInventoryControls,
    // Theme customization actions (Settings -> Launcher Settings -> Theme)
    SelectThemePreset(horizon_client::ui_theme::ThemePreset),
    SetThemeAppearance(horizon_client::ui_theme::ThemeAppearance),
    SetThemeBackgroundMode(horizon_client::ui_theme::BackgroundMode),
    SetGradientDirection(horizon_client::ui_theme::GradientDirection),
    ToggleGradientThreeStops,
    StepGradientMidPos(i8),
    SelectAccentSwatch(u32),
    SelectBgSwatch(u32),
    SelectGradStartSwatch(u32),
    SelectGradEndSwatch(u32),
    ToggleWallpaperBackground,
    ResetTheme,
    // Intro & Installed / File Manager actions
    SkipIntro,
    SetInstalledSubTab(crate::catalog::InstalledSubTab),
    SetInstalledFilter(crate::catalog::InstalledFilter),
    CycleInstalledSort,
    ExportLocal(usize),
    FmNavigateRoot(&'static str),
    FmBreadcrumb(usize),
    FmBack,
    FmForward,
    FmUp,
    FmOpenEntry(usize),
    FmToggleSelect(usize),
    FmSelectAll,
    FmClearSelection,
    FmCopy,
    FmCut,
    FmPaste,
    FmImportHere,
    FmImportFolderHere,
    FmOpenNewFolder,
    FmSubmitNewFolder,
    FmOpenRename(usize),
    FmOpenRenameSelected,
    FmSubmitRename,
    FmRequestDeleteSingle(usize),
    FmRequestDeleteSelected,
    FmConfirmDelete,
    FmOpenDetails(usize),
    FmExportSingle(usize),
    FmExportSelected,
    FmCloseModal,
    OpenUpdateScreen,
    CloseUpdateScreen,
    TriggerUpdateInstall,
    CheckForUpdates,
    OpenMusic,
    CloseMusic,
    MusicTab(bool),
    MusicSearch,
    MusicQuickQuery(&'static str),
    MusicSelectGenre(&'static str),
    MusicOpenSort,
    MusicCloseSort,
    MusicSetSort(horizon_client::internet_music::MusicSort),
    MusicPrevPage,
    MusicNextPage,
    MusicDownloadResult(usize),
    /// The heart on a shelf card: add the track to Favorites, or take it out again.
    MusicToggleFavorite(usize),
    MusicOpenDownloads,
    MusicCloseDownloads,
    MusicClearFinishedDownloads,
    MusicPlayResult(usize),
    MusicPlayPlaylistTrack(usize),
    MusicSelectPlaylist(usize),
    MusicPlaySelectedPlaylist,
    MusicDeleteSelectedPlaylist,
    MusicRemoveTrackFromPlaylist(usize),
    MusicOpenSaveResult(usize),
    MusicOpenSavePlaylistTrack(usize),
    OpenSkinOnline,
    CloseSkinOnline,
    SkinOnlineTab(bool),
    SkinOnlineSkinCategory(super::skin_online::SkinCategory),
    SkinOnlineCapeFilter(super::skin_online::CapeKindFilter),
    SkinOnlineCapeSource(super::skin_online::CapeSourceFilter),
    SkinOnlineSearch,
    SkinOnlineRefresh,
    SkinOnlinePage(isize),
    SkinOnlineShowcase(usize),
    SkinOnlineEquip(usize),
    SkinOnlineToggleWavey,
    SkinOnlineCycleFps,
    SkinOnlineExclusivesOpen,
    SkinOnlineExclusivesUnlockPrompt(usize),
    SkinOnlineExclusivesSubmitPassword,
    SkinOnlineExclusivesCancelPassword,
    SkinOnlineExclusivesToggleShowPassword,
    MusicCloseSave,
    MusicAddToPlaylist(usize),
    MusicCreatePlaylist,
    MusicCreateAndAdd,
    MusicTogglePause,
    MusicNext,
    MusicPrev,
    MusicSeekBy(i64),
    MusicSeekFrac(f32),
    MusicToggleMute,
    MusicStepVolume(f32),
    MusicToggleDisableVanilla,
}

pub(super) fn button(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    rect: [f32; 4],
    label: &str,
    action: Action,
    accent: bool,
) {
    let [x, y, w, h] = rect;
    // One shape for every button: a pill. The accent variant is the primary action and gets the
    // lit top edge; the plain one is a quiet outline that never competes with it.
    let radius = (h * 0.5).min(14.0);
    if accent {
        ui.primary_pill(rect, radius);
    } else {
        ui.rounded(x, y, w, h, radius, color::with_alpha(my3_text(), 0.06));
        ui.border(x, y, w, h, radius, my3_border());
    }
    let padding = (w * 0.055).clamp(4.0, 9.0);
    let avail_w = (w - 2.0 * padding).max(16.0);
    let mut font = if w < 90.0 {
        12.5
    } else if h <= 36.0 {
        13.5
    } else {
        14.5
    };
    while font > 9.5 && ui.measure(Face::Medium, font, label) > avail_w {
        font -= 0.5;
    }
    let fitted = ui.fit_text(Face::Medium, font, label, avail_w);
    let text_w = ui.measure(Face::Medium, font, &fitted);
    let left_align = matches!(action, Action::Field(_)) || label.ends_with(" v");
    let tx = if left_align {
        x + padding
    } else {
        x + ((w - text_w) * 0.5).max(padding)
    };
    let ty = y + ((h - font * 1.45) * 0.5).max(2.0);
    ui.text(
        Face::Medium,
        font,
        tx,
        ty,
        if accent { my3_on_accent() } else { my3_text() },
        &fitted,
    );
    if let Some(c) = ui.clip_rect(rect) {
        targets.push((c, action));
    }
}

fn toggle(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    rect: [f32; 4],
    on: bool,
    action: Action,
    switch_t: f32,
) {
    let [x, y, w, h] = rect;
    ui.text(
        Face::Medium,
        13.5,
        x,
        y + (h - 20.0) * 0.5,
        if on { my3_accent() } else { my3_muted() },
        if on { "Enabled" } else { "Off" },
    );
    let track_x = x + w - 52.0;
    let track_y = y + (h - 28.0) * 0.5;
    ui.m3_switch_animated(track_x, track_y, switch_t);
    if let Some(c) = ui.clip_rect([x, y, w, h]) {
        targets.push((c, action));
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_setting_card(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    list_targets: &mut Vec<([f32; 4], Action)>,
    anim: &mut AnimState,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    subtitle: &str,
    right_control: SettingControl<'_>,
) {
    if let SettingControl::SectionHeader(badge, icon) = right_control {
        ui.glass([x, y + 6.0, w, h - 10.0], 14.0, 0.4);
        ui.rounded(x + 12.0, y + 13.0, 34.0, 34.0, 11.0, my3_accent());
        ui.icon(icon, x + 20.0, y + 21.0, 18.0, my3_on_accent());
        let text_max = (w - 170.0).max(90.0);
        let fitted_title = ui.fit_text(Face::SemiBold, 13.5, title, text_max);
        ui.text(
            Face::SemiBold,
            13.5,
            x + 56.0,
            y + 12.0,
            my3_accent(),
            &fitted_title,
        );
        let fitted_sub = ui.fit_text(Face::Regular, 11.5, subtitle, text_max);
        ui.text(
            Face::Regular,
            11.5,
            x + 56.0,
            y + 31.0,
            my3_muted(),
            &fitted_sub,
        );
        let chip_w = (ui.measure(Face::SemiBold, 10.5, badge) + 22.0).clamp(64.0, 124.0);
        let chip_x = x + w - chip_w - 14.0;
        let chip_y = y + (h - 24.0) * 0.5 + 1.0;
        ui.chip([chip_x, chip_y, chip_w, 24.0], badge, false);
        return;
    }

    let is_active_card = matches!(
        right_control,
        SettingControl::Toggle(true, _)
            | SettingControl::Button(_, _, true)
            | SettingControl::TextField { active: true, .. }
    );
    let row = [x, y + 1.0, w, (h - 2.0).max(24.0)];
    ui.rounded(row[0], row[1], row[2], row[3], 14.0,
        color::with_alpha(my3_text(), if is_active_card { 0.10 } else { 0.045 }));
    ui.border(row[0], row[1], row[2], row[3], 14.0,
        if is_active_card { color::with_alpha(my3_accent(), 0.75) } else { my3_card_border() });
    if is_active_card {
        ui.rounded(x + 1.0, y + 12.0, 3.0, (h - 24.0).max(12.0), 1.5, my3_accent());
    }

    if let Some(action) = right_control.action() {
        targets.push((row, action));
    }

    let text_max = (w - 236.0).max(90.0);
    let fitted_title = ui.fit_text(Face::SemiBold, 15.0, title, text_max);
    ui.text(
        Face::SemiBold,
        15.0,
        x + 16.0,
        y + 10.0,
        my3_text(),
        &fitted_title,
    );
    let fitted_sub = ui.fit_text(Face::Regular, 12.5, subtitle, text_max);
    ui.text(
        Face::Regular,
        12.5,
        x + 16.0,
        y + 32.0,
        my3_muted(),
        &fitted_sub,
    );

    match right_control {
        SettingControl::SectionHeader(..) => {}
        SettingControl::Toggle(on, action) => {
            let rect = [x + w - 122.0, y + (h - 38.0) * 0.5, 108.0, 38.0];
            list_targets.push((rect, action));
            let switch_t = anim.step_switch(title, on, 0.016);
            toggle(ui, targets, rect, on, action, switch_t);
        }
        SettingControl::Button(label, action, accent) => {
            let bw = 176.0f32.min(w * 0.44);
            let rect = [x + w - bw - 14.0, y + (h - 38.0) * 0.5, bw, 38.0];
            // The whole row answers a tap and takes the D-pad focus: a 74 dp target instead of
            // the 38 dp button, so pressing "In-game Clients" anywhere opens the page it names.
            list_targets.push((row, action));
            button(ui, targets, rect, label, action, accent);
        }
        SettingControl::TextField {
            label,
            value,
            hint,
            active,
            action,
        } => {
            let bw = 186.0f32.min(w * 0.46);
            let fh = if label.is_empty() { 36.0 } else { 42.0 };
            let rect = ui.text_field(
                x + w - bw - 14.0,
                y + (h - fh) * 0.5,
                bw,
                fh,
                label,
                value,
                hint,
                active,
            );
            list_targets.push((rect, action));
            // Tapping the row's title opens the keyboard on the field, like tapping the field.
            list_targets.push((row, action));
            targets.push((row, action));
            if let Some(c) = ui.clip_rect(rect) {
                targets.push((c, action));
            }
        }
        SettingControl::Stepper(value_label, minus_action, plus_action) => {
            let right_x = x + w - 14.0;
            let plus_rect = [right_x - 36.0, y + (h - 36.0) * 0.5, 36.0, 36.0];
            let val_w = 88.0;
            let val_x = plus_rect[0] - val_w - 6.0;
            let minus_rect = [val_x - 36.0 - 6.0, y + (h - 36.0) * 0.5, 36.0, 36.0];

            ui.rounded(
                val_x,
                y + (h - 36.0) * 0.5,
                val_w,
                36.0,
                12.0,
                my3_surface(),
            );
            ui.border(val_x, y + (h - 36.0) * 0.5, val_w, 36.0, 12.0, my3_border());
            let fitted_v = ui.fit_text(Face::SemiBold, 13.5, value_label, val_w - 10.0);
            let tw = ui.measure(Face::SemiBold, 13.5, &fitted_v);
            ui.text(
                Face::SemiBold,
                13.5,
                val_x + (val_w - tw) * 0.5,
                y + (h - 20.0) * 0.5,
                my3_accent(),
                &fitted_v,
            );
            list_targets.push((row, plus_action));
            list_targets.push((minus_rect, minus_action));
            list_targets.push((plus_rect, plus_action));
            button(ui, targets, minus_rect, "-", minus_action, false);
            button(ui, targets, plus_rect, "+", plus_action, true);
        }
        SettingControl::Slider {
            value_label,
            fraction,
            minus_action,
            plus_action,
        } => {
            let right_x = x + w - 14.0;
            let plus_rect = [right_x - 34.0, y + (h - 34.0) * 0.5, 34.0, 34.0];
            let track_w = 112.0f32.min((w * 0.26).max(76.0));
            let track_x = plus_rect[0] - track_w - 6.0;
            let minus_rect = [track_x - 34.0 - 6.0, y + (h - 34.0) * 0.5, 34.0, 34.0];

            let pill_y = y + (h - 36.0) * 0.5;
            ui.rounded(track_x, pill_y, track_w, 36.0, 12.0, my3_surface());
            ui.border(track_x, pill_y, track_w, 36.0, 12.0, my3_border());

            // M3 Expressive Value Label + Linear Track Bar with Active Thumb
            let fitted_v = ui.fit_text(Face::SemiBold, 12.0, value_label, track_w - 12.0);
            let tw = ui.measure(Face::SemiBold, 12.0, &fitted_v);
            ui.text(
                Face::SemiBold,
                12.0,
                track_x + (track_w - tw) * 0.5,
                pill_y + 4.0,
                my3_accent(),
                &fitted_v,
            );

            let bar_x = track_x + 10.0;
            let bar_w = (track_w - 20.0).max(24.0);
            let bar_y = pill_y + 23.0;
            let t = fraction.clamp(0.0, 1.0);
            let is_dragging = ACTIVE_SLIDER_DRAG.with(|c| {
                c.get().is_some_and(|(_, bx, _)| (bx - bar_x).abs() < 1.0)
            });
            ui.m3_expressive_slider(bar_x, bar_y, bar_w, 6.0, t, is_dragging);

            let left_half = [track_x, pill_y, track_w * 0.5, 36.0];
            let right_half = [track_x + track_w * 0.5, pill_y, track_w * 0.5, 36.0];
            if let Some(c) = ui.clip_rect([track_x, pill_y, track_w, 36.0]) {
                SLIDER_TRACK_TARGETS.with(|t| t.borrow_mut().push((c, minus_action, bar_x, bar_w)));
            }
            if let Some(c) = ui.clip_rect(left_half) {
                targets.push((c, minus_action));
            }
            if let Some(c) = ui.clip_rect(right_half) {
                targets.push((c, plus_action));
            }
            list_targets.push((row, plus_action));
            list_targets.push((left_half, minus_action));
            list_targets.push((right_half, plus_action));
            list_targets.push((minus_rect, minus_action));
            list_targets.push((plus_rect, plus_action));
            button(ui, targets, minus_rect, "-", minus_action, false);
            button(ui, targets, plus_rect, "+", plus_action, true);
        }
    }
}

enum SettingControl<'a> {
    SectionHeader(&'a str, Icon),
    Toggle(bool, Action),
    Button(&'a str, Action, bool),
    TextField {
        label: &'a str,
        value: &'a str,
        hint: &'a str,
        active: bool,
        action: Action,
    },
    Stepper(&'a str, Action, Action),
    Slider {
        value_label: &'a str,
        fraction: f32,
        minus_action: Action,
        plus_action: Action,
    },
}

impl SettingControl<'_> {
    /// The action a tap anywhere on the row runs. Toggles keep theirs on the switch, and a
    /// stepper/slider on its arrows, so a row drag or a stray tap never flips a setting.
    fn action(&self) -> Option<Action> {
        match self {
            SettingControl::Button(_, action, _) | SettingControl::TextField { action, .. } => {
                Some(*action)
            }
            SettingControl::SectionHeader(..)
            | SettingControl::Toggle(..)
            | SettingControl::Stepper(..)
            | SettingControl::Slider { .. } => None,
        }
    }
}

/// Downloads one client's APK into the launcher's private storage. Returns the line the page
/// shows under the list: the size on its way in, or why it could not start.
fn download_client(client: &crate::vortex_launcher_kit::clients::Client) -> String {
    let Some(repo) = horizon_client::client_catalog::clients::apk_source(client.name) else {
        // Nothing to download here: open the page that does have the build.
        crate::updater::open_client_build(client.name, client.url);
        return format!("{} installs from its own page: {}", client.name, client.url);
    };
    match crate::updater::client_release_apk(repo) {
        Ok((_tag, url, size)) => {
            let name = file_name_of(&url);
            match crate::updater::download_client_apk(client.name, &url, &name) {
                Ok(_) => format!(
                    "Downloading {} ({:.1} MB) into the launcher…",
                    client.name,
                    size as f32 / 1_048_576.0
                ),
                Err(error) => error,
            }
        }
        // Offline or rate limited: the project's own release page still opens.
        Err(error) => format!("{error} Try the project's page instead: {}", client.url),
    }
}

/// The file name a release URL ends in (`.../Vortex+For64Bit.apk`).
fn file_name_of(url: &str) -> String {
    url.rsplit('/').next().unwrap_or("client.apk").to_owned()
}

fn page_icon(page: Page) -> Icon {
    match page {
        Page::Play => Icon::Play,
        Page::Worlds | Page::Inventory => Icon::Folder,
        Page::Mods => Icon::Mods,
        Page::Packs => Icon::Packs,
        Page::ControlsStudio => Icon::Gamepad,
        Page::Shaders => Icon::Shaders,
        Page::Compiler => Icon::Terminal,
        Page::Installed => Icon::Installed,
        Page::Replays => Icon::Play,
        Page::Settings => Icon::Settings,
        Page::Skins => Icon::Skins,
        Page::Music => Icon::Music,
        Page::SkinOnline => Icon::Skins,
        Page::Vortex => Icon::Settings,
        Page::ThemeShelf => Icon::Monitor,
        Page::Clients => Icon::Gamepad,
    }
}

fn catalog_fallback_badge(id: &str, default_icon: Icon) -> (Icon, u32, u32) {
    use horizon_client::ui_theme::color;
    let lower = id.to_ascii_lowercase();
    if lower == "zoom" || lower.contains("zoom") {
        return (
            Icon::Search,
            color::with_alpha(color::hex(0x6366F1, 255), 0.28),
            color::hex(0xA5B4FC, 255),
        );
    }
    if lower == "minimap" || lower.contains("map") || lower.contains("coords") {
        return (
            Icon::Crosshair,
            color::with_alpha(color::hex(0x0EA5E9, 255), 0.28),
            color::hex(0x7DD3FC, 255),
        );
    }
    if lower == "recipes" || lower.contains("recipe") || lower.contains("rei") || lower.contains("emi") || lower.contains("jei") {
        return (
            Icon::FileText,
            color::with_alpha(color::hex(0x6366F1, 255), 0.26),
            color::hex(0xC4B5FD, 255),
        );
    }
    if lower == "smartf3" || lower.contains("f3") || lower.contains("debug") {
        return (
            Icon::Terminal,
            color::with_alpha(color::hex(0x10B981, 255), 0.26),
            color::hex(0x6EE7B7, 255),
        );
    }
    if lower.contains("wrench") || lower.contains("config") || lower.contains("tweak") || lower.contains("menu") {
        return (
            Icon::Gear,
            color::with_alpha(color::hex(0xF59E0B, 255), 0.24),
            color::hex(0xFCD34D, 255),
        );
    }
    if lower.contains("fps") || lower.contains("hud") || lower.contains("sodium") || lower.contains("lithium") || lower.contains("ferrite") {
        return (
            Icon::Monitor,
            color::with_alpha(color::hex(0x3B82F6, 255), 0.25),
            color::hex(0x93C5FD, 255),
        );
    }
    if lower.contains("keystroke") || lower.contains("sprint") || lower.contains("sneak") {
        return (
            Icon::Gamepad,
            color::with_alpha(color::hex(0x8B5CF6, 255), 0.25),
            color::hex(0xDDD6FE, 255),
        );
    }
    if lower.contains("mouse") || lower.contains("scroll") {
        return (
            Icon::Mouse,
            color::with_alpha(color::hex(0xEC4899, 255), 0.24),
            color::hex(0xF9A8D4, 255),
        );
    }
    if lower.contains("apple") || lower.contains("potion") || lower.contains("effect") || lower.contains("jade") {
        return (
            Icon::Flask,
            color::with_alpha(color::hex(0x14B8A6, 255), 0.25),
            color::hex(0x5EEAD4, 255),
        );
    }
    let hash = id
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    const PALETTE: [u32; 6] = [0x6366F1, 0x0EA5E9, 0x10B981, 0xF59E0B, 0x8B5CF6, 0xEC4899];
    let rgb = PALETTE[(hash as usize) % PALETTE.len()];
    (
        default_icon,
        color::with_alpha(color::hex(rgb, 255), 0.24),
        color::hex(rgb, 255),
    )
}

fn icon_action_button(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    rect: [f32; 4],
    bg: u32,
    icon: Icon,
    action: Action,
) {
    let [x, y, w, h] = rect;
    ui.rounded(x, y, w, h, 8.0, bg);
    ui.border(x, y, w, h, 8.0, my3_border());
    let icon_size = 18.0;
    ui.icon(
        icon,
        x + (w - icon_size) * 0.5,
        y + (h - icon_size) * 0.5,
        icon_size,
        my3_text(),
    );
    targets.push((rect, action));
}

/// What the install view needs to draw itself, gathered from the catalog in one place so the
/// view itself is pure drawing.
pub(crate) struct InstallView<'a> {
    /// "BSL Shaders": what is being installed.
    pub title: &'a str,
    /// The folder it lands in: `shaderpacks`, `resourcepacks`, `horizon-mods`.
    pub folder: &'a str,
    /// "Shader pack", "Resource pack", "Mod".
    pub kind_label: &'a str,
    /// Where it comes from: "Modrinth", "Horizon".
    pub source_label: &'a str,
    /// "Profile 1 · Minecraft 26.3".
    pub target_label: &'a str,
    /// The live line: "Downloading BSL.zip", "Porting to .hmod", ...
    pub stage: &'a str,
    pub fraction: f32,
    /// Real bytes, or `None` when the source has not reported a size yet.
    pub bytes: Option<(u64, u64)>,
    pub speed: Option<f64>,
    pub eta_secs: Option<u64>,
    /// True while the job is copying or converting, not only downloading: the bar goes striped
    /// and the numbers hide, because a byte count of a conversion would be a lie.
    pub transferring: bool,
    pub paused: bool,
    pub step: usize,
    /// The steps in the row: four for an add-on, six for the game's own resources.
    pub steps: &'a [&'a str],
    /// The glyph on the header tile.
    pub icon: Icon,
    /// A failed install's message, shown instead of the progress.
    pub error: Option<&'a str>,
}

/// The install view: a page, not a modal. A big icon tile says what the file is, the title and
/// the folder say where it goes, one wide bar carries the work, and the footer holds the two
/// actions a thumb needs — pause and cancel — with Play beside them once the file has landed.
fn draw_install_view(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    content_x: f32,
    content_w: f32,
    h: f32,
    view: &InstallView<'_>,
    pause_action: Action,
    cancel_action: Action,
) {
    let theme = horizon_client::ui_theme::active_theme();
    let w = content_w;
    let x = content_x;
    let frac = if view.error.is_some() { 0.0 } else { view.fraction.clamp(0.0, 1.0) };
    let top = 58.0;
    let bottom = h - 14.0;
    let card_h = (bottom - top).max(180.0);

    ui.glass([x, top, w, card_h], 22.0, 0.55);

    // ---- Header: the file's own tile, its name, and where it is going.
    let pad = (w * 0.045).clamp(14.0, 22.0);
    let ix = x + pad;
    let iw = (w - pad * 2.0).max(80.0);
    let tile = (card_h * 0.19).clamp(46.0, 66.0);
    let tile_y = top + pad;
    ui.rounded(ix, tile_y, tile, tile, tile * 0.3, color::with_alpha(theme.accent, 0.18));
    ui.stroke_rounded(ix, tile_y, tile, tile, tile * 0.3, 1.0,
        color::with_alpha(theme.accent, 0.55));
    ui.icon(view.icon, ix + tile * 0.27, tile_y + tile * 0.27, tile * 0.46, theme.accent_text);

    let text_x = ix + tile + 14.0;
    let pct_w = (w * 0.12).clamp(58.0, 88.0);
    let text_w = (x + w - pad - pct_w - 10.0 - text_x).max(60.0);
    let title_size = (card_h * 0.075).clamp(17.0, 25.0);
    let title = ui.fit_text(Face::SemiBold, title_size, view.title, text_w);
    ui.text(Face::SemiBold, title_size, text_x, tile_y + 2.0, theme.text_primary, &title);
    let subtitle = [view.kind_label, view.source_label, view.target_label]
        .iter()
        .filter(|part| !part.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" · ");
    let subtitle = ui.fit_text(Face::Regular, (title_size * 0.56).clamp(10.5, 13.0), &subtitle, text_w);
    ui.text(Face::Regular, (title_size * 0.56).clamp(10.5, 13.0), text_x,
        tile_y + title_size + 8.0, theme.text_muted, &subtitle);
    // The destination is the thing people ask about: name the folder, in the accent.
    let dest = ui.fit_text(Face::Medium, (title_size * 0.5).clamp(10.0, 12.0),
        &format!("Installs into {}", view.folder), text_w);
    ui.text(Face::Medium, (title_size * 0.5).clamp(10.0, 12.0), text_x,
        tile_y + title_size + 24.0, color::with_alpha(theme.accent_text, 0.9), &dest);

    // The percentage, in a capsule on the right of the header.
    let pct_h = (tile * 0.62).clamp(30.0, 44.0);
    let pct_rect = [x + w - pad - pct_w, tile_y + (tile - pct_h) * 0.5, pct_w, pct_h];
    if view.error.is_some() {
        ui.chip(pct_rect, "FAILED", true);
    } else {
        ui.rounded(pct_rect[0], pct_rect[1], pct_rect[2], pct_rect[3], pct_h * 0.5,
            color::with_alpha(theme.surface_bright, 0.9));
        ui.centered_fit(Face::SemiBold, (pct_h * 0.44).clamp(12.0, 17.0), pct_rect,
            theme.text_primary, &format!("{:.0}%", frac * 100.0));
    }

    // ---- The bar: one wide track, the work filled in the accent, a moving sheen while it runs.
    let bar_y = tile_y + tile + (pad * 0.7);
    let bar_h = (card_h * 0.035).clamp(8.0, 12.0);
    let bar_w = iw;
    ui.rounded(ix, bar_y, bar_w, bar_h, bar_h * 0.5,
        color::with_alpha(theme.text_primary, 0.08));
    let fill_w = ((bar_w - 3.0) * if view.transferring && frac <= 0.0 { 0.12 } else { frac })
        .max(if frac > 0.0 { bar_h } else { 0.0 });
    if fill_w > 1.0 {
        ui.rounded(ix + 1.5, bar_y + 1.5, fill_w, bar_h - 3.0, (bar_h - 3.0) * 0.5,
            theme.accent);
        // A lighter cap on the leading edge reads as motion without a shader.
        let cap = (bar_h - 3.0).max(2.0);
        if fill_w > cap {
            ui.rounded(ix + 1.5 + fill_w - cap, bar_y + 1.5, cap, cap, cap * 0.5,
                color::with_alpha(0xffffff, 0.55));
        }
    }

    // ---- The live line and the real numbers under it.
    let info_y = bar_y + bar_h + 9.0;
    let stage = ui.fit_text(Face::Medium, (card_h * 0.048).clamp(11.5, 13.5), view.stage, iw);
    ui.text(Face::Medium, (card_h * 0.048).clamp(11.5, 13.5), ix, info_y, theme.text_primary, &stage);
    let mut stats: Vec<String> = Vec::new();
    if let Some((done, total)) = view.bytes {
        stats.push(format!("{} / {}", mib(done), mib(total)));
    }
    if view.transferring && view.bytes.is_none() {
        stats.push("Working on the file".into());
    }
    if let Some(speed) = view.speed.filter(|s| *s > 0.01) {
        stats.push(format!("{speed:.1} MiB/s"));
    }
    if let Some(secs) = view.eta_secs {
        stats.push(if secs >= 60 {
            format!("{}m {:02}s left", secs / 60, secs % 60)
        } else {
            format!("{secs}s left")
        });
    }
    if view.paused {
        stats.insert(0, "Paused".into());
    }
    let stat_line = if view.error.is_some() {
        view.error.unwrap_or_default().to_owned()
    } else if stats.is_empty() {
        "Starting…".to_owned()
    } else {
        stats.join("  ·  ")
    };
    let stat_size = (card_h * 0.040).clamp(10.0, 12.0);
    let stat_line = ui.fit_text(Face::Regular, stat_size, &stat_line, iw);
    ui.text(Face::Regular, stat_size, ix, info_y + stat_size + 7.0,
        if view.error.is_some() { theme.danger } else { theme.text_muted }, &stat_line);

    // ---- The four steps, as a row of labelled pills.
    let steps_y = info_y + stat_size * 2.0 + 22.0;
    let count = view.steps.len().max(1) as f32;
    let step_gap = 8.0;
    let step_w = ((iw - step_gap * (count - 1.0)) / count).max(44.0);
    for (i, name) in view.steps.iter().enumerate() {
        let sx = ix + i as f32 * (step_w + step_gap);
        let done = i < view.step;
        let active = i == view.step && view.error.is_none();
        let sh = (card_h * 0.062).clamp(26.0, 34.0);
        let fill = if done {
            color::with_alpha(theme.accent, 0.85)
        } else if active {
            color::with_alpha(theme.accent, 0.22)
        } else {
            color::with_alpha(theme.text_primary, 0.05)
        };
        ui.rounded(sx, steps_y, step_w, sh, sh * 0.5, fill);
        if active {
            ui.stroke_rounded(sx, steps_y, step_w, sh, sh * 0.5, 1.0,
                color::with_alpha(theme.accent, 0.9));
        }
        let fg = if done || active { theme.text_primary } else { theme.text_muted };
        if done {
            ui.icon(Icon::Check, sx + 9.0, steps_y + (sh - 12.0) * 0.5, 12.0, theme.on_accent);
        } else if active {
            // A dot, not a glyph: this step is the one happening, not an action to press.
            let d = (sh * 0.22).clamp(5.0, 7.0);
            ui.rounded(sx + 9.0 + (12.0 - d) * 0.5, steps_y + (sh - d) * 0.5, d, d, d * 0.5,
                theme.accent_text);
        }
        let label_x = sx + if done || active { 25.0 } else { 9.0 };
        let label = ui.fit_text(Face::Medium, (sh * 0.40).clamp(9.5, 11.5), name,
            (step_w - (label_x - sx) - 8.0).max(20.0));
        ui.text(Face::Medium, (sh * 0.40).clamp(9.5, 11.5), label_x,
            steps_y + (sh - (sh * 0.40) * 1.45) * 0.5, fg, &label);
    }

    // ---- Footer: the two actions, right-aligned, and Play when the install is done.
    let bh = (card_h * 0.105).clamp(34.0, 44.0);
    let by = top + card_h - pad - bh;
    let cancel_w = (w * 0.22).clamp(96.0, 150.0);
    let pause_w = (w * 0.24).clamp(104.0, 168.0);
    let cx = x + w - pad - cancel_w;
    let px = cx - pause_w - 10.0;
    let cancel_rect = ui.button_pill([cx, by, cancel_w, bh], Some(Icon::Close), "Cancel", 0.0, 1.0);
    let pause_rect = ui.button_pill([px, by, pause_w, bh],
        Some(if view.paused { Icon::Play } else { Icon::Pause }),
        if view.paused { "Resume" } else { "Pause" }, 1.0, 1.0);
    targets.push((pause_rect, pause_action));
    targets.push((cancel_rect, cancel_action));
    // The left of the row answers the question the buttons raise: what cancelling does to the
    // file, said plainly, in the space beside the two buttons.
    let note = ui.fit_text(Face::Regular, 11.0,
        "Pause keeps the download; Cancel removes the unfinished file.",
        (px - ix - 14.0).max(40.0));
    ui.text(Face::Regular, 11.0, ix, by + (bh - 16.0) * 0.5, theme.text_muted, &note);
}

/// "Shader pack", "Resource pack", "Mod": the word the install view puts beside the title.
pub(crate) fn install_kind_label(kind: horizon_client::content_files::Kind) -> &'static str {
    match kind {
        horizon_client::content_files::Kind::Shaders => "Shader pack",
        horizon_client::content_files::Kind::Packs => "Resource pack",
        horizon_client::content_files::Kind::Mods => "Mod",
    }
}

/// The card after an install: it says what landed and where, and puts the two things a player
/// wants — Play, and the folder — one tap away instead of dropping them on another page.
fn draw_install_done(
    ui: &mut Ui,
    targets: &mut Vec<([f32; 4], Action)>,
    content_x: f32,
    content_w: f32,
    h: f32,
    receipt: &crate::catalog::InstallReceipt,
    verdict: Option<&crate::catalog::Verdict>,
) {
    let theme = horizon_client::ui_theme::active_theme();
    let w = content_w;
    let x = content_x;
    let pad = (w * 0.045).clamp(14.0, 22.0);
    let card_h = (h - 58.0 - 14.0).max(180.0);
    ui.glass([x, 58.0, w, card_h], 22.0, 0.55);
    let ix = x + pad;
    let iw = (w - pad * 2.0).max(80.0);
    let tile = (card_h * 0.22).clamp(54.0, 78.0);
    let tile_y = 58.0 + pad;
    // A green tick for a file the game will read, the accent for one it will read with a caveat,
    // danger for one it cannot read: the icon is the verdict before the text is read.
    let good = verdict.is_none_or(crate::catalog::Verdict::is_ready);
    let strict_ready = verdict == Some(&crate::catalog::Verdict::Ready);
    let tint = if !good { theme.danger } else { theme.accent };
    ui.rounded(ix, tile_y, tile, tile, tile * 0.3, color::with_alpha(tint, 0.18));
    ui.stroke_rounded(ix, tile_y, tile, tile, tile * 0.3, 1.0, color::with_alpha(tint, 0.55));
    ui.icon(
        if good { Icon::Check } else { Icon::Close },
        ix + tile * 0.28, tile_y + tile * 0.28, tile * 0.44,
        if strict_ready { theme.accent_text } else { tint },
    );

    let title_size = (card_h * 0.075).clamp(18.0, 26.0);
    let title = ui.fit_text(Face::SemiBold, title_size, &receipt.title, iw);
    // Two columns: the icon and the verdict of the file; the words and the buttons to its right.
    let col_x = ix + tile + 16.0;
    let col_w = (x + w - pad - col_x).max(90.0);
    ui.text(Face::SemiBold, title_size, col_x, tile_y + 2.0, theme.text_primary, &title);
    let sub = format!("{} · installed", receipt.detail());
    let sub_size = (card_h * 0.042).clamp(10.5, 13.0);
    let sub = ui.fit_text(Face::Regular, sub_size, &sub, col_w);
    ui.text(Face::Regular, sub_size, col_x, tile_y + title_size + 8.0, theme.text_muted, &sub);
    // The verdict is the honest line: whether the game will actually read the file, and if not,
    // what is wrong with it. Then the one action left.
    let mut line_y = tile_y + title_size + sub_size + 16.0;
    if let Some(verdict) = verdict {
        let v_size = (card_h * 0.040).clamp(10.5, 12.5);
        let line = ui.fit_text(Face::Medium, v_size, verdict.line(), col_w);
        ui.text(Face::Medium, v_size, col_x, line_y,
            if verdict.is_ready() { theme.accent_text } else { theme.danger }, &line);
        line_y += v_size + 10.0;
    }
    let next = ui.fit_text(Face::Regular, 11.0, receipt.next_step(), col_w);
    ui.text(Face::Regular, 11.0, col_x, line_y, theme.text_muted, &next);

    let bh = (card_h * 0.10).clamp(34.0, 44.0);
    let by = 58.0 + card_h - pad - bh;
    let play_w = (w * 0.26).clamp(120.0, 180.0);
    let open_w = (w * 0.24).clamp(110.0, 170.0);
    let done_w = (w * 0.16).clamp(80.0, 120.0);
    let dx = x + w - pad - done_w;
    let ox = dx - open_w - 10.0;
    let px = ox - play_w - 10.0;
    let play_rect = ui.button_pill([px, by, play_w, bh], Some(Icon::Play), "Play", 1.0, 1.0);
    let open_rect = ui.button_pill([ox, by, open_w, bh], Some(Icon::Folder), "Open folder", 0.0, 1.0);
    let done_rect = ui.button_pill([dx, by, done_w, bh], None, "Done", 0.0, 1.0);
    targets.push((play_rect, Action::Play));
    targets.push((open_rect, Action::OpenInstalledFolder(receipt.folder_name())));
    targets.push((done_rect, Action::DismissInstallReceipt));
}

/// Bytes as "12.4 MiB" or "640 KiB": a download's own units, never a rounded guess.
fn mib(bytes: u64) -> String {
    let mib = bytes as f64 / 1_048_576.0;
    if mib >= 1.0 {
        format!("{mib:.1} MiB")
    } else {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    }
}

/// Original geometric art: a lane-crossing game, not Crossy Road assets.
fn draw_cross_road(ui: &mut Ui, targets: &mut Vec<([f32; 4], Action)>, road: &super::cross_road::RoadGame) {
    let (w, h) = (ui.w, ui.h);
    ui.fill(0.0, 0.0, w, h, color::hex(0x102a2b, 255));
    let tile = (h / 9.0).min(w / 13.0).max(10.0);
    let board_w = tile * 9.0;
    let bx = (w - board_w) * 0.5;
    let by = 34.0;
    for i in 0..8 {
        let row = (road.row + 5 - i).max(0);
        let y = by + i as f32 * tile;
        let pavement = super::cross_road::RoadGame::road(row);
        ui.fill(bx, y, board_w, tile, if pavement { color::hex(0x343e4b, 255) } else { color::hex(0x477c58, 255) });
        if pavement {
            for d in 0..5 { ui.fill(bx + (d as f32 * 2.0 + 0.4) * tile, y + tile*0.47, tile*0.8, tile*0.05, color::hex(0xf2d696, 135)); }
            for car in 0..2 {
                let cx = road.car_x(row, car);
                if (-0.8..9.0).contains(&cx) {
                    let left = (bx + cx * tile).max(bx);
                    let right = (bx + (cx + 0.8) * tile).min(bx + board_w);
                    if right > left {
                        ui.rounded(left, y + tile*0.14, right-left, tile*0.72, tile*0.12, if (row+car)%2 == 0 { color::hex(0xe45f5b,255) } else { color::hex(0x63bad5,255) });
                        ui.fill(left + (right-left)*0.2, y + tile*0.25, (right-left)*0.38, tile*0.18, color::hex(0xd4f2ff,220));
                    }
                }
            }
        }
        if row == road.row && i == 5 {
            let x = bx + road.x as f32 * tile + tile*0.14;
            ui.rounded(x, y + tile*0.14, tile*0.72, tile*0.72, tile*0.12, color::hex(0xffdf87,255));
            ui.fill(x + tile*0.12, y + tile*0.25, tile*0.09, tile*0.09, color::hex(0x222030,255));
            ui.fill(x + tile*0.48, y + tile*0.25, tile*0.09, tile*0.09, color::hex(0x222030,255));
        }
    }
    ui.text(Face::SemiBold, 16.0, 15.0, 10.0, my3_text(), "Cross the Road");
    ui.text(Face::Medium, 12.0, w - 120.0, 14.0, my3_text(), &format!("Score: {}", road.best));
    button(ui, targets, [15.0, h - 48.0, 85.0, 34.0], "Back", Action::CloseRoadGame, false);
    let x = w - 155.0;
    let y = h - 83.0;
    if road.dead {
        button(ui, targets, [x - 10.0, y + 24.0, 140.0, 34.0], "Try again", Action::RestartRoadGame, true);
    } else {
        button(ui, targets, [x + 42.0, y, 38.0, 32.0], "↑", Action::RoadMove(0, 1), true);
        button(ui, targets, [x, y + 35.0, 38.0, 32.0], "←", Action::RoadMove(-1, 0), false);
        button(ui, targets, [x + 42.0, y + 35.0, 38.0, 32.0], "↓", Action::RoadMove(0, -1), false);
        button(ui, targets, [x + 84.0, y + 35.0, 38.0, 32.0], "→", Action::RoadMove(1, 0), false);
    }
    if road.dead { ui.centered_fit(Face::SemiBold, 18.0, [bx, h*0.42, board_w, 28.0], my3_text(), "Oops! Try again"); }
}

impl Launcher {
    /// The same spatial focus algorithm as the game's controller menus.
    pub(super) fn navigate(&mut self, key: &KeyEvent) -> bool {
        self.navigate_key(&key.logical_key)
    }
    pub(super) fn navigate_key(&mut self, key: &winit::keyboard::Key) -> bool {
        use horizon_client::gamepad::{self, Button};
        use winit::keyboard::{Key, NamedKey};
        if self.pending_focus.is_some() {
            return true;
        }
        if self.catalog.editing.is_some() || self.targets.is_empty() {
            return false;
        }
        let button = match key {
            Key::Named(NamedKey::ArrowUp) => Button::DPadUp,
            Key::Named(NamedKey::ArrowDown) => Button::DPadDown,
            Key::Named(NamedKey::ArrowLeft) => Button::DPadLeft,
            Key::Named(NamedKey::ArrowRight) => Button::DPadRight,
            Key::Named(NamedKey::Tab) => {
                self.focus = Some(self.focus.map_or(0, |i| (i + 1) % self.targets.len()));
                return true;
            }
            _ => return false,
        };
        if matches!(button, Button::DPadUp | Button::DPadDown)
            && let Some((_, action)) = self.focus.and_then(|i| self.targets.get(i))
            && let Some(index) = self.list_targets.iter().position(|(_, a)| a == action)
        {
            let rects: Vec<_> = self.list_targets.iter().map(|(r, _)| *r).collect();
            if let Some(next) = gamepad::focus_step_strict(rects[index], button, &rects)
                && let Some(view) = self.list_view
            {
                let (rect, action) = self.list_targets[next];
                let scroll = if let Some(chooser) = &mut self.chooser {
                    &mut chooser.scroll
                } else if let Some(modal) = &mut self.catalog.project_modal {
                    &mut modal.scroll
                } else {
                    &mut self.catalog.scroll
                };
                *scroll = super::gesture::reveal(*scroll, rect, view);
                self.pending_focus = Some(action);
                self.focus = None;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                return true;
            }
        }
        self.focus = Some(
            if let Some(index) = self.focus.filter(|i| *i < self.targets.len()) {
                let rects: Vec<_> = self.targets.iter().map(|(rect, _)| *rect).collect();
                gamepad::focus_step_rect(rects[index], button, &rects).unwrap_or(index)
            } else {
                0
            },
        );
        true
    }

    pub(super) fn draw_pages(&mut self) -> Result<()> {
        // Page drawing borrows `self` mutably (settings and the project modal do), so lend the
        // renderer and its resources out as plain locals while the frame is built, and put them
        // back whatever the result is.
        let Some(mut r) = self.renderer.take() else {
            return Ok(());
        };
        let Some(gui) = self.gui.take() else {
            self.renderer = Some(r);
            return Ok(());
        };
        // Restore the classic v1.0 adaptive dark-glass palette over live wallpapers by default;
        // when the user disables live wallpapers or picks a solid/gradient theme preset, apply it.
        let saved_theme = horizon_client::ui_theme::active_theme();
        let launcher_theme = if self.catalog.config.use_wallpaper_background {
            let ui_opacity = self.catalog.config.theme.ui_opacity.clamp(0.10, 1.0);
            let scale_a = |base: u8, min_a: u8| -> u8 {
                ((f32::from(base) * ui_opacity).round() as u32)
                    .clamp(u32::from(min_a), 255) as u8
            };
            let fg_a = ((255.0 * (0.45 + 0.55 * ui_opacity)).round() as u32).clamp(90, 255) as u8;
            let mut glass = saved_theme;
            glass.is_light = false;
            glass.ui_opacity = ui_opacity;
            glass.bg_solid = color::hex(0x151922, scale_a(235, 16));
            glass.sidebar_bg = color::hex(0x10151c, scale_a(205, 16));
            glass.header_bg = color::hex(0x151922, scale_a(205, 16));
            glass.surface = color::hex(0x151922, scale_a(175, 16));
            glass.surface_dim = color::hex(0x10151c, scale_a(155, 14));
            glass.surface_bright = color::hex(0x3a4251, scale_a(185, 18));
            glass.surface_selected = color::hex(0xaaa0c8, scale_a(155, 18));
            glass.border = color::hex(0xe5dbf5, scale_a(155, 24));
            glass.border_strong = color::hex(0xfaf5ff, scale_a(205, 42));
            glass.accent = color::hex(0xc7b9df, fg_a);
            glass.accent_soft = color::hex(0xaaa0c8, scale_a(130, 14));
            glass.on_accent = color::hex(0x181321, fg_a);
            glass.accent_text = color::hex(0xeee6ff, fg_a);
            glass.text_primary = color::hex(0xffffff, fg_a);
            glass.text_muted = color::hex(0xd9d3e5, fg_a);
            if let Some([r, g, b]) = self.wallpaper_color {
                let [ar, ag, ab] = self.wallpaper_accent.unwrap_or([r, g, b]);
                let rgb = |r: u8, g: u8, b: u8| {
                    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
                };
                let mix = |a: u8, b: u8, num: u16, den: u16| -> u8 {
                    ((u16::from(a) * (den - num) + u16::from(b) * num) / den).min(255) as u8
                };
                let surf = [
                    mix(r, ar, 28, 100),
                    mix(g, ag, 28, 100),
                    mix(b, ab, 28, 100),
                ];
                let dark = |v: u8| (u16::from(v) * 18 / 100 + 11).min(78) as u8;
                let deeper = |v: u8| (u16::from(v) * 14 / 100 + 8).min(64) as u8;
                let medium = |v: u8| (u16::from(v) * 58 / 100 + 44).min(215) as u8;
                let bright = |v: u8| (u16::from(v) * 58 / 100 + 108).min(250) as u8;
                let accent_rgb_tuple = (bright(ar), bright(ag), bright(ab));
                let accent_hex = rgb(accent_rgb_tuple.0, accent_rgb_tuple.1, accent_rgb_tuple.2);
                let accent_luma = u16::from(accent_rgb_tuple.0) * 3
                    + u16::from(accent_rgb_tuple.1) * 6
                    + u16::from(accent_rgb_tuple.2);
                let muted_hex = rgb(
                    mix(220, accent_rgb_tuple.0, 24, 100),
                    mix(216, accent_rgb_tuple.1, 24, 100),
                    mix(232, accent_rgb_tuple.2, 24, 100),
                );
                glass.bg_solid = color::hex(
                    rgb(dark(surf[0]), dark(surf[1]), dark(surf[2])),
                    scale_a(236, 16),
                );
                glass.sidebar_bg = color::hex(
                    rgb(deeper(surf[0]), deeper(surf[1]), deeper(surf[2])),
                    scale_a(212, 16),
                );
                glass.header_bg = color::hex(
                    rgb(dark(surf[0]), dark(surf[1]), dark(surf[2])),
                    scale_a(212, 16),
                );
                glass.surface = color::hex(
                    rgb(dark(surf[0]), dark(surf[1]), dark(surf[2])),
                    scale_a(188, 16),
                );
                glass.surface_dim = color::hex(
                    rgb(deeper(surf[0]), deeper(surf[1]), deeper(surf[2])),
                    scale_a(168, 14),
                );
                glass.surface_bright = color::hex(
                    rgb(medium(ar), medium(ag), medium(ab)),
                    scale_a(185, 18),
                );
                glass.surface_selected = color::hex(
                    rgb(medium(ar), medium(ag), medium(ab)),
                    scale_a(175, 18),
                );
                glass.border = color::hex(accent_hex, scale_a(165, 24));
                glass.border_strong = color::hex(accent_hex, scale_a(225, 42));
                glass.accent = color::hex(accent_hex, fg_a);
                glass.accent_soft = color::hex(
                    rgb(medium(ar), medium(ag), medium(ab)),
                    scale_a(145, 14),
                );
                glass.on_accent = color::hex(
                    if accent_luma > 1350 {
                        0x14101C
                    } else {
                        0xFFFFFF
                    },
                    fg_a,
                );
                glass.accent_text = glass.accent;
                glass.text_muted = color::hex(muted_hex, fg_a);
            }
            glass
        } else {
            self.catalog.config.theme.resolve()
        };
        horizon_client::ui_theme::set_active_theme(launcher_theme);
        let result = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.draw_pages_with(&mut r, &gui)
        })) {
            Ok(res) => res,
            Err(_) => {
                horizon_client::ui_theme::reset_atlas();
                Err("Recovered from a launcher UI frame panic".into())
            }
        };
        horizon_client::ui_theme::set_active_theme(saved_theme);
        if result.is_ok() && self.anim.intro_done && !r.suspended {
            crate::android::first_frame_shown();
        }
        self.renderer = Some(r);
        self.gui = Some(gui);
        result
    }

    /// The launcher and control editor share the selected live background or theme background.
    fn draw_scene_background(&mut self, ui: &mut Ui, w: f32, full_h: f32) {
        self.anim.scene_size = [w, full_h];
        // The Winter Event's field follows the screen it falls over; a rotation rebinds it.
        self.anim
            .snow
            .get_or_insert_with(|| horizon_client::launcher_fx::Snow::new(w, full_h, SNOW_SEED))
            .resize(w, full_h);
        if !self.catalog.config.use_wallpaper_background {
            let theme = horizon_client::ui_theme::active_theme();
            ui.draw_theme_background(0.0, 0.0, w, full_h, &theme);
            return;
        }
        // Auto's middle tier holds the live background as its still poster: the page keeps its
        // look, but the 4K decode and its per-frame upload stop. A page that is already drawing a
        // cached poster is not changed by this, and turning Auto off restores the video at once.
        let hold_live = self.catalog.config.launcher_auto_perf
            && self.anim.tier != horizon_client::launcher_profile::AutoTier::Full
            && self.wallpaper_has_frame;
        let sensitivity = self.catalog.config.scene_gyro_sensitivity.min(300) as f32 / 100.0;
        let motion_ok = sensitivity > 0.0 && !horizon_client::ui_theme::motion::reduced_motion()
            && self.focused && self.control_editor.is_none();
        let rotation = if motion_ok {
            use std::cell::Cell;
            thread_local! {
                static ROT_CACHE: Cell<Option<(std::time::Instant, i32)>> = const { Cell::new(None) };
            }
            ROT_CACHE.with(|cache| {
                let now = std::time::Instant::now();
                if let Some((at, rot)) = cache.get()
                    && now.duration_since(at) < std::time::Duration::from_millis(250)
                {
                    rot
                } else {
                    let rot = crate::platform::display_rotation();
                    cache.set(Some((now, rot)));
                    rot
                }
            })
        } else {
            0
        };
        let delta = crate::device_runtime::gyro(motion_ok, sensitivity.max(0.1), rotation);
        for (offset, change) in self.anim.scene_offset.iter_mut().zip(delta) {
            *offset = (*offset + change * 0.018).clamp(-1.0, 1.0);
            if !motion_ok { *offset = 0.0; }
        }
        ui.fill(0.0, 0.0, w, full_h, color::hex(0x10111a, 255));
        if let Some(rel) = self.catalog.config.custom_wallpaper_path.clone() {
            if !self.catalog.config.custom_wallpaper_is_video {
                if let Some((pw, ph, rgba)) = &self.custom_photo_rgba {
                    let scale = (w / *pw as f32).max(full_h / *ph as f32) * 1.30;
                    let sw = *pw as f32 * scale;
                    let sh = *ph as f32 * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    let upload = if self.custom_photo_dirty {
                        self.custom_photo_dirty = false;
                        Some(rgba.clone())
                    } else {
                        None
                    };
                    ui.video_scene(*pw, *ph, upload, x, y, sw, sh);
                } else if let Some((poster_rel, pw, ph, rgba)) = &self.custom_poster
                    && poster_rel == &rel
                {
                    let scale = (w / *pw as f32).max(full_h / *ph as f32) * 1.30;
                    let sw = *pw as f32 * scale;
                    let sh = *ph as f32 * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    let upload = if self.custom_poster_dirty {
                        self.custom_poster_dirty = false;
                        Some(rgba.clone())
                    } else {
                        None
                    };
                    ui.video_scene(*pw, *ph, upload, x, y, sw, sh);
                }
            } else {
                let [frame_w, frame_h] = self.wallpaper_frame_size;
                let expected = frame_w as usize * frame_h as usize * 4;
                let frame = if self.focused && expected > 0 && !hold_live {
                    crate::native_ime::wallpaper_frame(expected, &mut self.wallpaper_buffer)
                } else {
                    None
                };
                if let Some(bytes) = frame.as_ref() {
                    self.wallpaper_has_frame = true;
                    if self
                        .custom_poster
                        .as_ref()
                        .is_none_or(|(poster_rel, _, _, _)| poster_rel != &rel)
                        && frame_w > 0
                        && frame_h > 0
                    {
                        let thumb_bytes = bytes.clone();
                        let home = self.home.clone();
                        let rel_bg = rel.clone();
                        self.custom_poster = Some((
                            rel.clone(),
                            frame_w,
                            frame_h,
                            thumb_bytes.clone(),
                        ));
                        self.custom_poster_dirty = false;
                        std::thread::spawn(move || {
                            crate::wallpapers::save_custom_poster_rgba(
                                &home,
                                &rel_bg,
                                frame_w,
                                frame_h,
                                &thumb_bytes,
                            );
                        });
                    }
                    if (self.wallpaper_color.is_none()
                        || self.last_theme_sample.elapsed() >= std::time::Duration::from_millis(300))
                        && let Some((base, accent)) = crate::wallpapers::sample_theme_colors(bytes)
                    {
                        self.last_theme_sample = std::time::Instant::now();
                        self.wallpaper_color = Some(match self.wallpaper_color {
                            Some(old) => std::array::from_fn(|i| {
                                ((u16::from(old[i]) * 15 + u16::from(base[i])) / 16) as u8
                            }),
                            None => base,
                        });
                        self.wallpaper_accent = Some(match self.wallpaper_accent {
                            Some(old) => std::array::from_fn(|i| {
                                ((u16::from(old[i]) * 15 + u16::from(accent[i])) / 16) as u8
                            }),
                            None => accent,
                        });
                    }
                }
                if !self.wallpaper_has_frame
                    && let Some((poster_rel, pw, ph, rgba)) = &self.custom_poster
                    && poster_rel == &rel
                {
                    let scale = (w / *pw as f32).max(full_h / *ph as f32) * 1.30;
                    let sw = *pw as f32 * scale;
                    let sh = *ph as f32 * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    let upload = if self.custom_poster_dirty {
                        self.custom_poster_dirty = false;
                        Some(rgba.clone())
                    } else {
                        None
                    };
                    ui.video_scene(*pw, *ph, upload, x, y, sw, sh);
                }
                if self.wallpaper_has_frame {
                    let [src_w, src_h] = [
                        self.custom_video_source_size[0].max(1) as f32,
                        self.custom_video_source_size[1].max(1) as f32,
                    ];
                    let scale = (w / src_w).max(full_h / src_h) * 1.30;
                    let sw = src_w * scale;
                    let sh = src_h * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    ui.video_scene(frame_w, frame_h, frame, x, y, sw, sh);
                }
            }
        } else {
            let index = crate::wallpapers::effective_index(self.catalog.config.wallpaper_index);
            if index == crate::wallpapers::DEFAULT_INDEX {
                static SCENE: std::sync::OnceLock<Option<image::RgbaImage>> =
                    std::sync::OnceLock::new();
                let scene = SCENE.get_or_init(|| {
                    image::load_from_memory(include_bytes!("../../assets/vortex-valley-poster.png"))
                        .ok()
                        .map(|image| image.to_rgba8())
                });
                if let Some(scene) = scene {
                    // Cover-fit with overscan, leaving room for generous bounded gyro parallax.
                    let scale =
                        (w / scene.width() as f32).max(full_h / scene.height() as f32) * 1.30;
                    let sw = scene.width() as f32 * scale;
                    let sh = scene.height() as f32 * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    ui.scene_image(scene.width(), scene.height(), scene.as_raw(), x, y, sw, sh);
                }
            } else {
                if !self.wallpaper_has_frame
                    && self.bg_poster.as_ref().is_none_or(|(idx, _, _, _)| *idx != index)
                    && self.bg_poster_requested != Some(index)
                {
                    self.bg_poster_requested = Some(index);
                    let (tx, rx) = mpsc::channel();
                    let home_bg = self.home.clone();
                    self.bg_poster_worker = Some(rx);
                    std::thread::spawn(move || {
                        if let Some((pw, ph, rgba, palette)) =
                            crate::wallpapers::load_or_extract_poster(&home_bg, index)
                        {
                            let _ = tx.send((index, pw, ph, rgba, palette));
                        }
                    });
                }
                if self.wallpaper_previews.get(index).is_some_and(Option::is_none)
                    && let Some((pw, ph, rgba, palette)) =
                        crate::wallpapers::load_local_preview(&self.home, index)
                {
                    self.wallpaper_previews[index] = Some((pw, ph, rgba));
                    self.wallpaper_preview_palettes[index] = palette;
                    self.bg_poster_dirty = true;
                    if self.wallpaper_color.is_none()
                        && let Some((base, accent)) = palette
                    {
                        self.wallpaper_color = Some(base);
                        self.wallpaper_accent = Some(accent);
                    }
                }
                if !self.wallpaper_has_frame {
                    let poster_slice = self
                        .bg_poster
                        .as_ref()
                        .filter(|(idx, _, _, _)| *idx == index)
                        .map(|(_, pw, ph, rgba)| (*pw, *ph, rgba))
                        .or_else(|| {
                            self.wallpaper_previews
                                .get(index)
                                .and_then(Option::as_ref)
                                .map(|(pw, ph, rgba)| (*pw, *ph, rgba))
                        });
                    if let Some((pw, ph, rgba)) = poster_slice {
                        let scale = (w / pw as f32).max(full_h / ph as f32) * 1.30;
                        let sw = pw as f32 * scale;
                        let sh = ph as f32 * scale;
                        let dx = (sw - w) * 0.5;
                        let dy = (sh - full_h) * 0.5;
                        let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                        let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                        let upload = if self.bg_poster_dirty {
                            self.bg_poster_dirty = false;
                            Some(rgba.clone())
                        } else {
                            None
                        };
                        ui.video_scene(pw, ph, upload, x, y, sw, sh);
                    }
                }
            }
            if let Some(item) = crate::wallpapers::WALLPAPERS.get(index) {
                let [frame_w, frame_h] = self.wallpaper_frame_size;
                let expected = frame_w as usize * frame_h as usize * 4;
                // Keep the last uploaded frame visible across transient focus changes.
                let frame = if self.focused && expected > 0 && !hold_live {
                    crate::native_ime::wallpaper_frame(expected, &mut self.wallpaper_buffer)
                } else {
                    None
                };
                if let Some(bytes) = frame.as_ref() {
                    self.wallpaper_has_frame = true;
                    if (self.wallpaper_color.is_none()
                        || self.last_theme_sample.elapsed() >= std::time::Duration::from_millis(300))
                        && let Some((base, accent)) = crate::wallpapers::sample_theme_colors(bytes)
                    {
                        self.last_theme_sample = std::time::Instant::now();
                        self.wallpaper_color = Some(match self.wallpaper_color {
                            Some(old) => std::array::from_fn(|i| ((u16::from(old[i]) * 15 + u16::from(base[i])) / 16) as u8),
                            None => base,
                        });
                        self.wallpaper_accent = Some(match self.wallpaper_accent {
                            Some(old) => std::array::from_fn(|i| ((u16::from(old[i]) * 15 + u16::from(accent[i])) / 16) as u8),
                            None => accent,
                        });
                    }
                }
                if self.wallpaper_has_frame {
                    let scale = (w / item.width as f32).max(full_h / item.height as f32) * 1.30;
                    let sw = item.width as f32 * scale;
                    let sh = item.height as f32 * scale;
                    let dx = (sw - w) * 0.5;
                    let dy = (sh - full_h) * 0.5;
                    let x = -dx + self.anim.scene_offset[0] * dx * 0.95;
                    let y = -dy + self.anim.scene_offset[1] * dy * 0.95;
                    ui.video_scene(frame_w, frame_h, frame, x, y, sw, sh);
                }
            }
        }
        // A restrained veil keeps the landscape visible and the white controls readable,
        // scaling with UI Opacity so transparent UI shows the background vividly.
        if !self.hide_ui {
            let veil_a = (42.0 * self.catalog.config.theme.ui_opacity.clamp(0.10, 1.0)).round() as u8;
            ui.fill(0.0, 0.0, w, full_h, color::hex(0x10111d, veil_a));
        }
    }

    /// The Winter Event's snow, drawn over whatever background is on and under the pages, so
    /// every page gets the same weather. Off draws nothing at all: the launcher is then exactly
    /// the launcher it was before the event.
    fn draw_winter_snow(&mut self, ui: &mut Ui, w: f32, full_h: f32) {
        if !self.catalog.config.winter_event {
            self.anim.snow_on = false;
            return;
        }
        // Motion off holds the flakes still: the weather stays, it just stops. So does Auto, when
        // it has settled on the stillest tier for this phone: a field that does not move must not
        // keep waking the page either.
        let moving = !horizon_client::ui_theme::motion::reduced_motion()
            && !(self.catalog.config.launcher_auto_perf
                && self.anim.tier == horizon_client::launcher_profile::AutoTier::Still);
        self.anim.snow_on = moving;
        let snow = self
            .anim
            .snow
            .get_or_insert_with(|| horizon_client::launcher_fx::Snow::new(w, full_h, SNOW_SEED));
        snow.resize(w, full_h);
        snow.on = true;
        if moving {
            let dt = self.anim.last_tick_dt;
            snow.step(dt);
        }
        let ([fx, fy, fw, fh], frost) = horizon_client::launcher_fx::Snow::frost(w, full_h);
        ui.fill(fx, fy, fw, fh, frost);
        for flake in &snow.flakes {
            let x = snow.draw_x(flake);
            let flake_color = horizon_client::launcher_fx::Snow::flake_color(flake);
            let paint = if moving {
                flake_color
            } else {
                // Still: a touch fainter, so a held frame does not look like a dirty screen.
                let a = (((flake_color >> 24) & 0xFF) as f32 * 0.8) as u32;
                (a << 24) | (flake_color & 0x00FF_FFFF)
            };
            ui.rounded(x - flake.size * 0.5, flake.y - flake.size * 0.5,
                flake.size, flake.size, flake.size * 0.5, paint);
        }
    }

    /// Draws one launcher frame with the renderer lent out (see `draw_pages`).
    /// The world written most recently in `saves`, as `(display name, folder)`: the one the
    /// Continue chip offers and the one Worlds would open by default. `None` before there is a
    /// world at all, so neither Home nor the chip ever shows an empty promise.
    fn newest_world_name(&self) -> Option<(String, String)> {
        let saves = self.catalog.config.game_home(&self.home).join("saves");
        let modified = |path: &std::path::Path| {
            std::fs::metadata(path.join("level.dat"))
                .and_then(|m| m.modified())
                .ok()
        };
        let newest = std::fs::read_dir(&saves).ok().and_then(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.join("level.dat").is_file())
                .reduce(|best, next| match (modified(&next), modified(&best)) {
                    (Some(a), Some(b)) if a > b => next,
                    (Some(_), None) => next,
                    _ => best,
                })
        })?;
        let folder = newest.file_name()?.to_string_lossy().into_owned();
        let name = self
            .catalog
            .worlds
            .iter()
            .find(|w| w.folder == folder)
            .map(|w| w.name.clone())
            .unwrap_or_else(|| folder.clone());
        Some((name, folder))
    }

    fn draw_pages_with(&mut self, r: &mut Renderer, gui: &game::UiResources) -> Result<()> {
        if r.suspended {
            return Ok(());
        }
        // The power saver works while the launcher is in front: it keeps a static page from
        // waking the GPU sixty times a second and dims the wallpaper's animation. It writes only
        // the hidden saver file; no page, layout or control of the launcher changes.
        // The same game home the Settings row saves to, so both sides read one file.
        let home = self.catalog.config.game_home(&self.home);
        crate::launcher_power_tick(&home, self.focused, self.bg_poster.is_some());
        // The launcher's own frame, as the pacer measured it. One sample per drawn frame: this is
        // what the Performance readout shows and what Auto decides from.
        self.anim.frame_window.push(self.anim.last_tick_dt * 1000.0);
        // Deferred startup work. The first second of a launch belongs to the page the player is
        // looking at: the wallpaper decode (a 4K readback) and the music catalogue's network
        // fetches wait for it rather than competing with the first frames.
        let first_frame = !self.anim.intro_done;
        // Essential launcher controls must not depend on receiving enough redraws
        // to finish a startup animation. Slow devices can otherwise remain with
        // a partially visible navigation bar and no Play button.
        let reveal: f32 = 1.0;
        custom_background_poll(&self.home, first_frame);
        self.poll_wallpaper_previews();
        self.targets.clear();
        SLIDER_TRACK_TARGETS.with(|t| t.borrow_mut().clear());
        self.list_targets.clear();
        self.list_view = None;

        if let Some(road) = &mut self.road_game {
            road.tick(self.focused);
            let mut b = HudBatch::new([r.config.width, r.config.height]);
            let mut ui = Ui::mobile(&gui.atlas, &mut b, (0.0, 0.0));
            draw_cross_road(&mut ui, &mut self.targets, road);
            ui.finish();
            if !r.render(&game::loading_frame(&b))? && !b.patches.is_empty() {
                horizon_client::ui_theme::reset_atlas();
            }
            return Ok(());
        }

        // Keep the same wallpaper behind the full-screen touch layout editor.
        if self.control_editor.is_some() {
            let game_home = self.catalog.config.game_home(&self.home);
            let prev_cwd = std::env::current_dir().ok();
            let _ = std::env::set_current_dir(&game_home);
            let mut b = HudBatch::new([r.config.width, r.config.height]);
            {
                let mut ui = Ui::mobile(&gui.atlas, &mut b, (0.0, 0.0));
                let (w, h) = (ui.w, ui.h);
                self.draw_scene_background(&mut ui, w, h);
                ui.finish();
            }
            let tc = self.control_editor.as_mut().expect("editor is open");
            tc.viewport(r.config.width, r.config.height);
            let profile_name = tc.settings.active_profile.clone();
            horizon_client::touch_ui::draw_hud_editor(tc, &mut b, &gui.atlas, &profile_name, None);
            if let Some(prev) = prev_cwd {
                let _ = std::env::set_current_dir(prev);
            }
            let rendered = r.render(&game::loading_frame(&b));
            self.recycle_wallpaper_buffer(&mut b);
            if !rendered? && !b.patches.is_empty() {
                horizon_client::ui_theme::reset_atlas();
            }
            return Ok(());
        }

        let mut b = HudBatch::new([r.config.width, r.config.height]);
        let mut ui = Ui::mobile(&gui.atlas, &mut b, (0.0, 0.0));
        // Keep ui.w and ui.h synchronized with Launcher::ui_density(). When the soft keyboard is
        // active, compute ime_top_dp and bias scroll offsets / modal Y positions instead of shrinking ui.h.
        let ime_top_dp = if self.catalog.editing.is_some() {
            crate::native_ime::viewport_bottom()
                .map(|bottom_px| (bottom_px as f32 / ui.density).clamp(110.0, ui.h))
        } else {
            None
        };
        let (w, full_h) = (ui.w, ui.h);
        // The dock is a column on the right, not a bar at the foot, so the whole height is the
        // page's: the old 54 dp reserve left a blank strip under every page and pushed the
        // home band up off the bottom.
        let h = full_h;
        ui.h = h;
        self.draw_scene_background(&mut ui, w, full_h);
        // Weather sits above the background and under everything the player touches.
        self.draw_winter_snow(&mut ui, w, full_h);
        let header_right = w - DOCK_W - 16.0;
        // The top row's four pills need this much line before the dock starts; narrower than
        // that they shorten (Music / Items / Theme) and Discord drops under the brand pill.
        let top_compact = header_right < 620.0;
        let hide_ui_rect = [w - DOCK_W - 8.0, 10.0, 72.0, 30.0];

        if self.hide_ui {
            button(
                &mut ui,
                &mut self.targets,
                hide_ui_rect,
                "Show UI",
                Action::ToggleHideUi,
                true,
            );
        } else if self.catalog.page == Page::Music {
            ui.h = full_h;
            // The music page is full-bleed by design (its sheet is the whole surface), so it keeps
            // the screen; the dock's own column is drawn over it afterwards.
            self.draw_music_stage(&mut ui, w, full_h, ime_top_dp);
            // Sort, downloads and save-to-playlist are the page's own modals: the stage does not
            // draw them, so they are asked for separately (they clear `targets` when they open).
            self.draw_music_modals(&mut ui, w, full_h, ime_top_dp);
        } else if self.catalog.page == Page::Vortex {
            // Vortex Settings' own page, inside the same content rectangle every page gets, so
            // the dock, the header and the sheet stay the launcher's.
            let settings = crate::vortex_launcher_settings(&self.home);
            let line = crate::vortex_page::status_line(&settings);
            // The same content column every page opens in (the dock owns the right edge).
            let content_x = (w * 0.34).max(260.0);
            let content_w = (w - content_x - DOCK_W - 18.0).max(160.0);
            // The page reports where it drew each card; `Action` itself stays in this file and
            // stays `Copy`, so the page hands back an index and the click is looked up here.
            let mut cards = Vec::new();
            crate::vortex_page::draw(
                &mut ui,
                content_x,
                content_w,
                h,
                &settings,
                &line,
                &mut cards,
            );
            self.targets
                .extend(cards.into_iter().map(|(rect, index)| (rect, Action::VortexCard(index))));
        } else if self.catalog.page == Page::ThemeShelf {
            let content_x = (w * 0.34).max(260.0);
            let content_w = (w - content_x - DOCK_W - 18.0).max(160.0);
            self.draw_theme_shelf(&mut ui, content_x, content_w, h);
        } else if self.catalog.page == Page::Clients {
            let content_x = (w * 0.34).max(260.0);
            let content_w = (w - content_x - DOCK_W - 18.0).max(160.0);
            self.draw_clients_page(&mut ui, content_x, content_w, h);
        } else if self.catalog.page == Page::SkinOnline {
            ui.h = full_h;
            self.skin_online.draw(
                &mut ui,
                &mut self.targets,
                &mut self.wardrobe,
                &self.catalog.skin_online_query,
                self.catalog.editing,
                w,
                full_h,
                ime_top_dp,
            );
        } else {
        let account_name = self.login.profile.clone().unwrap_or_else(|| self.catalog.config.name.clone());
        // Brand and account enter first, followed by the avatar and navigation.
        ui.set_stagger_transition((reveal * 3.0).min(1.0), 0.0, 0.0);
        // The brand pill carries the sheet's own rainbow mark (the app icon's, keyed off its black
        // plate so it sits on the glass) beside the launcher's name; the account pill below it
        // keeps the avatar and the player name.
        ui.glass([12.0, 8.0, BRAND_W, 40.0], 20.0, 0.6);
        ui.vortex_logo(29.0, 28.0, 30.0, 1.0);
        ui.text(Face::SemiBold, 15.5, 52.0, 12.0, my3_text(), "Vortex+");
        ui.text(Face::Regular, 8.6, 52.5, 30.0,
            color::with_alpha(my3_muted(), 0.92), &format!("ANDROID {}", crate::backend::VERSION));
        let account_rect = [12.0, 52.0, 128.0, 36.0];
        ui.glass(account_rect, 18.0, 0.25);
        self.wardrobe.draw_head(&mut ui, 18.0, 57.0, 30.0);
        let label = ui.fit_text(Face::Medium, 11.0, &account_name, 72.0);
        ui.text(Face::Medium, 11.0, 49.0, 63.0, my3_text(), &label);
        self.targets.push((account_rect, Action::Account));
        // The header's right cluster stops where the dock begins.
        let discord_space = header_right - 378.0 - 8.0;
        let discord_rect = if discord_space >= 104.0 {
            [218.0, 11.0, discord_space.min(148.0), 34.0]
        } else {
            let max_disc = (header_right - 234.0).clamp(84.0, 136.0);
            [118.0, 55.0, max_disc, 34.0]
        };
        // Header pills share one height and one shape; the width is whatever the line leaves,
        // so on a narrow screen they read as short pills rather than stubs.
        let pill_h = 34.0;
        ui.glass([discord_rect[0], discord_rect[1], discord_rect[2], pill_h], pill_h * 0.5, 0.25);
        if discord_rect[2] > 0.0 {
            self.targets.push((discord_rect, Action::Discord));
        }
        let discord_face = if discord_rect[2] < 118.0 { 10.5 } else { 12.0 };
        ui.centered_fit(Face::Medium, discord_face, discord_rect, my3_text(),
            if top_compact { "Discord" } else { "Join our Discord" });
        if top_compact {
            let bg_w = 72.0;
            let inv_w = 72.0;
            let mus_w = 62.0;
            let rx0 = (header_right - bg_w).max(216.0);
            let rx1 = (rx0 - 6.0 - inv_w).max(140.0);
            let rx2 = (rx1 - 6.0 - mus_w).max(74.0);
            button(&mut ui, &mut self.targets, [rx2, 12.0, mus_w, 34.0],
                "Music", Action::OpenMusic, false);
            button(&mut ui, &mut self.targets, [rx1, 12.0, inv_w, 34.0],
                "Items", Action::Page(Page::Inventory), self.catalog.page == Page::Inventory);
            button(&mut ui, &mut self.targets, [rx0, 12.0, bg_w, 34.0],
                "Theme", Action::OpenWallpapers, false);
        } else {
            button(&mut ui, &mut self.targets, [header_right - 366.0, 12.0, 88.0, 34.0],
                "Musics", Action::OpenMusic, false);
            button(&mut ui, &mut self.targets, [header_right - 270.0, 12.0, 100.0, 34.0],
                "Inventory", Action::Page(Page::Inventory), self.catalog.page == Page::Inventory);
            button(&mut ui, &mut self.targets, [header_right - 162.0, 12.0, 162.0, 34.0],
                "Background images", Action::OpenWallpapers, false);
        }

        ui.set_stagger_transition((reveal * 3.0).min(1.0), 0.0, 0.0);
        let page = self.catalog.page;
        if page == Page::Play {
            button(
                &mut ui,
                &mut self.targets,
                hide_ui_rect,
                "Hide UI",
                Action::ToggleHideUi,
                false,
            );
            // Skin Online follows Discord: beside it when Discord is on the first line, and
            // under the brand pill (here) when the header had to wrap Discord down.
            let so_rect = if discord_rect[1] > 40.0 || discord_space < 104.0 {
                let x0 = discord_rect[0] + discord_rect[2] + 6.0;
                let avail = (header_right - x0).max(74.0);
                [x0.min(header_right - avail), 55.0, avail.min(106.0), 34.0]
            } else {
                [BRAND_W + 20.0, 54.0, 106.0, 34.0]
            };
            button(
                &mut ui,
                &mut self.targets,
                so_rect,
                "Skin Online",
                Action::OpenSkinOnline,
                true,
            );
        }
        let target_shift = if page == Page::Play { 0.0 } else { 1.0 };
        if horizon_client::ui_theme::motion::reduced_motion() {
            self.anim.scene_shift = target_shift;
        } else {
            let dt = self.anim.last_tick.elapsed().as_secs_f32().clamp(0.001, 0.05);
            self.anim.scene_shift += (target_shift - self.anim.scene_shift) * (dt * 10.0).min(1.0);
        }
        // Home keeps the middle clear for the character; the dock owns the right edge, and a
        // page's content opens in the column left of it.
        let content_x = (w * 0.34).max(260.0);
        let content_w = (w - content_x - DOCK_W - 18.0).max(160.0);
        let t = self.anim.scene_shift;
        // The character stands in the middle of Home, between the brand pill and the dock; a
        // page slides it into the left column and keeps the middle for its content. Only the
        // centre moves, the height stays, and the scene reads its aspect from the rect.
        // One scale for the whole scene: the character is drawn 160 x 200 units, so a column
        // that leaves room for it under the header and above the band sets the size. Bigger UI
        // scales (a wider dock, a taller band) shrink the column and the skin with it, which is
        // what keeps the home readable on a phone instead of the model swallowing the screen.
        // The band at the foot is three rows and their gutters tall (the Play card is taller than
        // the pills), and the character stops above it: no overlap at any density.
        let band_scale = (h / 460.0).clamp(0.82, 1.18);
        let band_h = (30.0 * band_scale).round() * 2.0 + (40.0 * band_scale).round() + 12.0 + 10.0;
        let scene_y = 84.0;
        let scene_h = (h - scene_y - band_h - 8.0).max(120.0);
        let scene_from_w = (w * 0.36).clamp(150.0, (w - DOCK_W - 40.0).max(150.0)).min(420.0);
        let scene_to_w = (w * 0.2).clamp(120.0, 250.0);
        let scene_mid = w * 0.5;
        let scene_left = (content_x - 12.0) * 0.5;
        let from = [scene_mid - scene_from_w * 0.5, scene_y, scene_from_w, scene_h];
        let to = [scene_left - scene_to_w * 0.5, scene_y, scene_to_w, scene_h];
        let scene_rect = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
        if reveal >= 0.14 {
            self.wardrobe.draw_scene(&mut ui, scene_rect);
        }

        let nav_pages = [
            Page::Play,
            Page::Worlds,
            Page::Mods,
            Page::Packs,
            Page::ControlsStudio,
            Page::Shaders,
            Page::Installed,
            Page::Clients,
            Page::Replays,
            Page::Skins,
            Page::Settings,
        ];
        // Every section runs down the right edge as one column of pills, in a line: the scene
        // keeps the middle of the screen and the pages open in the column beside the scene.
        // The pill's own height is the step, so the column is a single unbroken line.
        // Start right under the Hide UI pill so the two never meet; the dock then only grows
        // to its top, never over the header.
        let nav_x = w - DOCK_W - 8.0;
        let nav_y = 52.0;
        let nav_w = DOCK_W;
        let dock_avail = (h - nav_y - 6.0).max(140.0);
        let nav_step = (dock_avail / nav_pages.len() as f32).clamp(19.0, 40.0);
        let nav_h = nav_step;
        // The label and the icon grow with the pill; older builds shrank them until the dock
        // read as one long strip of tiny text.
        let nav_scale = (nav_step / 40.0).clamp(0.62, 1.0);
        let nav_label = |page: Page| -> &'static str {
            match page {
                Page::Packs => "Packs",
                Page::ControlsStudio => "Studio",
                Page::Installed => "Installs",
                Page::Clients => "Clients",
                Page::Settings => "Settings",
                other => other.name(),
            }
        };
        let selected_idx = nav_pages.iter().position(|p| *p == page).unwrap_or(0);
        let has_any_modal = self.catalog.project_modal.is_some() || self.catalog.fm_modal.is_some()
            || self.chooser.is_some() || self.login.visible || self.exit_confirmation;
        self.anim.step(page, self.catalog.settings_category,
            nav_y + selected_idx as f32 * nav_step, has_any_modal, self.catalog.sections);
        ui.set_stagger_transition(((reveal - 0.16) * 4.0).clamp(0.0, 1.0), 0.0, 0.0);
        // The rail: one glass column with a hairline accent spine. The open section is a filled
        // pill that slides between rows, and its icon chip takes the accent; the others keep a
        // quiet chip so the column still reads as one line of places rather than a list of text.
        let dock_pad = 5.0;
        let plate = [nav_x - dock_pad, nav_y - dock_pad, nav_w + dock_pad * 2.0,
            nav_step * nav_pages.len() as f32 + dock_pad * 2.0];
        ui.glass(plate, 22.0, 0.0);
        ui.fill(plate[0] + 6.0, nav_y + 6.0, 2.0, (plate[3] - 12.0).max(4.0),
            color::with_alpha(my3_accent(), 0.30));
        let pill_h = (nav_h - 4.0).max(12.0);
        ui.rounded(nav_x + 1.0, self.anim.nav_pill_y + 2.0, nav_w - 2.0, pill_h, pill_h * 0.5,
            my3_nav_active());
        ui.stroke_rounded(nav_x + 1.0, self.anim.nav_pill_y + 2.0, nav_w - 2.0, pill_h,
            pill_h * 0.5, 1.0, color::with_alpha(my3_accent(), 0.55));
        // A soft lit edge on the pill's left, so the open row reads as the raised one.
        ui.fill(nav_x + 2.0, self.anim.nav_pill_y + 2.0 + pill_h * 0.28, 2.0, pill_h * 0.44,
            color::with_alpha(my3_accent(), 0.90));
        let nav_face_size = (13.5 * nav_scale).clamp(9.4, 13.5);
        let nav_chip = (nav_h * 0.62).clamp(17.0, 26.0);
        let nav_icon = (nav_chip * 0.70).clamp(12.0, 18.0);
        for (i, item) in nav_pages.iter().enumerate() {
            let y = nav_y + i as f32 * nav_step;
            let item_progress = ((reveal - 0.24 - i as f32 * 0.045) * 5.0).clamp(0.0, 1.0);
            if item_progress <= 0.0 { continue; }
            ui.set_stagger_transition(item_progress, 0.0, y);
            let selected = *item == page;
            let face = if selected { Face::SemiBold } else { Face::Medium };
            let chip_x = nav_x + 7.0;
            let chip_y = y + (nav_h - nav_chip) * 0.5;
            ui.rounded(chip_x, chip_y, nav_chip, nav_chip, nav_chip * 0.34,
                if selected {
                    my3_accent()
                } else {
                    color::with_alpha(my3_text(), 0.07)
                });
            ui.icon(page_icon(*item), chip_x + (nav_chip - nav_icon) * 0.5,
                chip_y + (nav_chip - nav_icon) * 0.5, nav_icon,
                if selected { my3_on_accent() } else { my3_muted() });
            let text = ui.fit_text(face, nav_face_size, nav_label(*item), nav_w - nav_chip - 26.0);
            ui.text(face, nav_face_size, chip_x + nav_chip + 9.0,
                y + (nav_h - nav_face_size) * 0.5,
                if selected { my3_text() } else { my3_muted() }, &text);
            self.targets.push(([nav_x, y, nav_w, nav_h], Action::Page(*item)));
        }

        ui.set_stagger_transition(1.0, 0.0, 0.0);
        let compact = content_w < 430.0;
        let slide_y = self.anim.page_slide * 0.35;
        // A page's column is one sheet with a hairline and a top edge light; the section's name
        // and its accent rule sit above it, on the scene, so the title is never boxed in.
        if page != Page::Play {
            let panel = [content_x - 12.0, 52.0, content_w + 22.0, (h - 56.0).max(100.0)];
            ui.glass(panel, 22.0, 0.25);
        }
        let content_reveal = ((reveal - 0.25) / 0.75).clamp(0.0, 1.0);
        ui.set_stagger_transition(self.anim.page_fade.min(content_reveal), 0.0, 52.0);

        // When any catalog item (Mod, Pack, Shader) is downloading/installing, take the entire
        // middle screen to show the MY3 downloading view with Speed, ETA, and Steps.
        if let Some((source_id, _)) = self
            .catalog
            .downloading
            .as_ref()
            .filter(|_| self.catalog.busy())
        {
            let frac = self.catalog.progress_fraction().clamp(0.0, 1.0);
            self.anim.progress_smooth += (frac - self.anim.progress_smooth) * 0.25;
            let smooth_frac = self.anim.progress_smooth.clamp(0.0, 1.0).max(0.01);
            let kind = self.catalog.downloading_kind
                .unwrap_or(horizon_client::content_files::Kind::Mods);
            let total = self.catalog.downloading_total_bytes.load(Ordering::Relaxed);
            let done = self.catalog.downloading_done_bytes.load(Ordering::Relaxed);
            let stage = self.catalog.progress_stage();
            // Which step is live, from the stage text the job writes. A byte count only exists
            // while the file is being copied; conversion reads as work with no numbers.
            let lower = stage.to_ascii_lowercase();
            let step = if lower.contains("install")
                || lower.contains("select")
                || lower.contains("enable")
                || frac >= 0.9
            {
                3
            } else if lower.contains("check")
                || lower.contains("validat")
                || lower.contains("verif")
                || frac >= 0.72
            {
                2
            } else if lower.contains("download")
                || lower.contains("fetch")
                || lower.contains("porting")
                || lower.contains("compil")
                || frac >= 0.12
            {
                1
            } else {
                0
            };
            let transferring = !(lower.contains("download") || lower.contains("fetch"))
                && step >= 1
                && step <= 3;
            let speed = if transferring || self.catalog.is_paused() {
                None
            } else {
                let s = self.catalog.transfer.speed_mib_s;
                (s > 0.01).then_some(s)
            };
            let eta = match (speed, total > 0) {
                (Some(s), true) if s > 0.01 => {
                    let rem = total.saturating_sub(done) as f64 / 1_048_576.0;
                    Some((rem / s).ceil() as u64)
                }
                _ => None,
            };
            let source_label = source_id.label();
            let kind_label = install_kind_label(kind);
            let target = format!("Profile {} · Minecraft 26.3", self.catalog.config.profile + 1);
            let title = if self.catalog.downloading_title.is_empty() {
                "Add-on".to_owned()
            } else {
                self.catalog.downloading_title.clone()
            };
            let view = InstallView {
                title: &title,
                folder: kind.folder(),
                kind_label,
                source_label,
                target_label: &target,
                stage: &stage,
                fraction: smooth_frac,
                bytes: (total > 0).then_some((done.min(total), total)),
                speed,
                eta_secs: eta,
                transferring,
                paused: self.catalog.is_paused(),
                step,
                steps: &["Get", "Download", "Check", "Install"],
                icon: match kind {
                    horizon_client::content_files::Kind::Shaders => Icon::Shaders,
                    horizon_client::content_files::Kind::Packs => Icon::Packs,
                    horizon_client::content_files::Kind::Mods => Icon::Mods,
                },
                error: None,
            };
            draw_install_view(
                &mut ui,
                &mut self.targets,
                content_x,
                content_w,
                h,
                &view,
                Action::PauseCatalogDownload,
                Action::CancelCatalogDownload,
            );
        } else if self.catalog.page.is_catalog() && self.catalog.install_receipt.is_some() {
            let receipt = self.catalog.install_receipt.clone().unwrap_or_default();
            let game = self.catalog.config.game_home(&self.home);
            let verdict = receipt.verdict(&game);
            draw_install_done(
                &mut ui,
                &mut self.targets,
                content_x,
                content_w,
                h,
                &receipt,
                verdict.as_ref(),
            );
        } else if page == Page::Play {
            use horizon_client::official_install::InstallStage;
            let installed = self.installed_for_display();
            let installing = self.worker.is_some();
            let progress = *self.install.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if installing {
                let current = InstallStage::ALL
                    .iter()
                    .position(|s| *s == progress.stage)
                    .unwrap_or(0);
                let fraction = if progress.total > 0 {
                    progress.done as f32 / progress.total as f32
                } else {
                    0.0
                };
                let overall = ((current as f32 + fraction.clamp(0.0, 1.0)) / 6.0).clamp(0.02, 1.0);
                self.anim.progress_smooth += (overall - self.anim.progress_smooth) * 0.25;
                let smooth_overall = self.anim.progress_smooth.clamp(0.02, 1.0);
                let (done_mib, total_mib) =
                    if progress.stage == InstallStage::Download && progress.total > 0 {
                        (
                            progress.done as f64 / 1_048_576.0,
                            progress.total as f64 / 1_048_576.0,
                        )
                    } else {
                        (0.0, 0.0)
                    };
                let paused = self.install_paused.load(Ordering::Relaxed);
                self.install_transfer.observe(done_mib, paused);
                let sub_left = format!(
                    "Minecraft 26.3 • Profile {}",
                    self.catalog.config.profile + 1
                );
                let sub_right = if total_mib > 0.0 {
                    format!("{done_mib:.1} / {total_mib:.1} MiB")
                } else { format!("Step {} / 6", current + 1) };
                let stage_text = match progress.stage {
                    InstallStage::Download => "Downloading game resources and sound",
                    other => other.label(),
                };
                let speed = (total_mib > 0.0).then(|| self.install_transfer.speed_mib_s);
                let eta = (total_mib > 0.0)
                    .then(|| self.install_transfer.eta_secs(done_mib, total_mib))
                    .flatten();
                let view = InstallView {
                    title: "Getting your game ready",
                    folder: "Vortex+ game data",
                    kind_label: "Game resources",
                    source_label: "",
                    target_label: &sub_left,
                    stage: stage_text,
                    fraction: smooth_overall,
                    bytes: (total_mib > 0.0).then(|| {
                        (progress.done, progress.total)
                    }),
                    speed: speed.filter(|s| *s > 0.01),
                    eta_secs: eta,
                    transferring: progress.stage != InstallStage::Download,
                    paused,
                    step: current,
                    steps: &[
                        "Metadata",
                        "Download",
                        "Extract",
                        "World data",
                        "Controls",
                        "Finalize",
                    ],
                    icon: Icon::HorizonLogo,
                    error: None,
                };
                draw_install_view(
                    &mut ui,
                    &mut self.targets,
                    content_x,
                    content_w,
                    h,
                    &view,
                    Action::PauseInstall,
                    Action::CancelInstall,
                );
                let game_button = [content_x + 16.0, h - 36.0, 150.0, 29.0];
                button(&mut ui, &mut self.targets, game_button, "Play Cross the Road", Action::OpenRoadGame, true);
            } else {
                let is_launching = self.launching || self.session_worker.is_some();
                let label = if is_launching { "Launching..." } else if installed {
                    "Play Minecraft 26.3"
                } else if self.error.is_some() { "Retry installation" } else { "Download Minecraft 26.3" };
                // Home's band: one row of small controls, then Play, then the bottom line, in one
                // scaled grid. The gutters are the gaps between the rows, so the three rows fill
                // the screen's foot exactly instead of leaving a strip under the last one.
                // The band's three columns end where the dock's own grid starts, so nothing of
                // the band sits under a dock pill (the two overlapped on a phone).
                let band_x = 12.0;
                let band_w = (w - DOCK_W - 24.0).max(280.0);
                let gap = 6.0;
                let band_s = (h / 460.0).clamp(0.82, 1.18);
                let btn_h = (30.0 * band_s).round();
                let play_h = (40.0 * band_s).round();
                let step_w = (band_w - gap * 2.0) / 3.0;
                let row1_y = h - 10.0 - btn_h * 2.0 - play_h - gap * 2.0;
                let play_y = row1_y + btn_h + gap;
                let row3_y = play_y + play_h + gap;
                let play_w = (w * 0.34).clamp(210.0, 310.0);
                // The Play row is Play itself plus "Continue", when there is a world to continue.
                // There is no such row on the other pages, so their foot keeps its single button.
                let newest_world = if page == Page::Play && !is_launching {
                    self.newest_world_name()
                } else {
                    None
                };
                let has_continue = newest_world.is_some();
                let continue_w = if has_continue { 104.0 } else { 0.0 };
                let play_rect = if page == Page::Play {
                    let pw = play_w
                        .min((w - DOCK_W - 40.0).max(180.0) - continue_w)
                        .max(step_w);
                    [band_x + (band_w - pw - continue_w) * 0.5, play_y, pw, play_h]
                } else {
                    [(w - play_w).max(content_x + 16.0), h - 46.0, play_w.min(w - content_x - 22.0).max(120.0), 40.0]
                };
                ui.rounded(play_rect[0], play_rect[1], play_rect[2], play_rect[3], 20.0, my3_surface_high());
                ui.stroke_rounded(play_rect[0], play_rect[1], play_rect[2], play_rect[3], 20.0, 1.2, my3_border());
                let play_icon = (play_rect[3] * 0.4).clamp(14.0, 19.0);
                ui.icon(Icon::Play, play_rect[0] + 16.0,
                    play_rect[1] + (play_rect[3] - play_icon) * 0.5, play_icon, my3_text());
                ui.centered_fit(Face::SemiBold, (play_rect[3] * 0.35).clamp(12.5, 16.0),
                    [play_rect[0] + 28.0, play_rect[1], play_rect[2] - 36.0, play_rect[3]], my3_text(), label);
                if !is_launching { self.targets.push((play_rect, Action::Play)); }
                // The world the Play button will open, named under the row: the same choice
                // Worlds makes when it is not told otherwise.
                let recent_line = newest_world
                    .as_ref()
                    .map(|(name, _)| format!("Play opens {name}"));
                if let Some(line) = &recent_line {
                    let fitted = ui.fit_text(Face::Regular, 8.5, line, play_rect[2]);
                    ui.centered_fit(Face::Regular, 8.5,
                        [play_rect[0], play_rect[1] - 11.0, play_rect[2], 10.0], my3_muted(), &fitted);
                }
                // Right beside Play: the world written most recently, by name, so continuing is
                // one tap and never a guess about which one it will be.
                if let Some((name, _folder)) = &newest_world {
                    let cr = [play_rect[0] + play_rect[2] + gap, play_y, continue_w - gap, play_h];
                    ui.rounded(cr[0], cr[1], cr[2], cr[3], 20.0, my3_surface());
                    ui.border(cr[0], cr[1], cr[2], cr[3], 20.0, my3_border());
                    ui.centered_fit(Face::SemiBold, 11.0, cr, my3_text(), "Continue");
                    let sub = ui.fit_text(Face::Regular, 8.5, name, cr[2] - 8.0);
                    ui.centered_fit(Face::Regular, 8.5,
                        [cr[0] + 4.0, cr[1] + cr[3] - 12.0, cr[2] - 8.0, 10.0], my3_muted(), &sub);
                    if !is_launching {
                        self.targets.push((cr, Action::ContinueLastWorld));
                    }
                }
                // Everything under the character is one tidy band across the bottom of the
                // screen: a row of three small controls (Touch layout, Profile, gyroscope),
                // then the Play card right under it, then Renderer, Keep screen on and Discord
                // as the bottom line, divided into three equal columns.
                let percent = if self.catalog.config.scene_gyro_sensitivity == 0 {
                    "Gyro off".to_owned()
                } else {
                    format!("Gyro {}%", self.catalog.config.scene_gyro_sensitivity)
                };
                let col = |i: f32| band_x + i * (step_w + gap);
                button(&mut ui, &mut self.targets, [col(0.0), row1_y, step_w, btn_h],
                    "Touch layout", Action::OpenControlEditor, false);
                button(&mut ui, &mut self.targets, [col(1.0), row1_y, step_w, btn_h],
                    &format!("Profile {}", self.catalog.config.profile + 1), Action::Profile, false);
                ui.rounded(col(2.0), row1_y, step_w, btn_h, 10.0, my3_surface());
                ui.border(col(2.0), row1_y, step_w, btn_h, 10.0, my3_border());
                let gyro_x = col(2.0);
                let pad = 2.0;
                button(&mut ui, &mut self.targets, [gyro_x + 3.0, row1_y + pad, 28.0, btn_h - 4.0],
                    "−", Action::SceneGyro(-1), false);
                button(&mut ui, &mut self.targets, [gyro_x + step_w - 31.0, row1_y + pad, 28.0, btn_h - 4.0],
                    "+", Action::SceneGyro(1), false);
                ui.centered_fit(Face::Medium, 10.5,
                    [gyro_x + 32.0, row1_y, step_w - 64.0, btn_h], my3_text(), &percent);

                button(&mut ui, &mut self.targets, [col(1.0), row3_y, step_w, btn_h],
                    &format!("Renderer: {}", self.catalog.config.renderer.label()),
                    Action::Renderer, false);
                let keep_on = self.catalog.config.screen.keep_screen_on;
                let keep_label = if keep_on {
                    "Keep screen on: ON"
                } else {
                    "Keep screen on"
                };
                button(&mut ui, &mut self.targets, [col(0.0), row3_y, step_w, btn_h],
                    keep_label, Action::KeepScreenOn, keep_on);
                let dp_on = self.discord_presence_enabled;
                let dp_label = if dp_on {
                    "Discord Rich Presence: ON"
                } else {
                    "Enable Discord Rich Presence"
                };
                button(&mut ui, &mut self.targets, [col(2.0), row3_y, step_w, btn_h],
                    dp_label, Action::ToggleDiscordPresence, dp_on);
            }
        } else if page == Page::Skins {
            self.wardrobe.draw(
                &mut ui,
                &mut self.targets,
                self.catalog.scroll,
                content_x,
                content_w,
                62.0 + slide_y,
            );
            self.list_view = Some(self.wardrobe.view);
            self.catalog.scroll = self.catalog.scroll.min(self.wardrobe.view[2]);
        } else if page.is_catalog() {
            let header_y = 62.0 + slide_y;
            ui.text(
                Face::SemiBold,
                19.0,
                content_x,
                header_y,
                my3_text(),
                if page == Page::Mods {
                    "Mods"
                } else if page == Page::Shaders {
                    "Shader Packs"
                } else {
                    "Resource Packs"
                },
            );
            ui.accent_rule(content_x, header_y + 24.0, 30.0);
            if page == Page::Mods {
                let bx = content_x + 72.0;
                let bw = (content_w - 72.0).max(120.0);
                let by = header_y - 4.0;
                let shell = horizon_client::ui_theme::active_theme();
                ui.rounded(bx, by, bw, 32.0, 10.0, color::with_alpha(shell.danger, 0.14));
                ui.border(bx, by, bw, 32.0, 10.0, color::with_alpha(shell.danger, 0.42));
                ui.text_clipped(
                    Face::SemiBold,
                    10.2,
                    bx + 10.0,
                    by + 3.0,
                    bw - 20.0,
                    shell.text_primary,
                    "Not all mods are working and supported",
                );
                ui.text_clipped(
                    Face::Regular,
                    9.4,
                    bx + 10.0,
                    by + 16.5,
                    bw - 20.0,
                    shell.text_muted,
                    "Community mods may need extra work to load",
                );
            } else if page == Page::Shaders {
                use crate::shader_catalog::Origin;
                let seg_w = 104.0;
                let group = [content_x + content_w - seg_w * 2.0, header_y - 2.0, seg_w * 2.0, 30.0];
                for (i, origin) in [Origin::Horizon, Origin::Modrinth].into_iter().enumerate() {
                    let rect = group;
                    let active = self.catalog.config.shader_source == origin;
                    ui.m3_connected_segment(
                        rect,
                        i,
                        2,
                        origin.source().label(),
                        active,
                        Some(Icon::Shaders),
                    );
                    let seg_w = group[2] * 0.5;
                    let cell = [group[0] + i as f32 * seg_w, group[1], seg_w, group[3]];
                    self.targets.push((cell, Action::ShaderSource(origin)));
                }
            }

            // Search bar + Search button + Open folder / Import file pills
            let search_y = 98.0 + slide_y;
            let search_btn_w = 98.0;
            let field_w = (content_w - search_btn_w - 8.0).max(120.0);
            let search_hint = if page == Page::Mods {
                "Search mods or paste .hmod HTTPS link..."
            } else {
                "Search catalog..."
            };
            let search_rect = ui.text_field(
                content_x,
                search_y,
                field_w,
                36.0,
                "",
                &self.catalog.query,
                search_hint,
                self.catalog.editing == Some("search"),
            );
            self.targets.push((search_rect, Action::Field("search")));

            button(
                &mut ui,
                &mut self.targets,
                [content_x + field_w + 8.0, search_y, search_btn_w, 36.0],
                if page == Page::Mods && self.catalog.query.trim().starts_with("https://") {
                    "Import .hmod"
                } else {
                    "Search"
                },
                Action::Search,
                true,
            );

            let kind = match page {
                Page::Mods => horizon_client::content_files::Kind::Mods,
                Page::Shaders => horizon_client::content_files::Kind::Shaders,
                _ => horizon_client::content_files::Kind::Packs,
            };
            let sub_y = 140.0 + slide_y;
            button(
                &mut ui,
                &mut self.targets,
                [content_x, sub_y, 114.0, 29.0],
                "Open folder",
                Action::OpenFolder(kind),
                false,
            );
            button(
                &mut ui,
                &mut self.targets,
                [content_x + 122.0, sub_y, 114.0, 29.0],
                "Import file",
                Action::Import(kind),
                false,
            );
            if !compact {
                let status_line = self.error.as_deref().unwrap_or(&self.catalog.status);
                let fitted_status = ui.fit_text(
                    Face::Regular,
                    12.5,
                    status_line,
                    (content_w - 248.0).max(60.0),
                );
                ui.text(
                    Face::Regular,
                    12.5,
                    content_x + 246.0,
                    sub_y + 5.0,
                    my3_muted(),
                    &fitted_status,
                );
            }

            let bundled: Vec<_> = if page == Page::Mods {
                let query = self.catalog.query.trim().to_lowercase();
                horizon_client::mod_list::ANDROID_BUNDLED
                    .into_iter()
                    .filter(|(id, title, _)| {
                        query.is_empty()
                            || id.contains(&query)
                            || title.to_lowercase().contains(&query)
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let catalog_rows: Vec<_> = self
                .catalog
                .results
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    !(page == Page::Mods
                        && p.source == crate::browser::SourceId::Horizon
                        && horizon_client::mod_list::ANDROID_BUNDLED
                            .iter()
                            .any(|(id, _, _)| *id == p.id))
                })
                .collect();
            let is_horizon_paged = page == Page::Mods
                || (page == Page::Shaders
                    && self.catalog.config.shader_source == crate::shader_catalog::Origin::Horizon);
            let total_horizon_items = bundled.len() + catalog_rows.len();
            let total_pages = if is_horizon_paged {
                total_horizon_items
                    .div_ceil(crate::catalog::CATALOG_PAGE_SIZE)
                    .max(1)
            } else {
                1
            };
            if is_horizon_paged {
                let max_offset = (total_pages - 1) * crate::catalog::CATALOG_PAGE_SIZE;
                if self.catalog.offset > max_offset {
                    self.catalog.offset = max_offset;
                }
            }
            let page_start = if is_horizon_paged {
                self.catalog.offset.min(total_horizon_items)
            } else {
                0
            };
            let page_end = if is_horizon_paged {
                (page_start + crate::catalog::CATALOG_PAGE_SIZE).min(total_horizon_items)
            } else {
                catalog_rows.len().min(crate::catalog::CATALOG_PAGE_SIZE)
            };
            let bundled_start = page_start.min(bundled.len());
            let bundled_end = page_end.min(bundled.len());
            let page_bundled = &bundled[bundled_start..bundled_end];
            let cat_start = page_start.saturating_sub(bundled.len()).min(catalog_rows.len());
            let cat_end = page_end.saturating_sub(bundled.len()).min(catalog_rows.len());
            let page_catalog_rows = &catalog_rows[cat_start..cat_end];

            let row_h = 72.0;
            let row_count = page_bundled.len() + page_catalog_rows.len();
            let top = 176.0 + slide_y;
            let bottom = h - 46.0;
            self.catalog.scroll = self
                .catalog
                .scroll
                .clamp(0.0, (row_count as f32 * row_h - (bottom - top)).max(0.0));
            self.list_view = Some([
                top,
                bottom,
                (row_count as f32 * row_h - (bottom - top)).max(0.0),
            ]);

            let fallback_icon = page_icon(page);
            ui.set_clip(Some([
                content_x - 2.0,
                top,
                content_w + 4.0,
                (bottom - top).max(1.0),
            ]));

            for (row, (id, title, description)) in page_bundled.iter().enumerate() {
                let y = top + row as f32 * row_h - self.catalog.scroll;
                let enabled = self.catalog.bundled_enabled.contains(*id);
                let card_rect = [content_x, y, content_w - 118.0, 64.0];
                let btn_rect = [content_x + content_w - 112.0, y + 13.0, 100.0, 38.0];
                self.list_targets
                    .push((card_rect, Action::OpenBundledProject(id)));
                self.list_targets
                    .push((btn_rect, Action::ToggleBundled(id)));
                if y + 64.0 < top || y > bottom {
                    continue;
                }
                ui.rounded(content_x, y, content_w, 64.0, 16.0, color::with_alpha(my3_text(), 0.045));
                ui.border(content_x, y, content_w, 64.0, 16.0, my3_card_border());

                // Project icon: fetched Modrinth PFP if available, else MY3 vector icon badge.
                let drawn_icon = if let Some((iw, ih, rgba)) = self.catalog.icons.get(*id) {
                    ui.image(id, *iw, *ih, rgba, content_x + 10.0, y + 10.0, 44.0, 44.0)
                } else {
                    false
                };
                if !drawn_icon {
                    let (badge_icon, badge_bg, badge_fg) =
                        catalog_fallback_badge(id, fallback_icon);
                    ui.rounded(
                        content_x + 10.0,
                        y + 10.0,
                        44.0,
                        44.0,
                        12.0,
                        badge_bg,
                    );
                    ui.icon(
                        badge_icon,
                        content_x + 21.0,
                        y + 21.0,
                        22.0,
                        badge_fg,
                    );
                }

                // Badge chip ("Built-in • Tap for info")
                let text_max = (content_w - 190.0).max(80.0);
                let fitted_title = ui.fit_text(Face::SemiBold, 15.0, title, text_max);
                let rich_desc = self
                    .catalog
                    .enriched_summaries
                    .get(*id)
                    .map_or(*description, String::as_str);
                let summary = ui.fit_text(Face::Regular, 12.5, rich_desc, text_max);
                ui.text(
                    Face::SemiBold,
                    15.0,
                    content_x + 64.0,
                    y + 8.0,
                    my3_text(),
                    &fitted_title,
                );
                ui.text(
                    Face::Regular,
                    12.5,
                    content_x + 64.0,
                    y + 28.0,
                    my3_muted(),
                    &summary,
                );
                ui.text(
                    Face::Medium,
                    11.0,
                    content_x + 64.0,
                    y + 45.0,
                    my3_accent(),
                    "Horizon Built-in • Tap for versions, Modrinth info & screenshots",
                );
                if let Some(c) = ui.clip_rect(card_rect) {
                    self.targets.push((c, Action::OpenBundledProject(id)));
                }
                button(
                    &mut ui,
                    &mut self.targets,
                    btn_rect,
                    if enabled { "Installed" } else { "Install" },
                    Action::ToggleBundled(id),
                    !enabled,
                );
            }

            for (row, &(i, p)) in page_catalog_rows.iter().enumerate() {
                let y = top + (row + page_bundled.len()) as f32 * row_h - self.catalog.scroll;
                let download = self.catalog.download_label(p);
                let card_rect = [content_x, y, content_w - 118.0, 64.0];
                let btn_rect = [content_x + content_w - 112.0, y + 13.0, 100.0, 38.0];
                self.list_targets.push((card_rect, Action::OpenProject(i)));
                if download.is_none() {
                    self.list_targets.push((btn_rect, Action::Install(i)));
                }
                if y + 64.0 < top || y > bottom {
                    continue;
                }
                ui.rounded(content_x, y, content_w, 64.0, 16.0, color::with_alpha(my3_text(), 0.045));
                ui.border(content_x, y, content_w, 64.0, 16.0, my3_card_border());

                // Project icon: fetched RGBA icon if ready, else MY3 vector icon badge.
                let drawn_icon = if let Some((iw, ih, rgba)) = self.catalog.icons.get(&p.id) {
                    ui.image(
                        &p.id,
                        *iw,
                        *ih,
                        rgba,
                        content_x + 10.0,
                        y + 10.0,
                        44.0,
                        44.0,
                    )
                } else {
                    false
                };
                if !drawn_icon {
                    let (badge_icon, badge_bg, badge_fg) =
                        catalog_fallback_badge(&p.id, fallback_icon);
                    ui.rounded(
                        content_x + 10.0,
                        y + 10.0,
                        44.0,
                        44.0,
                        12.0,
                        badge_bg,
                    );
                    ui.icon(
                        badge_icon,
                        content_x + 21.0,
                        y + 21.0,
                        22.0,
                        badge_fg,
                    );
                }

                let text_max = (content_w - 190.0).max(80.0);
                let title = ui.fit_text(Face::SemiBold, 15.0, &p.title, text_max);
                let rich_summary = self
                    .catalog
                    .enriched_summaries
                    .get(&p.id)
                    .map_or(p.summary.as_str(), String::as_str);
                let summary = ui.fit_text(Face::Regular, 12.5, rich_summary, text_max);
                ui.text(
                    Face::SemiBold,
                    15.0,
                    content_x + 64.0,
                    y + 8.0,
                    my3_text(),
                    &title,
                );
                ui.text(
                    Face::Regular,
                    12.5,
                    content_x + 64.0,
                    y + 28.0,
                    my3_muted(),
                    &summary,
                );
                let meta_tag = if p.downloads > 0 {
                    format!(
                        "{} • {} downloads • Tap for versions & screenshots",
                        p.source.label(),
                        format_downloads(p.downloads)
                    )
                } else {
                    format!(
                        "{} • Tap for versions, description & screenshots",
                        p.source.label()
                    )
                };
                let fitted_meta = ui.fit_text(Face::Medium, 11.0, &meta_tag, text_max);
                ui.text(
                    Face::Medium,
                    11.0,
                    content_x + 64.0,
                    y + 45.0,
                    my3_accent(),
                    &fitted_meta,
                );
                if let Some(c) = ui.clip_rect(card_rect) {
                    self.targets.push((c, Action::OpenProject(i)));
                }

                if let Some(state) = download {
                    ui.rounded(
                        btn_rect[0],
                        btn_rect[1],
                        btn_rect[2],
                        btn_rect[3],
                        19.0,
                        my3_surface_high(),
                    );
                    ui.icon(
                        Icon::Check,
                        btn_rect[0] + 10.0,
                        btn_rect[1] + 11.0,
                        15.0,
                        my3_accent(),
                    );
                    ui.text(
                        Face::Medium,
                        13.0,
                        btn_rect[0] + 28.0,
                        btn_rect[1] + 9.0,
                        my3_text(),
                        &state,
                    );
                    if let Some(c) = ui.clip_rect(btn_rect) {
                        self.targets.push((c, Action::OpenProject(i)));
                    }
                } else {
                    button(
                        &mut ui,
                        &mut self.targets,
                        btn_rect,
                        self.catalog.install_button(p),
                        Action::Install(i),
                        true,
                    );
                }
            }

            ui.set_clip(None);
            let pager_y = h - 42.0;
            let has_prev = self.catalog.offset >= crate::catalog::CATALOG_PAGE_SIZE;
            let has_next = if is_horizon_paged {
                self.catalog.offset + crate::catalog::CATALOG_PAGE_SIZE < total_horizon_items
            } else {
                self.catalog.results.len() >= crate::catalog::CATALOG_PAGE_SIZE
            };
            button(
                &mut ui,
                &mut self.targets,
                [content_x, pager_y, 102.0, 32.0],
                "Previous",
                Action::Previous,
                has_prev,
            );
            button(
                &mut ui,
                &mut self.targets,
                [content_x + 110.0, pager_y, 102.0, 32.0],
                "Next",
                Action::Next,
                has_next,
            );
            let page_num = (self.catalog.offset / crate::catalog::CATALOG_PAGE_SIZE) + 1;
            let page_info = if is_horizon_paged {
                let shown_first = if total_horizon_items == 0 {
                    0
                } else {
                    page_start + 1
                };
                format!(
                    "Page {page_num} of {total_pages}  •  Showing {shown_first}–{page_end} of {total_horizon_items}"
                )
            } else {
                format!("Page {page_num}  •  {} per page", crate::catalog::CATALOG_PAGE_SIZE)
            };
            let fitted_page_info = ui.fit_text(
                Face::Medium,
                12.5,
                &page_info,
                (content_w - 226.0).max(60.0),
            );
            ui.text(
                Face::Medium,
                12.5,
                content_x + 222.0,
                pager_y + 7.0,
                my3_muted(),
                &fitted_page_info,
            );
        } else if page == Page::Worlds {
            self.draw_worlds_page(&mut ui, content_x, content_w, h, compact, slide_y);
        } else if page == Page::Inventory {
            self.draw_inventory_page(&mut ui, content_x, content_w, h, compact, slide_y);
        } else if page == Page::ControlsStudio {
            self.draw_controls_studio_page(&mut ui, content_x, content_w, h, compact, slide_y);
        } else if page == Page::Compiler {
            self.draw_compiler_page(&mut ui, content_x, content_w, h, compact, slide_y);
        } else if page == Page::Installed {
            self.draw_installed(&mut ui, content_x, content_w, h, compact, slide_y);
        } else if page == Page::Replays {
            self.draw_replays_page(&mut ui, content_x, content_w, h, compact, slide_y);
        } else {
            self.draw_settings_page(
                &mut ui, content_x, content_w, h, compact, slide_y, ime_top_dp,
            );
        }

        // Bottom status strip when not in a full-screen progress dialog.
        let in_progress_dialog = (page == Page::Play && self.worker.is_some())
            || (self.catalog.downloading.is_some() && self.catalog.busy());
        if !in_progress_dialog {
            let show_corner_links = page == Page::Settings
                && self.catalog.settings_category == SettingsCategory::Overview;
            if page.is_catalog() {
                self.anim.toast_hold = 0.0;
            } else {
                let status = self.error.as_deref().unwrap_or(&self.catalog.status);
                if self.anim.suppress_status_once {
                    // A page opens quiet: whatever note the last page left behind is acknowledged
                    // here and never raised.
                    self.anim.suppress_status_once = false;
                    self.anim.status_seen.clear();
                    self.anim.status_seen.push_str(status);
                } else if status != self.anim.status_seen {
                    self.anim.status_seen.clear();
                    self.anim.status_seen.push_str(status);
                    self.anim.toast(status);
                }
            }
            // The toast shows the last note, not whatever the current page happens to hold, so a
            // page that never raised one stays clean.
            if self.anim.toast_hold > 0.0 || self.anim.toast_anim > 0.02 {
                let max_snack_w = if show_corner_links {
                    (content_w - 224.0).max(120.0)
                } else {
                    content_w.max(160.0)
                };
                let text = self.anim.toast_text.clone();
                ui.m3_snackbar_toast(
                    content_x,
                    h - 38.0,
                    max_snack_w,
                    &text,
                    self.error.is_some(),
                    self.anim.toast_anim,
                );
            }
            if show_corner_links {
                button(
                    &mut ui,
                    &mut self.targets,
                    [w - 118.0, h - 38.0, 92.0, 28.0],
                    "GitHub",
                    Action::Repository,
                    false,
                );
                button(
                    &mut ui,
                    &mut self.targets,
                    [w - 222.0, h - 38.0, 96.0, 28.0],
                    "Discord",
                    Action::Discord,
                    false,
                );
            }
        }

        ui.set_stagger_transition(1.0, 0.0, 0.0);
        ui.h = full_h;
        // Material You 3 Project Detail Modal (Versions, Modrinth Description, Gallery Screenshots)
        if self.catalog.project_modal.is_some() {
            self.draw_project_modal(&mut ui, w, h);
        }

        if self.login.visible {
            self.list_targets.clear();
            self.list_view = None;
            self.login.draw(
                &mut ui,
                &mut self.targets,
                &self.catalog.config.name,
                self.catalog.editing,
                self.anim.modal_anim,
            );
        }
        if let Some(chooser) = &mut self.chooser {
            chooser.draw(&mut ui, &mut self.targets, self.anim.modal_anim);
            self.list_targets = chooser.navigation(ui.w);
            self.list_view = Some(chooser.viewport(ui.h));
        }
        } // end dashboard chrome (non-Music fullscreen)
        if !self.hide_ui
            && let Some([top, bottom, maximum]) = self.list_view
            && maximum > 0.0
            && bottom > top
            && self.catalog.project_modal.is_none()
        {
            let scroll = self
                .chooser
                .as_ref()
                .map_or(self.catalog.scroll, |c| c.scroll);
            let height = bottom - top;
            let thumb = (height * height / (height + maximum)).max(20.0).min(height);
            let y = top + (height - thumb) * (scroll / maximum).clamp(0.0, 1.0);
            ui.rounded(w - 10.0, top, 4.0, height, 2.0, my3_border());
            ui.rounded(w - 10.0, y, 4.0, thumb, 2.0, my3_muted());
        }
        if !self.hide_ui && self.catalog.fm_modal.is_some() {
            self.draw_fm_modal(&mut ui, w, h, ime_top_dp);
        }
        if !self.hide_ui
            && let Some((_, ref dup_name, _)) = self.catalog.duplicate_preset_confirm.clone()
        {
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            ui.rounded(
                0.0,
                0.0,
                w,
                h,
                0.0,
                horizon_client::hud::rgba(4, 5, 10, 210),
            );
            let mw = (w - 32.0).clamp(300.0, 440.0);
            let mh = 190.0;
            let mx = (w - mw) * 0.5;
            let my = (h - mh) * 0.5;
            ui.rounded(mx, my, mw, mh, 20.0, my3_surface());
            ui.border(mx, my, mw, mh, 20.0, my3_accent());
            ui.text(
                Face::SemiBold,
                16.5,
                mx + 20.0,
                my + 18.0,
                my3_text(),
                "Replace Existing Control Preset?",
            );
            let line1 = format!(
                "A control preset named '{}' already exists.",
                dup_name
            );
            let fitted1 = ui.fit_text(Face::Regular, 12.0, &line1, mw - 40.0);
            ui.text(
                Face::Regular,
                12.0,
                mx + 20.0,
                my + 52.0,
                my3_muted(),
                &fitted1,
            );
            let line2 = "Duplicate names are not allowed. Save to replace the current one?";
            let fitted2 = ui.fit_text(Face::Regular, 11.5, line2, mw - 40.0);
            ui.text(
                Face::Regular,
                11.5,
                mx + 20.0,
                my + 76.0,
                my3_muted(),
                &fitted2,
            );
            let bw = (mw - 52.0) * 0.5;
            button(
                &mut ui,
                &mut self.targets,
                [mx + 20.0, my + mh - 52.0, bw, 38.0],
                "Save",
                Action::ConfirmReplaceDuplicatePreset,
                true,
            );
            button(
                &mut ui,
                &mut self.targets,
                [mx + 32.0 + bw, my + mh - 52.0, bw, 38.0],
                "Cancel",
                Action::CancelReplaceDuplicatePreset,
                false,
            );
        }
        if let Some(result) = self
            .custom_photo_worker
            .as_ref()
            .and_then(|worker| worker.try_recv().ok())
        {
            self.custom_photo_worker = None;
            match result {
                Ok((rel, pw, ph, rgba, sample)) => {
                    if let Some((tw, th, thumb_rgba, _)) =
                        crate::wallpapers::load_custom_poster(&self.home, &rel)
                    {
                        self.custom_poster = Some((rel.clone(), tw, th, thumb_rgba));
                        self.custom_poster_dirty = true;
                    }
                    self.custom_photo_loaded_path = Some(rel);
                    self.custom_photo_rgba = Some((pw, ph, rgba));
                    self.custom_photo_dirty = true;
                    if let Some((base, accent)) = sample {
                        self.wallpaper_color = Some(base);
                        self.wallpaper_accent = Some(accent);
                    } else {
                        self.wallpaper_color = None;
                        self.wallpaper_accent = None;
                    }
                    self.wallpaper_status = "Custom photo equipped".into();
                }
                Err(e) => {
                    self.wallpaper_status = e;
                }
            }
        }
        if self.awaiting_custom_wallpaper && !crate::documents::busy() {
            self.awaiting_custom_wallpaper = false;
            let dir = self.home.join("custom-wallpapers");
            let mut newest: Option<(PathBuf, std::time::SystemTime)> = None;
            if let Ok(entries) = std::fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    let hidden_cache = p
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with(".custom_poster"));
                    if p.is_file() && !hidden_cache && !self.custom_wallpaper_known.contains(&p) {
                        let mtime = entry
                            .metadata()
                            .and_then(|m| m.modified())
                            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                        if newest.as_ref().is_none_or(|(_, t)| mtime > *t) {
                            newest = Some((p, mtime));
                        }
                    }
                }
            }
            if let Some((picked, _)) = newest {
                let ext = picked
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let is_video = matches!(
                    ext.as_str(),
                    "mp4" | "mkv" | "webm" | "mov" | "m4v" | "3gp" | "avi"
                );
                let is_photo = matches!(
                    ext.as_str(),
                    "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif"
                );
                if is_video || is_photo {
                    // Remove older custom wallpapers to keep storage tidy.
                    if let Ok(entries) = std::fs::read_dir(&dir) {
                        for entry in entries.flatten() {
                            let other = entry.path();
                            if other != picked && other.is_file() {
                                let _ = std::fs::remove_file(other);
                            }
                        }
                    }
                    let fname = picked
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let rel = format!("custom-wallpapers/{fname}");
                    crate::native_ime::wallpaper_stop();
                    self.catalog.config.custom_wallpaper_path = Some(rel);
                    self.catalog.config.custom_wallpaper_is_video = is_video;
                    self.catalog.config.use_wallpaper_background = true;
                    self.wallpaper_has_frame = false;
                    self.wallpaper_color = None;
                    self.wallpaper_accent = None;
                    self.custom_photo_rgba = None;
                    self.custom_photo_loaded_path = None;
                    self.custom_photo_dirty = false;
                    self.custom_poster = None;
                    self.custom_poster_dirty = true;
                    let _ = self.catalog.config.save(&self.home);
                    self.wallpaper_status = if is_video {
                        format!("Custom video equipped: {fname}")
                    } else {
                        format!("Loading photo: {fname}...")
                    };
                    self.start_wallpaper();
                } else {
                    let _ = std::fs::remove_file(&picked);
                    self.wallpaper_status =
                        "Unsupported file. Pick a photo (PNG/JPG/WEBP/GIF) or video (MP4/WEBM/MKV/MOV)."
                            .into();
                }
            }
        }
        if let Some(result) = self.wallpaper_worker.as_ref().and_then(|worker| worker.try_recv().ok()) {
            self.wallpaper_worker = None;
            self.wallpaper_downloading = None;
            match result {
                Ok((idx, msg)) => {
                    if idx < self.wallpaper_downloaded.len() {
                        self.wallpaper_downloaded[idx] = true;
                    }
                    let _ = self.equip_wallpaper(idx);
                    self.wallpaper_status = msg;
                    if idx < self.wallpaper_previews.len() && self.wallpaper_previews[idx].is_none() {
                        let home = self.home.clone();
                        let (tx, rx) = mpsc::channel();
                        if self.wallpaper_preview_worker.is_none() {
                            self.wallpaper_preview_worker = Some(rx);
                            std::thread::spawn(move || {
                                if let Some((w, h, rgba, palette)) =
                                    crate::wallpapers::load_or_fetch_preview(&home, idx)
                                {
                                    let _ = tx.send((idx, w, h, rgba, palette));
                                }
                            });
                        }
                    }
                    if let Some(next) = self.wallpaper_queued_download.take()
                        && next != idx
                    {
                        if self.wallpaper_downloaded.get(next).copied().unwrap_or(false) {
                            let _ = self.equip_wallpaper(next);
                        } else {
                            self.begin_wallpaper_download(next);
                        }
                    }
                }
                Err(e) => {
                    self.wallpaper_queued_download = None;
                    self.wallpaper_status = format!("Download failed: {e}");
                }
            }
        }
        if !self.hide_ui && self.wallpapers_open {
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            let modal_scrim_a = (220.0 * self.catalog.config.theme.ui_opacity.clamp(0.10, 1.0)).round() as u8;
            ui.fill(0.0, 0.0, w, full_h, horizon_client::hud::rgba(4, 5, 10, modal_scrim_a));
            let mx = 14.0;
            let mw = (w - 28.0).max(240.0);
            let my = 10.0;
            let mh = (full_h - 20.0).max(200.0);
            ui.rounded(mx, my, mw, mh, 18.0, my3_surface());
            ui.border(mx, my, mw, mh, 18.0, my3_border());
            ui.text(Face::SemiBold, 16.5, mx + 16.0, my + 10.0, my3_text(), "Background images");
            let sub_hdr = format!(
                "{} live wallpapers · 100% resolution · one ships in the app",
                crate::wallpapers::WALLPAPERS.len()
            );
            let upload_w = if mw >= 520.0 { 148.0 } else { 104.0 };
            let upload_lbl = if mw >= 520.0 { "Upload Photo/Video" } else { "Upload" };
            let hdr_btn_left = mx + mw - 160.0 - upload_w;
            let sub_max_w = (hdr_btn_left - (mx + 22.0)).max(80.0);
            let sub_fit = ui.fit_text(Face::Regular, 9.5, &sub_hdr, sub_max_w);
            ui.text(Face::Regular, 9.5, mx + 16.0, my + 30.0, my3_muted(), &sub_fit);
            button(
                &mut ui,
                &mut self.targets,
                [hdr_btn_left, my + 9.0, upload_w, 30.0],
                upload_lbl,
                Action::UploadCustomWallpaper,
                self.catalog.config.custom_wallpaper_path.is_some(),
            );
            button(&mut ui, &mut self.targets, [mx + mw - 154.0, my + 9.0, 74.0, 30.0], "Default", Action::ClearWallpaper, false);
            button(&mut ui, &mut self.targets, [mx + mw - 74.0, my + 9.0, 62.0, 30.0], "Close", Action::CloseWallpapers, false);
            let custom_banner_h = if self.catalog.config.custom_wallpaper_path.is_some() { 24.0 } else { 0.0 };
            if let Some(custom_rel) = &self.catalog.config.custom_wallpaper_path {
                let kind_lbl = if self.catalog.config.custom_wallpaper_is_video { "Video" } else { "Photo" };
                let fname = custom_rel.rsplit('/').next().unwrap_or(custom_rel);
                let banner = ui.fit_text(
                    Face::Medium,
                    10.5,
                    &format!("Custom {kind_lbl} active: {fname}"),
                    mw - 36.0,
                );
                ui.text(Face::Medium, 10.5, mx + 16.0, my + 48.0, my3_accent(), &banner);
            }
            let grid_y = my + 50.0 + custom_banner_h;
            let footer_h = 80.0;
            let grid_h = (mh - 50.0 - custom_banner_h - footer_h).max(72.0);
            let grid_bottom = grid_y + grid_h;
            let grid_x = mx + 12.0;
            let grid_w = (mw - 28.0).max(160.0);
            let cols = if grid_w >= 560.0 { 3usize } else { 2usize };
            let gap = 10.0;
            let card_w = ((grid_w - gap * (cols as f32 - 1.0)) / cols as f32).max(96.0);
            let img_pad = 6.0;
            let img_w = (card_w - img_pad * 2.0).max(64.0);
            let img_h = (img_w * 9.0 / 16.0).round();
            let card_h = img_h + 44.0;
            let total_rows = crate::wallpapers::WALLPAPERS.len().div_ceil(cols);
            let total_h = if total_rows == 0 {
                0.0
            } else {
                total_rows as f32 * card_h + (total_rows.saturating_sub(1)) as f32 * gap
            };
            let max_scroll = (total_h - grid_h).max(0.0);
            self.wallpaper_scroll = self.wallpaper_scroll.clamp(0.0, max_scroll);
            self.list_view = Some([grid_y, grid_bottom, max_scroll]);

            let (dl_done, dl_total) = if self.wallpaper_worker.is_some() {
                crate::wallpapers::download_progress()
            } else {
                (0, 0)
            };
            let dl_frac = if dl_total > 0 {
                (dl_done as f32 / dl_total as f32).clamp(0.0, 0.99)
            } else {
                0.0
            };
            let dl_pct_str = if dl_total > 0 {
                format!("{:.0}%", dl_frac * 100.0)
            } else {
                "...".to_owned()
            };
            let active_idx = crate::wallpapers::effective_index(self.catalog.config.wallpaper_index);
            let custom_active = self.catalog.config.custom_wallpaper_path.is_some();

            ui.clipped([mx + 8.0, grid_y, mw - 18.0, grid_h], |ui| {
                for (i, item) in crate::wallpapers::WALLPAPERS.iter().enumerate() {
                    let row = i / cols;
                    let col = i % cols;
                    let card_x = grid_x + col as f32 * (card_w + gap);
                    let card_y = grid_y + row as f32 * (card_h + gap) - self.wallpaper_scroll;
                    if card_y + card_h < grid_y || card_y > grid_bottom {
                        continue;
                    }
                    let downloaded = self.wallpaper_downloaded.get(i).copied().unwrap_or(false);
                    let selected = !custom_active && active_idx == i;
                    let is_downloading = self.wallpaper_downloading == Some(i);
                    let is_queued = self.wallpaper_queued_download == Some(i);

                    let card_bg = if selected {
                        my3_accent_soft()
                    } else {
                        my3_card_bg()
                    };
                    let card_border = if selected || is_downloading {
                        my3_accent()
                    } else {
                        my3_card_border()
                    };
                    ui.rounded(card_x, card_y, card_w, card_h, 13.0, card_bg);
                    ui.border(card_x, card_y, card_w, card_h, 13.0, card_border);

                    let img_x = card_x + img_pad;
                    let img_y = card_y + img_pad;
                    ui.rounded(img_x, img_y, img_w, img_h, 9.0, my3_surface_high());
                    if let Some((pw, ph, rgba)) = self.wallpaper_previews.get(i).and_then(|p| p.as_ref()) {
                        let thumb_key = format!("wp-thumb-{i}");
                        let _ = ui.image_smooth(&thumb_key, *pw, *ph, rgba, img_x, img_y, img_w, img_h);
                    } else {
                        let ph_lbl = ui.fit_text(Face::Medium, 9.5, item.name, img_w - 16.0);
                        ui.centered_fit(
                            Face::Medium,
                            9.5,
                            [img_x + 8.0, img_y, img_w - 16.0, img_h],
                            my3_muted(),
                            &ph_lbl,
                        );
                    }

                    // Bottom gradient scrim on thumbnail for crisp badge legibility
                    ui.rounded(
                        img_x,
                        img_y + img_h - 20.0,
                        img_w,
                        20.0,
                        0.0,
                        horizon_client::hud::rgba(6, 8, 14, 135),
                    );

                    // Top-left resolution pill
                    let res_w = (item.resolution.len() as f32 * 6.5 + 12.0).max(32.0);
                    ui.rounded(
                        img_x + 5.0,
                        img_y + 5.0,
                        res_w,
                        16.0,
                        8.0,
                        horizon_client::hud::rgba(8, 10, 18, 195),
                    );
                    ui.centered_fit(
                        Face::SemiBold,
                        8.5,
                        [img_x + 5.0, img_y + 5.0, res_w, 16.0],
                        horizon_client::hud::rgba(245, 245, 252, 245),
                        item.resolution,
                    );

                    // Top-right status pill
                    let (badge_txt, badge_bg, badge_fg) = if selected {
                        ("Equipped".to_owned(), my3_accent(), my3_on_accent())
                    } else if is_downloading {
                        (dl_pct_str.clone(), my3_accent(), my3_on_accent())
                    } else if is_queued {
                        ("Queued".to_owned(), my3_surface_high(), my3_text())
                    } else if downloaded {
                        ("Saved".to_owned(), horizon_client::hud::rgba(14, 18, 28, 210), horizon_client::hud::rgba(235, 245, 255, 245))
                    } else {
                        (
                            format!("{:.1} MB", item.size as f64 / 1_000_000.0),
                            horizon_client::hud::rgba(10, 12, 20, 205),
                            horizon_client::hud::rgba(240, 242, 255, 240),
                        )
                    };
                    let badge_w = (badge_txt.len() as f32 * 5.8 + if !downloaded && !is_downloading && !is_queued && !selected { 22.0 } else { 14.0 }).clamp(42.0, img_w * 0.58);
                    let badge_x = img_x + img_w - badge_w - 5.0;
                    ui.rounded(badge_x, img_y + 5.0, badge_w, 16.0, 8.0, badge_bg);
                    if !downloaded && !is_downloading && !is_queued && !selected {
                        ui.icon(Icon::Download, badge_x + 5.0, img_y + 8.0, 10.0, badge_fg);
                        ui.centered_fit(
                            Face::SemiBold,
                            8.2,
                            [badge_x + 15.0, img_y + 5.0, badge_w - 18.0, 16.0],
                            badge_fg,
                            &badge_txt,
                        );
                    } else {
                        ui.centered_fit(
                            Face::SemiBold,
                            8.2,
                            [badge_x + 3.0, img_y + 5.0, badge_w - 6.0, 16.0],
                            badge_fg,
                            &badge_txt,
                        );
                    }

                    // Active download bar along bottom edge of thumbnail
                    if is_downloading {
                        ui.rounded(
                            img_x + 4.0,
                            img_y + img_h - 6.0,
                            img_w - 8.0,
                            4.0,
                            2.0,
                            horizon_client::hud::rgba(0, 0, 0, 160),
                        );
                        ui.rounded(
                            img_x + 4.0,
                            img_y + img_h - 6.0,
                            ((img_w - 8.0) * dl_frac).max(6.0),
                            4.0,
                            2.0,
                            my3_accent(),
                        );
                    }

                    // Title + subtle status line. The scene the app ships with says so; it sits at
                    // the end of the catalog, so the label is how a player finds it again.
                    let title_y = img_y + img_h + 5.0;
                    let title = if i == crate::wallpapers::DEFAULT_INDEX {
                        ui.fit_text(Face::SemiBold, 11.0, &format!("{}  ·  Default", item.name), card_w - 14.0)
                    } else {
                        ui.fit_text(Face::SemiBold, 11.0, item.name, card_w - 14.0)
                    };
                    ui.text(Face::SemiBold, 11.0, card_x + 7.0, title_y, my3_text(), &title);
                    let sub_str = if selected {
                        "Active theme & wallpaper".to_owned()
                    } else if is_downloading {
                        format!("Downloading {}...", dl_pct_str)
                    } else if is_queued {
                        "Queued to download...".to_owned()
                    } else if downloaded {
                        "Tap to use".to_owned()
                    } else {
                        format!("Tap to download · {:.1} MB", item.size as f64 / 1_000_000.0)
                    };
                    let sub_col = if selected || is_downloading { my3_accent() } else { my3_muted() };
                    let sub_fit = ui.fit_text(Face::Regular, 9.0, &sub_str, card_w - 14.0);
                    ui.text(Face::Regular, 9.0, card_x + 7.0, title_y + 16.0, sub_col, &sub_fit);

                    let hit_y0 = card_y.max(grid_y);
                    let hit_y1 = (card_y + card_h).min(grid_bottom);
                    if hit_y1 > hit_y0 {
                        let action = if downloaded {
                            Action::EquipWallpaper(i)
                        } else {
                            Action::DownloadWallpaper(i)
                        };
                        self.targets.push(([card_x, hit_y0, card_w, hit_y1 - hit_y0], action));
                    }
                }
            });

            if max_scroll > 0.0 {
                let thumb = (grid_h * grid_h / (grid_h + max_scroll)).max(24.0).min(grid_h);
                let sb_y = grid_y + (grid_h - thumb) * (self.wallpaper_scroll / max_scroll).clamp(0.0, 1.0);
                ui.rounded(mx + mw - 10.0, grid_y, 4.0, grid_h, 2.0, my3_border());
                ui.rounded(mx + mw - 10.0, sb_y, 4.0, thumb, 2.0, my3_accent());
            }

            // Live UI Opacity slider right inside Background images modal
            let op_y = my + mh - 74.0;
            ui.fill(mx + 14.0, op_y - 4.0, mw - 28.0, 1.0, my3_border());
            let op_val = self.catalog.config.theme.ui_opacity.clamp(0.10, 1.0);
            let op_frac = ((op_val - 0.10) / 0.90).clamp(0.0, 1.0);
            let op_pct = format!("UI Opacity: {:.0}%", op_val * 100.0);
            ui.text(Face::SemiBold, 11.0, mx + 16.0, op_y + 9.0, my3_text(), &op_pct);
            let minus_r = [mx + 148.0, op_y + 2.0, 30.0, 30.0];
            let plus_r = [mx + mw - 46.0, op_y + 2.0, 30.0, 30.0];
            let track_x = minus_r[0] + minus_r[2] + 8.0;
            let track_w = (plus_r[0] - track_x - 8.0).max(40.0);
            let bar_x = track_x + 6.0;
            let bar_w = (track_w - 12.0).max(24.0);
            let bar_y = op_y + 14.0;
            let is_dragging = ACTIVE_SLIDER_DRAG.with(|c| {
                c.get().is_some_and(|(act, _, _)| matches!(act, Action::UiOpacityDelta(_)))
            });
            ui.m3_expressive_slider(bar_x, bar_y, bar_w, 6.0, op_frac, is_dragging);
            SLIDER_TRACK_TARGETS.with(|t| {
                t.borrow_mut().push(([track_x, op_y, track_w, 34.0], Action::UiOpacityDelta(-1), bar_x, bar_w));
            });
            button(&mut ui, &mut self.targets, minus_r, "-", Action::UiOpacityDelta(-1), false);
            button(&mut ui, &mut self.targets, plus_r, "+", Action::UiOpacityDelta(1), true);

            let playback = crate::native_ime::wallpaper_status().unwrap_or_default();
            let live_dl_msg = if self.wallpaper_worker.is_some() {
                if dl_total > 0 {
                    let pct = (dl_done as f64 / dl_total as f64 * 100.0).clamp(0.0, 99.0);
                    Some(format!(
                        "{}  ({:.0}%  ·  {:.1} / {:.1} MB)",
                        self.wallpaper_status,
                        pct,
                        dl_done as f64 / 1_000_000.0,
                        dl_total as f64 / 1_000_000.0
                    ))
                } else {
                    Some(self.wallpaper_status.clone())
                }
            } else {
                None
            };
            let message = if let Some(ref dl_msg) = live_dl_msg {
                dl_msg.as_str()
            } else if self.catalog.config.custom_wallpaper_path.is_some()
                && !self.catalog.config.custom_wallpaper_is_video
            {
                &self.wallpaper_status
            } else if !playback.is_empty() && self.wallpaper_worker.is_none() {
                &playback
            } else {
                &self.wallpaper_status
            };
            let line = ui.fit_text(Face::Regular, 10.0, message, mw - 32.0);
            ui.text(Face::Regular, 10.0, mx + 16.0, my + mh - 36.0, my3_muted(), &line);
            ui.text(Face::Regular, 9.0, mx + 16.0, my + mh - 20.0, my3_muted(), "Launcher colors adapt to your active wallpaper. Tap any tile to download & use.");
        }
        if !self.hide_ui && self.diagnostics_modal_open {
            self.draw_diagnostics_summary_modal(&mut ui, w, h);
        }
        if !self.hide_ui {
            self.draw_update_fullscreen_ui(&mut ui, w, h);
        }
        if !self.hide_ui && self.exit_confirmation {
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            let modal_t = self.anim.modal_anim.clamp(0.2, 1.0);
            ui.rounded(
                0.0,
                0.0,
                w,
                h,
                0.0,
                horizon_client::hud::rgba(0, 0, 0, (180.0 * modal_t) as u8),
            );
            let scale_in = 0.94 + 0.06 * modal_t;
            let width = (w - 32.0).min(360.0) * scale_in;
            let x = (w - width) * 0.5;
            let y = (h - 160.0) * 0.5 + (1.0 - modal_t) * 8.0;
            ui.rounded(x, y, width, 160.0, 20.0, my3_surface());
            ui.border(x, y, width, 160.0, 20.0, my3_border());
            ui.text(
                Face::SemiBold,
                20.0,
                x + 22.0,
                y + 24.0,
                my3_text(),
                "Exit Vortex+?",
            );
            let bw = (width - 52.0) * 0.5;
            button(
                &mut ui,
                &mut self.targets,
                [x + 20.0, y + 94.0, bw, 42.0],
                "Cancel",
                Action::Dismiss,
                false,
            );
            button(
                &mut ui,
                &mut self.targets,
                [x + 32.0 + bw, y + 94.0, bw, 42.0],
                "Exit",
                Action::ConfirmExit,
                true,
            );
        }
        if let Some(action) = self.pending_focus.take() {
            self.focus = self.targets.iter().position(|(_, a)| *a == action);
        }
        if let Some(index) = self.focus
            && let Some(([x, y, w, h], _)) = self.targets.get(index)
        {
            ui.border(*x - 2.0, *y - 2.0, *w + 4.0, *h + 4.0, 12.0, my3_accent());
            self.cursor = (
                f64::from((x + w / 2.0) * ui.density),
                f64::from((y + h / 2.0) * ui.density),
            );
        }
        if self.mouse_down || self.drag.as_ref().is_some_and(|drag| !drag.moved) {
            let point = [
                self.cursor.0 as f32 / ui.density,
                self.cursor.1 as f32 / ui.density,
            ];
            if let Some(([x, y, w, h], _)) = self.targets.iter().rev().find(|(rect, _)| {
                point[0] >= rect[0]
                    && point[0] <= rect[0] + rect[2]
                    && point[1] >= rect[1]
                    && point[1] <= rect[1] + rect[3]
            }) {
                let sc = horizon_client::ui_theme::motion::press_scale(true, 0.0);
                let sw = *w * sc;
                let sh = *h * sc;
                let sx = *x + (*w - sw) * 0.5;
                let sy = *y + (*h - sh) * 0.5;
                let rad = horizon_client::ui_theme::motion::morph_radius(
                    (*h * 0.22).clamp(6.0, 10.0),
                    6.0,
                    4.5,
                    0.0,
                    1.0,
                );
                ui.rounded(
                    sx,
                    sy,
                    sw,
                    sh,
                    rad,
                    horizon_client::hud::rgba(255, 255, 255, 38),
                );
                ui.border(sx, sy, sw, sh, rad, my3_accent());
            }
        }
        if !self.mouse_down
            && self.drag.is_none()
            && let Some((action, time)) = self.feedback
            && time.elapsed() < std::time::Duration::from_millis(260)
            && let Some(([x, y, w, h], _)) = self.targets.iter().find(|(_, a)| *a == action)
        {
            let p = (time.elapsed().as_secs_f32() / 0.26).clamp(0.0, 1.0);
            let spring = horizon_client::ui_theme::motion::spring_expressive_spatial(p);
            let fade = (1.0 - horizon_client::ui_theme::motion::spring_expressive_effects(p)).clamp(0.0, 1.0);
            let rad = horizon_client::ui_theme::motion::morph_radius(
                (*h * 0.22).clamp(6.0, 10.0),
                7.0,
                5.0,
                spring,
                1.0 - p,
            );
            let expand = spring * 3.2;
            ui.rounded(
                *x,
                *y,
                *w,
                *h,
                rad,
                horizon_client::hud::rgba(255, 255, 255, (42.0 * fade) as u8),
            );
            ui.border(
                *x - expand,
                *y - expand,
                *w + expand * 2.0,
                *h + expand * 2.0,
                rad + expand * 0.6,
                color::with_alpha(my3_accent(), 0.78 * fade),
            );
        }
        if !self.hide_ui {
            crate::documents::draw_ui(&mut ui);
        }
        // Do not activate controls before they have entered.
        if reveal < 0.65 {
            self.targets.clear();
            self.list_targets.clear();
        }
        if !self.hide_ui {
            self.draw_dashboard_tutorial(&mut ui, w, full_h, h, reveal);
        }
        let pointer_density = ui.density;
        ui.finish();
        if crate::keyboard_mouse_input() {
            horizon_client::touch_ui::draw_pointer_styled(
                &mut b,
                &gui.atlas,
                (
                    self.cursor.0 as f32 / pointer_density,
                    self.cursor.1 as f32 / pointer_density,
                ),
                self.mouse_touch.virtual_mouse_pointer_scale,
                self.mouse_touch.virtual_mouse_opacity,
                self.mouse_touch.virtual_mouse_cursor,
            );
        }

        let rendered = r.render(&game::loading_frame(&b));
        self.recycle_wallpaper_buffer(&mut b);
        let rendered = rendered?;
        if !rendered && !b.patches.is_empty() {
            // A suspended/lost surface skips the frame, including its glyph
            // uploads. Rebuild them next time instead of caching invisible text.
            horizon_client::ui_theme::reset_atlas();
        }
        if rendered && !self.anim.intro_done {
            self.anim.intro_done = true;
            self.anim.reveal_start = None;
        }
        Ok(())
    }

    /// Material Design 3 Library & Content Manager with two top sub-views:
    /// View 1: `InstalledSubTab::Library` (Search, Category Filter Pills, Sort, Rich M3 Cards)
    /// View 2: `InstalledSubTab::FileManager` (Real filesystem manager with Back/Forward history,
    /// Breadcrumbs, Multi-select, Copy/Cut/Paste, Import, Export, Rename, New Folder, Delete, Details)
    /// Material 3 Expressive `horizon-port-pack` Native Porting & Compiler Workbench (`Page::Compiler`).
    fn draw_compiler_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        use crate::catalog::CompilerMode;
        use horizon_client::content_files::Kind;

        let header_y = 60.0 + slide_y;
        ui.text(
            Face::SemiBold,
            18.5,
            content_x,
            header_y + 2.0,
            my3_text(),
            if compact {
                "Port Pack Compiler"
            } else {
                "horizon-port-pack & Native Compiler"
            },
        );

        // Top-right 4-segment Material 2026 Connected Button Group for CompilerMode
        let mode_count = CompilerMode::ALL.len();
        let seg_w = if compact { 76.0 } else { 98.0 };
        let group = [content_x + content_w - seg_w * (mode_count as f32), header_y - 1.0,
            seg_w * (mode_count as f32), 30.0];
        for (i, mode) in CompilerMode::ALL.into_iter().enumerate() {
            let rect = group;
            let active = self.catalog.compiler_mode == mode;
            ui.m3_connected_segment(
                rect,
                i,
                mode_count,
                mode.label(),
                active,
                Some(Icon::Terminal),
            );
            let cell_w = group[2] / mode_count as f32;
            let cell = [group[0] + i as f32 * cell_w, group[1], cell_w, group[3]];
            self.targets.push((cell, Action::SetCompilerMode(mode)));
        }

        // Row 1: Modrinth Slug / URL / File Path Input + "Port & Compile" / "Build Native .so" CTA + "+ Pick .jar"
        let row1_y = 96.0 + slide_y;
        let pick_w = if compact { 88.0 } else { 108.0 };
        let run_w = if compact { 98.0 } else { 122.0 };
        let field_w = (content_w - pick_w - run_w - 14.0).max(100.0);
        let hint = match self.catalog.compiler_mode {
            CompilerMode::JarMod => "Modrinth mod slug/URL (e.g. appleskin) or .jar path...",
            CompilerMode::Modpack => "Modrinth modpack slug/URL or local .mrpack path...",
            CompilerMode::DataPackUpgrade => "Enter 1.21 / 26.2 data pack path to upgrade to 26.3...",
            CompilerMode::NativeSoBuild => "Tap 'Build Native .so' to bundle all active .hnmod/.hmod mods...",
        };
        let query_r = ui.text_field(
            content_x,
            row1_y,
            field_w,
            34.0,
            "",
            &self.catalog.compiler_query,
            hint,
            self.catalog.editing == Some("compiler_query"),
        );
        self.targets.push((query_r, Action::Field("compiler_query")));

        button(
            ui,
            &mut self.targets,
            [content_x + field_w + 7.0, row1_y, run_w, 34.0],
            if self.catalog.compiler_mode == CompilerMode::NativeSoBuild {
                "Build Native .so"
            } else {
                "Port & Compile"
            },
            Action::CompilerRunQuery,
            true,
        );
        button(
            ui,
            &mut self.targets,
            [content_x + field_w + run_w + 14.0, row1_y, pick_w, 34.0],
            "+ Pick .jar",
            Action::Import(Kind::Mods),
            false,
        );

        // Row 2: Live `horizon-port-pack` Diagnostic & Coverage Card
        let diag_y = 136.0 + slide_y;
        let diag_h = 96.0;
        ui.rounded(content_x, diag_y, content_w, diag_h, 12.0, my3_surface());
        ui.border(content_x, diag_y, content_w, diag_h, 12.0, my3_accent());

        if let Some(ref res) = self.catalog.last_port_result {
            let verdict_str = format!("{} • {}", res.loader.to_uppercase(), res.verdict.label());
            let vw = (ui.measure(Face::SemiBold, 10.5, &verdict_str) + 18.0).clamp(72.0, 168.0);
            let vx = content_x + content_w - vw - 12.0;
            ui.rounded(vx, diag_y + 10.0, vw, 22.0, 6.0, my3_accent_soft());
            ui.border(vx, diag_y + 10.0, vw, 22.0, 6.0, my3_accent());
            ui.centered_fit(
                Face::SemiBold,
                10.0,
                [vx + 4.0, diag_y + 10.0, vw - 8.0, 22.0],
                my3_accent(),
                &verdict_str,
            );

            let hdr = format!("{} ({} v{})", res.name, res.mod_id, res.version);
            let fit_hdr = ui.fit_text(Face::SemiBold, 14.5, &hdr, (content_w - vw - 36.0).max(80.0));
            ui.text(Face::SemiBold, 14.5, content_x + 14.0, diag_y + 8.0, my3_text(), &fit_hdr);

            let fit_sum = ui.fit_text(Face::Regular, 11.5, &res.summary, content_w - 28.0);
            ui.text(Face::Regular, 11.5, content_x + 14.0, diag_y + 30.0, my3_muted(), &fit_sum);

            // 4 Metric Chips (Blocks, Items, 26.3 Recipes, Hooks/Classes)
            let metrics = [
                format!("Blocks: {}", res.blocks_ported),
                format!("Items: {}", res.items_ported),
                format!("26.3 Recipes: {}", res.recipes_upgraded),
                format!(
                    "Hooks: {} • Classes: {}",
                    res.mapped_hooks.len(),
                    res.classes_scanned
                ),
            ];
            let chip_gap = 6.0;
            let chip_w = ((content_w - 28.0 - chip_gap * 3.0) / 4.0).max(54.0);
            let chip_y = diag_y + 52.0;
            for (idx, m_lbl) in metrics.iter().enumerate() {
                let cx = content_x + 14.0 + idx as f32 * (chip_w + chip_gap);
                ui.rounded(cx, chip_y, chip_w, 20.0, 6.0, my3_card_bg());
                ui.border(cx, chip_y, chip_w, 20.0, 6.0, my3_card_border());
                ui.centered_fit(
                    Face::Medium,
                    10.0,
                    [cx + 3.0, chip_y, chip_w - 6.0, 20.0],
                    my3_accent(),
                    m_lbl,
                );
            }

            let log_line = self
                .catalog
                .compiler_logs
                .last()
                .map(String::as_str)
                .unwrap_or("Carried over into horizon-mods/ & horizon-native-mods/");
            let fit_log = ui.fit_text(Face::Mono, 10.2, log_line, content_w - 28.0);
            ui.text(Face::Mono, 10.2, content_x + 14.0, diag_y + 76.0, my3_text(), &fit_log);
        } else {
            ui.rounded(content_x + 14.0, diag_y + 12.0, 38.0, 38.0, 10.0, my3_accent_soft());
            ui.icon(Icon::Terminal, content_x + 23.0, diag_y + 21.0, 20.0, my3_accent());
            ui.text(
                Face::SemiBold,
                14.5,
                content_x + 62.0,
                diag_y + 10.0,
                my3_text(),
                "Native horizon-port-pack Pipeline (In-Process Android)",
            );
            let sub = "Carries over 1.21+ blocks, items, fluids, 26.3 recipes, loot tables & worldgen + synthesizes Hook API 415.";
            let fit_sub = ui.fit_text(Face::Regular, 11.5, sub, content_w - 76.0);
            ui.text(Face::Regular, 11.5, content_x + 62.0, diag_y + 31.0, my3_muted(), &fit_sub);

            for (i, line) in self.catalog.compiler_logs.iter().take(2).enumerate() {
                let fit_l = ui.fit_text(Face::Mono, 10.5, line, content_w - 28.0);
                ui.text(
                    Face::Mono,
                    10.5,
                    content_x + 14.0,
                    diag_y + 54.0 + i as f32 * 18.0,
                    my3_accent(),
                    &fit_l,
                );
            }
        }

        // Row 3: Scrollable Local Profile Mods & Port Queue
        let list_top = diag_y + diag_h + 8.0;
        let list_bottom = h - 42.0;
        let mod_items: Vec<(usize, crate::catalog::LocalItem)> = self
            .catalog
            .local
            .iter()
            .cloned()
            .enumerate()
            .filter(|(_, item)| item.kind == Kind::Mods)
            .collect();

        let row_h = 58.0;
        let total_h = mod_items.len() as f32 * row_h;
        let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
        self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
        self.list_view = Some([list_top, list_bottom, max_scroll]);

        ui.set_clip(Some([
            content_x - 2.0,
            list_top,
            content_w + 4.0,
            (list_bottom - list_top).max(1.0),
        ]));
        for (row_idx, (orig_idx, item)) in mod_items.into_iter().enumerate() {
            let y = list_top + row_idx as f32 * row_h - self.catalog.scroll;
            let card_h = 52.0;
            let port_btn_r = [content_x + content_w - 118.0, y + 9.0, 106.0, 34.0];
            self.list_targets
                .push((port_btn_r, Action::CompilerPortLocal(orig_idx)));
            if y + card_h < list_top || y > list_bottom {
                continue;
            }
            ui.rounded(content_x, y, content_w, card_h, 12.0, my3_card_bg());
            ui.border(content_x, y, content_w, card_h, 12.0, my3_card_border());
            ui.rounded(content_x + 10.0, y + 8.0, 36.0, 36.0, 9.0, my3_accent_soft());
            ui.icon(Icon::Mods, content_x + 19.0, y + 17.0, 18.0, my3_accent());

            let max_tw = (content_w - 190.0).max(70.0);
            let fit_t = ui.fit_text(Face::SemiBold, 13.8, &item.title, max_tw);
            ui.text(Face::SemiBold, 13.8, content_x + 56.0, y + 7.0, my3_text(), &fit_t);
            let fit_s = ui.fit_text(Face::Regular, 11.0, &item.subtitle, max_tw);
            ui.text(Face::Regular, 11.0, content_x + 56.0, y + 27.0, my3_muted(), &fit_s);

            button(
                ui,
                &mut self.targets,
                port_btn_r,
                "Port / Inspect",
                Action::CompilerPortLocal(orig_idx),
                true,
            );
        }
        ui.set_clip(None);
    }

    fn draw_replays_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        use crate::catalog::ReplaysSubTab;

        let header_y = 60.0 + slide_y;
        ui.text(
            Face::SemiBold,
            19.0,
            content_x,
            header_y + 2.0,
            my3_text(),
            "Replays",
        );

        let seg_w = if compact { 92.0 } else { 112.0 };
        let tabs = [
            (ReplaysSubTab::Raw, "Raw Replay"),
            (ReplaysSubTab::Rendered, "Rendered Replay"),
        ];
        let refresh_w = 82.0;
        let refresh_r = [
            content_x + content_w - refresh_w,
            header_y,
            refresh_w,
            30.0,
        ];
        button(
            ui,
            &mut self.targets,
            refresh_r,
            "Refresh",
            Action::RefreshReplays,
            false,
        );
        let group = [refresh_r[0] - seg_w * 2.0 - 10.0, header_y, seg_w * 2.0, 30.0];
        for (i, (tab, lbl)) in tabs.into_iter().enumerate() {
            let r = group;
            ui.m3_connected_segment(
                r,
                i,
                2,
                lbl,
                self.catalog.replays_sub_tab == tab,
                None,
            );
            let cell_w = group[2] * 0.5;
            let cell = [group[0] + i as f32 * cell_w, group[1], cell_w, group[3]];
            self.targets.push((cell, Action::SetReplaysSubTab(tab)));
        }

        match self.catalog.replays_sub_tab {
            ReplaysSubTab::Raw => {
                let rs = horizon_client::replay::settings();
                let chip_y = 98.0 + slide_y;
                let chip_gap = 6.0;
                let open_dir_w = 96.0;
                let cw = ((content_w - open_dir_w - chip_gap * 3.0) / 3.0).min(148.0);
                let chips = [
                    (
                        if rs.auto_record_sp {
                            "Auto SP: ON"
                        } else {
                            "Auto SP: OFF"
                        },
                        rs.auto_record_sp,
                        Action::ReplayToggleAutoSp,
                    ),
                    (
                        if rs.auto_record_mp {
                            "Auto MP: ON"
                        } else {
                            "Auto MP: OFF"
                        },
                        rs.auto_record_mp,
                        Action::ReplayToggleAutoMp,
                    ),
                    (
                        if rs.record_self {
                            "Self Player: ON"
                        } else {
                            "Self Player: OFF"
                        },
                        rs.record_self,
                        Action::ReplayToggleRecordSelf,
                    ),
                ];
                for (i, (label, on, act)) in chips.into_iter().enumerate() {
                    let r = [content_x + i as f32 * (cw + chip_gap), chip_y, cw, 28.0];
                    ui.m3_filter_chip(r, label, on, None);
                    self.targets.push((r, act));
                }
                button(
                    ui,
                    &mut self.targets,
                    [content_x + content_w - open_dir_w, chip_y, open_dir_w, 28.0],
                    "Open Folder",
                    Action::OpenRawReplaysFolder,
                    false,
                );

                let info_y = chip_y + 34.0;
                let info_txt = ui.fit_text(
                    Face::Regular,
                    10.2,
                    &format!(
                        "{} raw .mcpr replay(s)  •  Stored in replays/raw/",
                        self.catalog.replays.len()
                    ),
                    content_w,
                );
                ui.text(
                    Face::Regular,
                    10.2,
                    content_x,
                    info_y,
                    my3_muted(),
                    &info_txt,
                );

                let list_top = info_y + 20.0;
                let list_bottom = (h - 46.0).max(list_top + 60.0);
                let row_h = if compact { 82.0 } else { 72.0 };
                let row_gap = 8.0;
                let total_h = self.catalog.replays.len() as f32 * (row_h + row_gap);
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let replays = self.catalog.replays.clone();
                let delete_confirm = self.catalog.replay_delete_confirm;
                let list_targets = &mut self.list_targets;
                ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                    if replays.is_empty() {
                        ui.rounded(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_bg());
                        ui.border(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_border());
                        ui.text(
                            Face::SemiBold,
                            13.0,
                            content_x + 14.0,
                            list_top + 20.0,
                            my3_text(),
                            "No .mcpr raw replays recorded yet",
                        );
                        let hint = ui.fit_text(
                            Face::Regular,
                            10.8,
                            "Enable Auto SP/MP above or start recording from Control Hub -> Replay in-game.",
                            content_w - 28.0,
                        );
                        ui.text(
                            Face::Regular,
                            10.8,
                            content_x + 14.0,
                            list_top + 44.0,
                            my3_muted(),
                            &hint,
                        );
                        return;
                    }
                    for (i, item) in replays.iter().enumerate() {
                        let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                        if ry + row_h < list_top || ry > list_bottom {
                            continue;
                        }
                        ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                        ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());
                        let badge = if item.meta.singleplayer {
                            "Singleplayer"
                        } else {
                            "Multiplayer"
                        };
                        let title = ui.fit_text(Face::SemiBold, 13.0, &item.display_name, content_w - 230.0);
                        ui.text(
                            Face::SemiBold,
                            13.0,
                            content_x + 14.0,
                            ry + 11.0,
                            my3_text(),
                            &title,
                        );
                        let size_mb = item.size_bytes as f64 / 1_048_576.0;
                        let dur = horizon_client::replay::format_duration_ms(item.meta.duration);
                        let meta = ui.fit_text(
                            Face::Regular,
                            10.4,
                            &format!(
                                "{badge}  •  {dur}  •  {size_mb:.2} MB  •  {} KF  •  {} Mrk",
                                item.keyframes_count, item.markers_count
                            ),
                            content_w - 210.0,
                        );
                        ui.text(
                            Face::Regular,
                            10.4,
                            content_x + 14.0,
                            ry + 33.0,
                            my3_muted(),
                            &meta,
                        );
                        let recorded_str = chrono::DateTime::from_timestamp_millis(item.meta.date as i64)
                            .map(|dt| {
                                dt.with_timezone(&chrono::Local)
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string()
                            })
                            .unwrap_or_else(|| format!("MC {}", item.meta.mcversion));
                        let date_line = ui.fit_text(
                            Face::Regular,
                            9.6,
                            &recorded_str,
                            content_w - 210.0,
                        );
                        ui.text(
                            Face::Regular,
                            9.6,
                            content_x + 14.0,
                            ry + 50.0,
                            my3_muted(),
                            &date_line,
                        );

                        let open_w = 104.0;
                        let del_w = 72.0;
                        let open_r = [
                            content_x + content_w - open_w - del_w - 18.0,
                            ry + (row_h - 32.0) * 0.5,
                            open_w,
                            32.0,
                        ];
                        let del_r = [
                            content_x + content_w - del_w - 12.0,
                            ry + (row_h - 32.0) * 0.5,
                            del_w,
                            32.0,
                        ];
                        ui.rounded(open_r[0], open_r[1], open_r[2], open_r[3], 9.0, my3_accent());
                        ui.centered_fit(
                            Face::SemiBold,
                            11.0,
                            open_r,
                            horizon_client::ui_theme::active_theme().on_accent,
                            "Open Viewer",
                        );
                        if let Some(c) = ui.clip_rect(open_r) {
                            self.targets.push((c, Action::PlayReplay(i)));
                            list_targets.push((c, Action::PlayReplay(i)));
                        }
                        let confirming = delete_confirm == Some(i);
                        ui.rounded(
                            del_r[0],
                            del_r[1],
                            del_r[2],
                            del_r[3],
                            9.0,
                            if confirming {
                                horizon_client::hud::rgba(220, 38, 38, 220)
                            } else {
                                my3_surface()
                            },
                        );
                        ui.border(del_r[0], del_r[1], del_r[2], del_r[3], 9.0, my3_card_border());
                        ui.centered_fit(
                            Face::SemiBold,
                            10.6,
                            del_r,
                            my3_text(),
                            if confirming { "Confirm" } else { "Delete" },
                        );
                        if let Some(c) = ui.clip_rect(del_r) {
                            self.targets.push((c, Action::DeleteReplay(i)));
                            list_targets.push((c, Action::DeleteReplay(i)));
                        }
                    }
                });
            }
            ReplaysSubTab::Rendered => {
                let bar_y = 98.0 + slide_y;
                let info_txt = ui.fit_text(
                    Face::Regular,
                    10.4,
                    &format!(
                        "{} rendered MP4(s)  •  replays/rendered/ & Movies/VortexPlus Replays",
                        self.catalog.rendered_replays.len()
                    ),
                    content_w - 116.0,
                );
                ui.text(Face::Regular, 10.4, content_x, bar_y + 7.0, my3_muted(), &info_txt);
                button(
                    ui,
                    &mut self.targets,
                    [content_x + content_w - 106.0, bar_y, 106.0, 28.0],
                    "Open Folder",
                    Action::OpenRenderedReplaysFolder,
                    false,
                );

                let list_top = bar_y + 38.0;
                let list_bottom = (h - 46.0).max(list_top + 60.0);
                let row_h = 68.0;
                let row_gap = 8.0;
                let total_h = self.catalog.rendered_replays.len() as f32 * (row_h + row_gap);
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let rendered = self.catalog.rendered_replays.clone();
                let del_confirm = self.catalog.rendered_replay_delete_confirm;
                let list_targets = &mut self.list_targets;
                ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                    if rendered.is_empty() {
                        ui.rounded(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_bg());
                        ui.border(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_border());
                        ui.text(
                            Face::SemiBold,
                            13.0,
                            content_x + 14.0,
                            list_top + 20.0,
                            my3_text(),
                            "No rendered MP4 replays yet",
                        );
                        let hint = ui.fit_text(
                            Face::Regular,
                            10.6,
                            "Open a Raw Replay, add 2+ Pos Keyframes, and tap Export to render an MP4.",
                            content_w - 28.0,
                        );
                        ui.text(Face::Regular, 10.6, content_x + 14.0, list_top + 44.0, my3_muted(), &hint);
                        return;
                    }
                    for (i, item) in rendered.iter().enumerate() {
                        let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                        if ry + row_h < list_top || ry > list_bottom {
                            continue;
                        }
                        ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                        ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());
                        let title = ui.fit_text(Face::SemiBold, 13.0, &item.display_name, content_w - 186.0);
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, ry + 12.0, my3_text(), &title);
                        let size_str = horizon_client::replay::format_size_bytes(item.size_bytes);
                        let date_str = chrono::DateTime::from_timestamp(item.modified_secs as i64, 0)
                            .map(|dt| {
                                dt.with_timezone(&chrono::Local)
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string()
                            })
                            .unwrap_or_else(|| "MP4 Video".to_owned());
                        let meta = ui.fit_text(
                            Face::Regular,
                            10.4,
                            &format!("MP4  •  {size_str}  •  {date_str}"),
                            content_w - 186.0,
                        );
                        ui.text(Face::Regular, 10.4, content_x + 14.0, ry + 36.0, my3_muted(), &meta);

                        let by = ry + (row_h - 32.0) * 0.5;
                        let play_r = [content_x + content_w - 166.0, by, 80.0, 32.0];
                        let del_r = [content_x + content_w - 80.0, by, 72.0, 32.0];
                        ui.rounded(play_r[0], play_r[1], play_r[2], play_r[3], 9.0, my3_accent());
                        ui.centered_fit(
                            Face::SemiBold,
                            11.0,
                            play_r,
                            horizon_client::ui_theme::active_theme().on_accent,
                            "Play MP4",
                        );
                        if let Some(c) = ui.clip_rect(play_r) {
                            self.targets.push((c, Action::PlayRenderedReplay(i)));
                            list_targets.push((c, Action::PlayRenderedReplay(i)));
                        }
                        let confirming = del_confirm == Some(i);
                        ui.rounded(
                            del_r[0],
                            del_r[1],
                            del_r[2],
                            del_r[3],
                            9.0,
                            if confirming {
                                horizon_client::hud::rgba(220, 38, 38, 220)
                            } else {
                                my3_surface()
                            },
                        );
                        ui.border(del_r[0], del_r[1], del_r[2], del_r[3], 9.0, my3_card_border());
                        ui.centered_fit(
                            Face::SemiBold,
                            10.6,
                            del_r,
                            my3_text(),
                            if confirming { "Confirm" } else { "Delete" },
                        );
                        if let Some(c) = ui.clip_rect(del_r) {
                            self.targets.push((c, Action::DeleteRenderedReplay(i)));
                            list_targets.push((c, Action::DeleteRenderedReplay(i)));
                        }
                    }
                });
            }
        }
    }

    fn draw_worlds_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        let header_y = 60.0 + slide_y;
        ui.text(
            Face::SemiBold,
            19.0,
            content_x,
            header_y + 2.0,
            my3_text(),
            "CurseForge Worlds",
        );
        let badge_w = if compact { 120.0 } else { 142.0 };
        let badge_r = [content_x + content_w - badge_w, header_y + 2.0, badge_w, 26.0];
        ui.rounded(badge_r[0], badge_r[1], badge_r[2], badge_r[3], 8.0, my3_surface_high());
        ui.border(badge_r[0], badge_r[1], badge_r[2], badge_r[3], 8.0, my3_card_border());
        ui.centered_fit(Face::SemiBold, 10.0, badge_r, my3_accent(), "CurseForge API");

        let row1_y = 98.0 + slide_y;
        let search_w = (content_w - 104.0).max(120.0);
        let search_r = ui.text_field(
            content_x,
            row1_y,
            search_w,
            32.0,
            "",
            &self.catalog.world_search_query,
            "Search CurseForge worlds & maps...",
            self.catalog.editing == Some("world_search_query"),
        );
        self.targets.push((search_r, Action::Field("world_search_query")));
        button(
            ui,
            &mut self.targets,
            [content_x + search_w + 8.0, row1_y, 96.0, 32.0],
            if self.catalog.world_discover_busy { "Loading..." } else { "Search" },
            Action::SearchDiscoverWorlds,
            true,
        );

        let list_top = row1_y + 42.0;
        let list_bottom = (h - 46.0).max(list_top + 60.0);
        let row_h = 72.0;
        let row_gap = 8.0;
        let total_h = self.catalog.world_discover_results.len() as f32 * (row_h + row_gap);
        let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
        self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
        self.list_view = Some([list_top, list_bottom, max_scroll]);

        let hits = self.catalog.world_discover_results.clone();
        let busy = self.catalog.world_discover_busy;
        let list_targets = &mut self.list_targets;
        ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
            if hits.is_empty() {
                ui.rounded(content_x, list_top + 6.0, content_w, 82.0, 14.0, my3_card_bg());
                ui.border(content_x, list_top + 6.0, content_w, 82.0, 14.0, my3_card_border());
                ui.text(Face::SemiBold, 13.0, content_x + 14.0, list_top + 20.0, my3_text(), "Browse CurseForge Worlds");
                let hint = ui.fit_text(
                    Face::Regular,
                    10.5,
                    if busy {
                        "Loading CurseForge worlds..."
                    } else {
                        "Tap Search to browse & install Minecraft worlds from CurseForge into Inventory -> World."
                    },
                    content_w - 28.0,
                );
                ui.text(Face::Regular, 10.5, content_x + 14.0, list_top + 43.0, my3_muted(), &hint);
                return;
            }
            for (i, proj) in hits.iter().enumerate() {
                let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                if ry + row_h < list_top || ry > list_bottom {
                    continue;
                }
                ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());

                let drawn_icon = if let Some((iw, ih, rgba)) = self.catalog.icons.get(&proj.id) {
                    ui.image(
                        &proj.id,
                        *iw,
                        *ih,
                        rgba,
                        content_x + 12.0,
                        ry + 12.0,
                        48.0,
                        48.0,
                    )
                } else {
                    false
                };
                if !drawn_icon {
                    ui.rounded(
                        content_x + 12.0,
                        ry + 12.0,
                        48.0,
                        48.0,
                        12.0,
                        my3_accent_soft(),
                    );
                    ui.icon(
                        Icon::Folder,
                        content_x + 24.0,
                        ry + 24.0,
                        24.0,
                        my3_accent(),
                    );
                }

                let text_x = content_x + 70.0;
                let text_max_w = (content_w - 172.0).max(80.0);
                let title = ui.fit_text(Face::SemiBold, 13.0, &proj.title, text_max_w);
                ui.text(Face::SemiBold, 13.0, text_x, ry + 11.0, my3_text(), &title);
                let meta_txt = if proj.author.is_empty() {
                    proj.summary.clone()
                } else {
                    format!("by {}  •  {} downloads  •  {}", proj.author, proj.downloads, proj.summary)
                };
                let summary = ui.fit_text(Face::Regular, 10.4, &meta_txt, text_max_w);
                ui.text(Face::Regular, 10.4, text_x, ry + 35.0, my3_muted(), &summary);

                let by = ry + (row_h - 30.0) * 0.5;
                let ins_r = [content_x + content_w - 92.0, by, 84.0, 30.0];
                ui.rounded(ins_r[0], ins_r[1], ins_r[2], ins_r[3], 9.0, my3_accent());
                ui.centered_fit(
                    Face::SemiBold,
                    10.6,
                    ins_r,
                    color::hex(0x0c0e14, 255),
                    if busy { "Wait..." } else { "Install" },
                );
                if !busy && let Some(c) = ui.clip_rect(ins_r) {
                    self.targets.push((c, Action::InstallDiscoverWorld(i)));
                    list_targets.push((c, Action::InstallDiscoverWorld(i)));
                }
            }
        });
    }

    fn draw_inventory_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        use crate::catalog::{InventorySubTab, format_play_time, game_mode_label};

        let header_y = 60.0 + slide_y;
        if let Some(info) = self.catalog.world_inspection.clone() {
            ui.text(
                Face::SemiBold,
                18.0,
                content_x,
                header_y + 2.0,
                my3_text(),
                &ui.fit_text(Face::SemiBold, 18.0, &info.name, content_w - 196.0),
            );
            let back_r = [content_x + content_w - 86.0, header_y, 86.0, 30.0];
            button(ui, &mut self.targets, back_r, "Back", Action::CloseWorldInspection, false);
            if let Some(idx) = self.catalog.worlds.iter().position(|w| w.folder == info.folder) {
                let play_r = [content_x + content_w - 184.0, header_y, 90.0, 30.0];
                button(ui, &mut self.targets, play_r, "Play World", Action::PlayWorld(idx), true);
            }

            let list_top = 98.0 + slide_y;
            let list_bottom = (h - 46.0).max(list_top + 60.0);
            let mut y_cursor = 0.0_f32;
            let card_gap = 10.0;
            let overview_h = if compact { 126.0 } else { 104.0 };
            let analytics_h = if compact { 126.0 } else { 104.0 };
            let equip_h = 108.0;
            let inv_rows = (info.inventory.len().min(12) + 1) / 2;
            let inv_h = (56.0 + inv_rows as f32 * 20.0).max(82.0);
            let ender_rows = (info.ender_chest.len().min(8) + 1) / 2;
            let ender_h = if info.ender_chest.is_empty() {
                68.0
            } else {
                54.0 + ender_rows as f32 * 20.0
            };
            let total_h = overview_h + analytics_h + equip_h + inv_h + ender_h + card_gap * 5.0;
            let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
            self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
            self.list_view = Some([list_top, list_bottom, max_scroll]);

            ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                // Card 1: World & Player Overview
                let cy = list_top + y_cursor - self.catalog.scroll;
                if cy + overview_h >= list_top && cy <= list_bottom {
                    ui.rounded(content_x, cy, content_w, overview_h, 13.0, my3_card_bg());
                    ui.border(content_x, cy, content_w, overview_h, 13.0, my3_card_border());
                    ui.text(Face::SemiBold, 13.0, content_x + 14.0, cy + 11.0, my3_text(), "World & Player Overview");
                    let mode_s = game_mode_label(info.game_mode, info.hardcore);
                    let size_mb = info.size_bytes as f64 / 1_048_576.0;
                    let line1 = ui.fit_text(
                        Face::Regular,
                        10.6,
                        &format!(
                            "{mode_s}  •  {}  •  Day {}  •  Difficulty: {}  •  {size_mb:.1} MB",
                            info.dimension, info.day, info.difficulty
                        ),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.6, content_x + 14.0, cy + 34.0, my3_muted(), &line1);
                    let hearts = (info.health / 2.0).max(0.0);
                    let line2 = ui.fit_text(
                        Face::Regular,
                        10.6,
                        &format!(
                            "Health: {hearts:.1}/10 ♥  •  Hunger: {}/20  •  XP Level: {}  •  Commands: {}",
                            info.food,
                            info.xp_level,
                            if info.allow_commands { "ON" } else { "OFF" }
                        ),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.6, content_x + 14.0, cy + 54.0, my3_text(), &line2);
                    let line3 = ui.fit_text(
                        Face::Regular,
                        10.2,
                        &format!("Seed: {}  •  Folder: saves/{}", info.seed, info.folder),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.2, content_x + 14.0, cy + 74.0, my3_muted(), &line3);
                }
                y_cursor += overview_h + card_gap;

                // Card 2: Play Analysis (stats/*.json)
                let ay = list_top + y_cursor - self.catalog.scroll;
                if ay + analytics_h >= list_top && ay <= list_bottom {
                    ui.rounded(content_x, ay, content_w, analytics_h, 13.0, my3_card_bg());
                    ui.border(content_x, ay, content_w, analytics_h, 13.0, my3_card_border());
                    ui.text(Face::SemiBold, 13.0, content_x + 14.0, ay + 11.0, my3_text(), "Play Analysis & Session Stats");
                    let st = &info.stats;
                    let walked_km = st.walked_meters as f64 / 1000.0;
                    let s1 = ui.fit_text(
                        Face::Regular,
                        10.8,
                        &format!(
                            "Play Time: {}   •   Blocks Mined: {}   •   Items Crafted: {}",
                            format_play_time(st.play_time_secs),
                            st.blocks_mined,
                            st.items_crafted
                        ),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.8, content_x + 14.0, ay + 35.0, my3_text(), &s1);
                    let s2 = ui.fit_text(
                        Face::Regular,
                        10.6,
                        &format!(
                            "Mob Kills: {}   •   Deaths: {}   •   Jumps: {}   •   Walked: {walked_km:.2} km",
                            st.mob_kills, st.deaths, st.jumps
                        ),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.6, content_x + 14.0, ay + 57.0, my3_muted(), &s2);
                    let s3 = ui.fit_text(
                        Face::Regular,
                        10.2,
                        &format!(
                            "Hotbar: {}/9 used   •   Inventory: {}/36 slots ({} items)   •   Ender Chest: {}/27 stacks",
                            info.hotbar.len(), info.occupied_slots, info.total_items, info.ender_stacks
                        ),
                        content_w - 28.0,
                    );
                    ui.text(Face::Regular, 10.2, content_x + 14.0, ay + 77.0, my3_text(), &s3);
                }
                y_cursor += analytics_h + card_gap;

                // Card 3: Equipped Armor & Offhand + Hotbar
                let ey = list_top + y_cursor - self.catalog.scroll;
                if ey + equip_h >= list_top && ey <= list_bottom {
                    ui.rounded(content_x, ey, content_w, equip_h, 13.0, my3_card_bg());
                    ui.border(content_x, ey, content_w, equip_h, 13.0, my3_card_border());
                    ui.text(Face::SemiBold, 13.0, content_x + 14.0, ey + 11.0, my3_text(), "Equipped Gear & Hotbar");
                    let armor_str = format!(
                        "Head: {}  •  Chest: {}  •  Legs: {}  •  Feet: {}",
                        info.armor[3].as_deref().unwrap_or("Empty"),
                        info.armor[2].as_deref().unwrap_or("Empty"),
                        info.armor[1].as_deref().unwrap_or("Empty"),
                        info.armor[0].as_deref().unwrap_or("Empty"),
                    );
                    let armor_fit = ui.fit_text(Face::Regular, 10.4, &armor_str, content_w - 28.0);
                    ui.text(Face::Regular, 10.4, content_x + 14.0, ey + 34.0, my3_muted(), &armor_fit);
                    let off_str = format!("Offhand: {}", info.offhand.as_deref().unwrap_or("Empty"));
                    ui.text(Face::Regular, 10.4, content_x + 14.0, ey + 54.0, my3_text(), &off_str);
                    let hb_line = if info.hotbar.is_empty() {
                        "Hotbar: Empty".to_owned()
                    } else {
                        info.hotbar
                            .iter()
                            .take(6)
                            .map(|(s, name, cnt)| {
                                if *cnt > 1 {
                                    format!("[{}] {name} x{cnt}", s + 1)
                                } else {
                                    format!("[{}] {name}", s + 1)
                                }
                            })
                            .collect::<Vec<_>>()
                            .join("  •  ")
                    };
                    let hb_fit = ui.fit_text(Face::Regular, 10.2, &hb_line, content_w - 28.0);
                    ui.text(Face::Regular, 10.2, content_x + 14.0, ey + 75.0, my3_muted(), &hb_fit);
                }
                y_cursor += equip_h + card_gap;

                // Card 4: Main Inventory Summary
                let iy = list_top + y_cursor - self.catalog.scroll;
                if iy + inv_h >= list_top && iy <= list_bottom {
                    ui.rounded(content_x, iy, content_w, inv_h, 13.0, my3_card_bg());
                    ui.border(content_x, iy, content_w, inv_h, 13.0, my3_card_border());
                    ui.text(
                        Face::SemiBold,
                        13.0,
                        content_x + 14.0,
                        iy + 11.0,
                        my3_text(),
                        &format!("Inventory Breakdown ({} items across {} slots)", info.total_items, info.occupied_slots),
                    );
                    if info.inventory.is_empty() {
                        ui.text(Face::Regular, 10.5, content_x + 14.0, iy + 38.0, my3_muted(), "Inventory is empty.");
                    } else {
                        let col_w = (content_w - 36.0) * 0.5;
                        for (idx, (item_name, count)) in info.inventory.iter().take(12).enumerate() {
                            let col = idx % 2;
                            let row = idx / 2;
                            let ix = content_x + 14.0 + col as f32 * (col_w + 8.0);
                            let i_y = iy + 36.0 + row as f32 * 20.0;
                            let txt = ui.fit_text(Face::Regular, 10.4, &format!("{item_name}  x{count}"), col_w);
                            ui.text(Face::Regular, 10.4, ix, i_y, my3_text(), &txt);
                        }
                    }
                }
                y_cursor += inv_h + card_gap;

                // Card 5: Ender Chest Summary
                let cy2 = list_top + y_cursor - self.catalog.scroll;
                if cy2 + ender_h >= list_top && cy2 <= list_bottom {
                    ui.rounded(content_x, cy2, content_w, ender_h, 13.0, my3_card_bg());
                    ui.border(content_x, cy2, content_w, ender_h, 13.0, my3_card_border());
                    ui.text(
                        Face::SemiBold,
                        13.0,
                        content_x + 14.0,
                        cy2 + 11.0,
                        my3_text(),
                        &format!("Ender Chest ({}/27 slots)", info.ender_stacks),
                    );
                    if info.ender_chest.is_empty() {
                        ui.text(Face::Regular, 10.5, content_x + 14.0, cy2 + 36.0, my3_muted(), "Ender Chest is empty.");
                    } else {
                        let col_w = (content_w - 36.0) * 0.5;
                        for (idx, (item_name, count)) in info.ender_chest.iter().take(8).enumerate() {
                            let col = idx % 2;
                            let row = idx / 2;
                            let ix = content_x + 14.0 + col as f32 * (col_w + 8.0);
                            let i_y = cy2 + 36.0 + row as f32 * 20.0;
                            let txt = ui.fit_text(Face::Regular, 10.4, &format!("{item_name}  x{count}"), col_w);
                            ui.text(Face::Regular, 10.4, ix, i_y, my3_text(), &txt);
                        }
                    }
                }
            });
            return;
        }

        ui.text(
            Face::SemiBold,
            19.0,
            content_x,
            header_y + 2.0,
            my3_text(),
            "Inventory",
        );
        let seg_w = if compact { 76.0 } else { 92.0 };
        let tabs = [
            (InventorySubTab::World, "World"),
            (InventorySubTab::Server, "Server"),
            (InventorySubTab::Screenshot, "Screenshot"),
        ];
        let group = [content_x + content_w - seg_w * 3.0, header_y - 1.0, seg_w * 3.0, 30.0];
        for (i, (tab, lbl)) in tabs.into_iter().enumerate() {
            let r = group;
            ui.m3_connected_segment(
                r,
                i,
                3,
                lbl,
                self.catalog.inventory_sub_tab == tab,
                None,
            );
            let cell_w = group[2] / 3.0;
            let cell = [group[0] + i as f32 * cell_w, group[1], cell_w, group[3]];
            self.targets.push((cell, Action::SetInventorySubTab(tab)));
        }

        match self.catalog.inventory_sub_tab {
            InventorySubTab::World => {
                let bar_y = 98.0 + slide_y;
                let btn_w = ((content_w - 16.0) / 3.0).min(138.0);
                button(ui, &mut self.targets, [content_x, bar_y, btn_w, 30.0], "Refresh", Action::RefreshWorlds, false);
                button(ui, &mut self.targets, [content_x + btn_w + 8.0, bar_y, btn_w, 30.0], "Import .zip", Action::ImportWorldZip, true);
                button(ui, &mut self.targets, [content_x + (btn_w + 8.0) * 2.0, bar_y, btn_w, 30.0], "Import Folder", Action::ImportWorldFolder, false);

                let list_top = bar_y + 40.0;
                let list_bottom = (h - 46.0).max(list_top + 60.0);
                let row_h = if compact { 82.0 } else { 72.0 };
                let row_gap = 8.0;
                let total_h = self.catalog.worlds.len() as f32 * (row_h + row_gap);
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let worlds = self.catalog.worlds.clone();
                let del_confirm = self.catalog.world_delete_confirm;
                let list_targets = &mut self.list_targets;
                ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                    if worlds.is_empty() {
                        ui.rounded(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_bg());
                        ui.border(content_x, list_top + 6.0, content_w, 84.0, 14.0, my3_card_border());
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, list_top + 20.0, my3_text(), "No saved worlds in saves/ yet");
                        let hint = ui.fit_text(
                            Face::Regular,
                            10.6,
                            "Create a world in-game, import a .zip/.mcworld archive above, or download one from Worlds.",
                            content_w - 28.0,
                        );
                        ui.text(Face::Regular, 10.6, content_x + 14.0, list_top + 44.0, my3_muted(), &hint);
                        return;
                    }
                    for (i, w_item) in worlds.iter().enumerate() {
                        let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                        if ry + row_h < list_top || ry > list_bottom {
                            continue;
                        }
                        ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                        ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());
                        let btn_area = if compact { 216.0 } else { 236.0 };
                        let title = ui.fit_text(Face::SemiBold, 13.0, &w_item.name, content_w - btn_area);
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, ry + 11.0, my3_text(), &title);
                        let size_mb = w_item.size_bytes as f64 / 1_048_576.0;
                        let mode_lbl = game_mode_label(w_item.game_mode, w_item.hardcore);
                        let status_tag = if w_item.corrupted {
                            "Corrupted"
                        } else if w_item.locked {
                            "In Use"
                        } else {
                            mode_lbl
                        };
                        let meta = ui.fit_text(
                            Face::Regular,
                            10.4,
                            &format!(
                                "{status_tag}  •  Day {}  •  {}  •  {size_mb:.1} MB",
                                w_item.day,
                                format_play_time(w_item.play_time_secs)
                            ),
                            content_w - btn_area,
                        );
                        ui.text(Face::Regular, 10.4, content_x + 14.0, ry + 34.0, my3_muted(), &meta);

                        let by = ry + (row_h - 30.0) * 0.5;
                        let play_r = [content_x + content_w - 208.0, by, 58.0, 30.0];
                        let ana_r = [content_x + content_w - 144.0, by, 70.0, 30.0];
                        let del_r = [content_x + content_w - 68.0, by, 60.0, 30.0];
                        ui.rounded(play_r[0], play_r[1], play_r[2], play_r[3], 9.0, my3_accent());
                        ui.centered_fit(Face::SemiBold, 10.6, play_r, color::hex(0x0c0e14, 255), "Play");
                        if let Some(c) = ui.clip_rect(play_r) {
                            self.targets.push((c, Action::PlayWorld(i)));
                            list_targets.push((c, Action::PlayWorld(i)));
                        }
                        ui.rounded(ana_r[0], ana_r[1], ana_r[2], ana_r[3], 9.0, my3_surface_high());
                        ui.border(ana_r[0], ana_r[1], ana_r[2], ana_r[3], 9.0, my3_card_border());
                        ui.centered_fit(Face::SemiBold, 10.2, ana_r, my3_text(), "Analyze");
                        if let Some(c) = ui.clip_rect(ana_r) {
                            self.targets.push((c, Action::InspectWorld(i)));
                            list_targets.push((c, Action::InspectWorld(i)));
                        }
                        let confirming = del_confirm == Some(i);
                        ui.rounded(
                            del_r[0],
                            del_r[1],
                            del_r[2],
                            del_r[3],
                            9.0,
                            if confirming {
                                horizon_client::hud::rgba(220, 38, 38, 220)
                            } else {
                                my3_surface()
                            },
                        );
                        ui.border(del_r[0], del_r[1], del_r[2], del_r[3], 9.0, my3_card_border());
                        ui.centered_fit(
                            Face::SemiBold,
                            10.2,
                            del_r,
                            my3_text(),
                            if confirming { "Confirm" } else { "Delete" },
                        );
                        if let Some(c) = ui.clip_rect(del_r) {
                            self.targets.push((c, Action::DeleteWorld(i)));
                            list_targets.push((c, Action::DeleteWorld(i)));
                        }
                    }
                });
            }
            InventorySubTab::Server => {
                let row1_y = 98.0 + slide_y;
                let add_btn_w = 78.0;
                let fields_w = (content_w - add_btn_w - 14.0).max(160.0);
                let name_w = fields_w * 0.42;
                let ip_w = fields_w - name_w - 6.0;
                let name_r = ui.text_field(
                    content_x,
                    row1_y,
                    name_w,
                    32.0,
                    "",
                    &self.catalog.add_server_name,
                    "Server name...",
                    self.catalog.editing == Some("add_server_name"),
                );
                self.targets.push((name_r, Action::Field("add_server_name")));
                let ip_r = ui.text_field(
                    content_x + name_w + 6.0,
                    row1_y,
                    ip_w,
                    32.0,
                    "",
                    &self.catalog.add_server_ip,
                    "Address (play.example.net)...",
                    self.catalog.editing == Some("add_server_ip"),
                );
                self.targets.push((ip_r, Action::Field("add_server_ip")));
                button(
                    ui,
                    &mut self.targets,
                    [content_x + fields_w + 12.0, row1_y, add_btn_w, 32.0],
                    "+ Add",
                    Action::AddServer,
                    true,
                );

                let list_top = row1_y + 42.0;
                let list_bottom = (h - 46.0).max(list_top + 60.0);
                let row_h = 66.0;
                let row_gap = 8.0;
                let total_h = self.catalog.servers.len() as f32 * (row_h + row_gap);
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let servers = self.catalog.servers.clone();
                let del_confirm = self.catalog.server_delete_confirm;
                let list_targets = &mut self.list_targets;
                ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                    if servers.is_empty() {
                        ui.rounded(content_x, list_top + 6.0, content_w, 76.0, 14.0, my3_card_bg());
                        ui.border(content_x, list_top + 6.0, content_w, 76.0, 14.0, my3_card_border());
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, list_top + 20.0, my3_text(), "No saved multiplayer servers");
                        ui.text(Face::Regular, 10.6, content_x + 14.0, list_top + 42.0, my3_muted(), "Add a server above — it saves directly to servers.dat.");
                        return;
                    }
                    for (i, srv) in servers.iter().enumerate() {
                        let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                        if ry + row_h < list_top || ry > list_bottom {
                            continue;
                        }
                        ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                        ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());
                        let title = ui.fit_text(Face::SemiBold, 13.0, &srv.name, content_w - 156.0);
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, ry + 11.0, my3_text(), &title);
                        let ip_txt = ui.fit_text(Face::Regular, 10.5, &srv.ip, content_w - 156.0);
                        ui.text(Face::Regular, 10.5, content_x + 14.0, ry + 34.0, my3_muted(), &ip_txt);

                        let by = ry + (row_h - 30.0) * 0.5;
                        let join_r = [content_x + content_w - 140.0, by, 64.0, 30.0];
                        let del_r = [content_x + content_w - 70.0, by, 62.0, 30.0];
                        ui.rounded(join_r[0], join_r[1], join_r[2], join_r[3], 9.0, my3_accent());
                        ui.centered_fit(Face::SemiBold, 10.6, join_r, color::hex(0x0c0e14, 255), "Join");
                        if let Some(c) = ui.clip_rect(join_r) {
                            self.targets.push((c, Action::JoinServer(i)));
                            list_targets.push((c, Action::JoinServer(i)));
                        }
                        let confirming = del_confirm == Some(i);
                        ui.rounded(
                            del_r[0],
                            del_r[1],
                            del_r[2],
                            del_r[3],
                            9.0,
                            if confirming {
                                horizon_client::hud::rgba(220, 38, 38, 220)
                            } else {
                                my3_surface()
                            },
                        );
                        ui.border(del_r[0], del_r[1], del_r[2], del_r[3], 9.0, my3_card_border());
                        ui.centered_fit(
                            Face::SemiBold,
                            10.2,
                            del_r,
                            my3_text(),
                            if confirming { "Confirm" } else { "Delete" },
                        );
                        if let Some(c) = ui.clip_rect(del_r) {
                            self.targets.push((c, Action::DeleteServer(i)));
                            list_targets.push((c, Action::DeleteServer(i)));
                        }
                    }
                });
            }
            InventorySubTab::Screenshot => {
                let bar_y = 98.0 + slide_y;
                let btn_w = ((content_w - 8.0) / 2.0).min(156.0);
                button(
                    ui,
                    &mut self.targets,
                    [content_x, bar_y, btn_w, 30.0],
                    "Refresh",
                    Action::RefreshScreenshots,
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    [content_x + btn_w + 8.0, bar_y, btn_w, 30.0],
                    "Open Folder",
                    Action::OpenScreenshotsFolder,
                    false,
                );

                let list_top = bar_y + 40.0;
                let list_bottom = (h - 46.0).max(list_top + 60.0);
                let row_h = 68.0;
                let row_gap = 8.0;
                let total_h = self.catalog.screenshots.len() as f32 * (row_h + row_gap);
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let shots = self.catalog.screenshots.clone();
                let del_confirm = self.catalog.screenshot_delete_confirm;
                let list_targets = &mut self.list_targets;
                ui.clipped([content_x - 2.0, list_top, content_w + 4.0, list_bottom - list_top], |ui| {
                    if shots.is_empty() {
                        ui.rounded(content_x, list_top + 6.0, content_w, 80.0, 14.0, my3_card_bg());
                        ui.border(content_x, list_top + 6.0, content_w, 80.0, 14.0, my3_card_border());
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, list_top + 20.0, my3_text(), "No screenshots captured yet");
                        ui.text(Face::Regular, 10.5, content_x + 14.0, list_top + 43.0, my3_muted(), "In-game screenshots from screenshots/ will appear here.");
                        return;
                    }
                    for (i, shot) in shots.iter().enumerate() {
                        let ry = list_top + i as f32 * (row_h + row_gap) - self.catalog.scroll;
                        if ry + row_h < list_top || ry > list_bottom {
                            continue;
                        }
                        ui.rounded(content_x, ry, content_w, row_h, 13.0, my3_card_bg());
                        ui.border(content_x, ry, content_w, row_h, 13.0, my3_card_border());
                        let title = ui.fit_text(Face::SemiBold, 13.0, &shot.file_name, content_w - 178.0);
                        ui.text(Face::SemiBold, 13.0, content_x + 14.0, ry + 11.0, my3_text(), &title);
                        let size_str = horizon_client::replay::format_size_bytes(shot.size_bytes);
                        let date_str = chrono::DateTime::from_timestamp(shot.modified_secs as i64, 0)
                            .map(|dt| {
                                dt.with_timezone(&chrono::Local)
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string()
                            })
                            .unwrap_or_else(|| "Screenshot".to_owned());
                        let meta = ui.fit_text(
                            Face::Regular,
                            10.4,
                            &format!("{size_str}  •  {date_str}"),
                            content_w - 178.0,
                        );
                        ui.text(Face::Regular, 10.4, content_x + 14.0, ry + 34.0, my3_muted(), &meta);

                        let by = ry + (row_h - 30.0) * 0.5;
                        let exp_r = [content_x + content_w - 156.0, by, 76.0, 30.0];
                        let del_r = [content_x + content_w - 74.0, by, 66.0, 30.0];
                        ui.rounded(exp_r[0], exp_r[1], exp_r[2], exp_r[3], 9.0, my3_accent());
                        ui.centered_fit(Face::SemiBold, 10.6, exp_r, color::hex(0x0c0e14, 255), "Export");
                        if let Some(c) = ui.clip_rect(exp_r) {
                            self.targets.push((c, Action::ExportScreenshot(i)));
                            list_targets.push((c, Action::ExportScreenshot(i)));
                        }
                        let confirming = del_confirm == Some(i);
                        ui.rounded(
                            del_r[0],
                            del_r[1],
                            del_r[2],
                            del_r[3],
                            9.0,
                            if confirming {
                                horizon_client::hud::rgba(220, 38, 38, 220)
                            } else {
                                my3_surface()
                            },
                        );
                        ui.border(del_r[0], del_r[1], del_r[2], del_r[3], 9.0, my3_card_border());
                        ui.centered_fit(
                            Face::SemiBold,
                            10.2,
                            del_r,
                            my3_text(),
                            if confirming { "Confirm" } else { "Delete" },
                        );
                        if let Some(c) = ui.clip_rect(del_r) {
                            self.targets.push((c, Action::DeleteScreenshot(i)));
                            list_targets.push((c, Action::DeleteScreenshot(i)));
                        }
                    }
                });
            }
        }
    }

    fn draw_installed(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        use crate::catalog::{InstalledFilter, InstalledSubTab};
        use horizon_client::content_files::Kind;

        let header_y = 60.0 + slide_y;
        ui.text(
            Face::SemiBold,
            19.0,
            content_x,
            header_y + 2.0,
            my3_text(),
            if self.catalog.installed_sub_tab == InstalledSubTab::Library {
                "Content Library"
            } else {
                "Profile File Manager"
            },
        );

        // Top right Material 2026 Connected Button Group (Library vs File Manager)
        let tab_w = if compact { 106.0 } else { 128.0 };
        let group = [content_x + content_w - tab_w * 2.0, header_y - 1.0, tab_w * 2.0, 32.0];
        let lib_rect = group;
        let fm_rect = group;
        ui.m3_connected_segment(
            lib_rect,
            0,
            2,
            "Library",
            self.catalog.installed_sub_tab == InstalledSubTab::Library,
            Some(Icon::Installed),
        );
        self.targets
            .push(([group[0], group[1], group[2] * 0.5, group[3]],
                Action::SetInstalledSubTab(InstalledSubTab::Library)));
        ui.m3_connected_segment(
            fm_rect,
            1,
            2,
            "File Manager",
            self.catalog.installed_sub_tab == InstalledSubTab::FileManager,
            Some(Icon::Folder),
        );
        self.targets
            .push(([group[0] + group[2] * 0.5, group[1], group[2] * 0.5, group[3]],
                Action::SetInstalledSubTab(InstalledSubTab::FileManager)));

        if self.catalog.installed_sub_tab == InstalledSubTab::Library {
            // Row 1: Search filter input + Sort selector + Quick Import CTA
            let row1_y = 96.0 + slide_y;
            let sort_w = if compact { 96.0 } else { 114.0 };
            let imp_w = if compact { 78.0 } else { 94.0 };
            let search_w = (content_w - sort_w - imp_w - 14.0).max(100.0);
            let search_r = ui.text_field(
                content_x,
                row1_y,
                search_w,
                34.0,
                "",
                &self.catalog.installed_query,
                "Search installed mods, packs & shaders...",
                self.catalog.editing == Some("installed_search"),
            );
            self.targets
                .push((search_r, Action::Field("installed_search")));

            let sort_r = [content_x + search_w + 7.0, row1_y, sort_w, 34.0];
            button(
                ui,
                &mut self.targets,
                sort_r,
                self.catalog.installed_sort.label(),
                Action::CycleInstalledSort,
                false,
            );

            let import_kind = match self.catalog.installed_filter {
                InstalledFilter::Mods | InstalledFilter::All => Kind::Mods,
                InstalledFilter::Packs => Kind::Packs,
                InstalledFilter::Shaders => Kind::Shaders,
            };
            let imp_r = [content_x + search_w + sort_w + 14.0, row1_y, imp_w, 34.0];
            button(
                ui,
                &mut self.targets,
                imp_r,
                "+ Import",
                Action::Import(import_kind),
                true,
            );

            // Row 2: Category filter pills (All, Mods, Resource Packs, Shaders)
            let row2_y = 136.0 + slide_y;
            let pill_gap = 6.0;
            let pill_w = ((content_w - pill_gap * 3.0) / 4.0).max(64.0);
            for (i, filter) in InstalledFilter::ALL.into_iter().enumerate() {
                let count = self
                    .catalog
                    .local
                    .iter()
                    .filter(|item| filter.matches(item.kind))
                    .count();
                let lbl = if compact && filter == InstalledFilter::Packs {
                    format!("Packs ({count})")
                } else {
                    format!("{} ({count})", filter.label())
                };
                let pr = [
                    content_x + i as f32 * (pill_w + pill_gap),
                    row2_y,
                    pill_w,
                    28.0,
                ];
                let f_icon = match filter {
                    InstalledFilter::All => Some(Icon::Installed),
                    InstalledFilter::Mods => Some(Icon::Mods),
                    InstalledFilter::Packs => Some(Icon::Packs),
                    InstalledFilter::Shaders => Some(Icon::Shaders),
                };
                ui.m3_filter_chip(
                    pr,
                    &lbl,
                    self.catalog.installed_filter == filter,
                    f_icon,
                );
                self.targets.push((pr, Action::SetInstalledFilter(filter)));
            }

            // Filtered items list
            let q = self.catalog.installed_query.trim().to_lowercase();
            let filtered: Vec<(usize, crate::catalog::LocalItem)> = self
                .catalog
                .local
                .iter()
                .cloned()
                .enumerate()
                .filter(|(_, item)| {
                    self.catalog.installed_filter.matches(item.kind)
                        && (q.is_empty()
                            || item.title.to_lowercase().contains(&q)
                            || item.file.to_lowercase().contains(&q)
                            || item.subtitle.to_lowercase().contains(&q))
                })
                .collect();

            let top = 172.0 + slide_y;
            let bottom = h - 42.0;
            if filtered.is_empty() {
                self.list_view = None;
                let card_h = (bottom - top - 8.0).clamp(110.0, 176.0);
                ui.rounded(content_x, top, content_w, card_h, 18.0, my3_surface());
                ui.border(content_x, top, content_w, card_h, 18.0, my3_border());
                ui.rounded(
                    content_x + 20.0,
                    top + 18.0,
                    42.0,
                    42.0,
                    12.0,
                    my3_accent_soft(),
                );
                ui.icon(
                    Icon::Installed,
                    content_x + 30.0,
                    top + 28.0,
                    22.0,
                    my3_accent(),
                );
                ui.text(
                    Face::SemiBold,
                    16.0,
                    content_x + 74.0,
                    top + 18.0,
                    my3_text(),
                    if self.catalog.local.is_empty() {
                        "No local add-ons installed yet"
                    } else {
                        "No installed add-ons match your filter"
                    },
                );
                ui.hint_line(
                    content_x + 74.0,
                    top + 42.0,
                    (content_w - 92.0).max(80.0),
                    "Import .hmod/.jar mods, .zip resource packs, or shader packs — or browse files in File Manager.",
                    my3_muted(),
                );
                let cta_y = top + card_h - 46.0;
                let cta_w = ((content_w - 56.0) / 3.0).clamp(88.0, 168.0);
                button(
                    ui,
                    &mut self.targets,
                    [content_x + 20.0, cta_y, cta_w, 34.0],
                    "Import Mod",
                    Action::Import(Kind::Mods),
                    true,
                );
                button(
                    ui,
                    &mut self.targets,
                    [content_x + 28.0 + cta_w, cta_y, cta_w, 34.0],
                    "Import Pack",
                    Action::Import(Kind::Packs),
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    [content_x + 36.0 + cta_w * 2.0, cta_y, cta_w, 34.0],
                    "File Manager",
                    Action::SetInstalledSubTab(InstalledSubTab::FileManager),
                    false,
                );
                return;
            }

            let row_h = 68.0;
            let total_h = filtered.len() as f32 * row_h;
            let max_scroll = (total_h - (bottom - top)).max(0.0);
            self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
            self.list_view = Some([top, bottom, max_scroll]);

            ui.set_clip(Some([
                content_x - 2.0,
                top,
                content_w + 4.0,
                (bottom - top).max(1.0),
            ]));
            for (row_idx, (orig_idx, item)) in filtered.into_iter().enumerate() {
                let y = top + row_idx as f32 * row_h - self.catalog.scroll;
                let card_h = 62.0;
                let toggle_r = [content_x + content_w - 196.0, y + 12.0, 56.0, 38.0];
                let export_r = [content_x + content_w - 132.0, y + 14.0, 58.0, 34.0];
                let delete_r = [content_x + content_w - 68.0, y + 14.0, 58.0, 34.0];
                self.list_targets
                    .push((toggle_r, Action::ToggleLocal(orig_idx)));
                self.list_targets
                    .push((export_r, Action::ExportLocal(orig_idx)));
                self.list_targets
                    .push((delete_r, Action::DeleteLocal(orig_idx)));

                if y + card_h < top || y > bottom {
                    continue;
                }
                ui.rounded(content_x, y, content_w, card_h, 16.0,
                    color::with_alpha(my3_text(), if item.enabled { 0.075 } else { 0.045 }));
                ui.border(content_x, y, content_w, card_h, 16.0,
                    if item.enabled { color::with_alpha(my3_accent(), 0.60) } else { my3_card_border() });
                if item.enabled {
                    ui.rounded(content_x + 1.0, y + 14.0, 3.0, card_h - 28.0, 1.5, my3_accent());
                }

                // Left project/mod icon or centered vector icon inside 44x44dp box
                let kind_icon = match item.kind {
                    Kind::Mods => Icon::Mods,
                    Kind::Packs => Icon::Packs,
                    Kind::Shaders => Icon::Shaders,
                };
                let raw_stem = item
                    .file
                    .strip_prefix("horizon-native-mods/")
                    .or_else(|| item.file.strip_prefix("horizon-mods/"))
                    .or_else(|| item.file.strip_prefix("builtin:"))
                    .unwrap_or(&item.file);
                let raw_stem = raw_stem
                    .strip_suffix(".hnmod")
                    .or_else(|| raw_stem.strip_suffix(".hmod"))
                    .or_else(|| raw_stem.strip_suffix(".jar"))
                    .or_else(|| raw_stem.strip_suffix(".hshader"))
                    .or_else(|| raw_stem.strip_suffix(".zip"))
                    .unwrap_or(raw_stem);
                let canon_icon_id = horizon_client::jar_transpiler::sanitize_mod_id(raw_stem);
                let icon_entry = self
                    .catalog
                    .icons
                    .get(&item.file)
                    .map(|v| (item.file.as_str(), v))
                    .or_else(|| {
                        self.catalog
                            .icons
                            .get(raw_stem)
                            .map(|v| (raw_stem, v))
                    })
                    .or_else(|| {
                        self.catalog
                            .icons
                            .get(&canon_icon_id)
                            .map(|v| (canon_icon_id.as_str(), v))
                    });
                let drawn_img = if let Some((ik, (iw, ih, rgba))) = icon_entry {
                    ui.image(ik, *iw, *ih, rgba, content_x + 10.0, y + 9.0, 44.0, 44.0)
                } else {
                    false
                };
                if !drawn_img {
                    ui.rounded(
                        content_x + 10.0,
                        y + 9.0,
                        44.0,
                        44.0,
                        12.0,
                        if item.enabled {
                            color::with_alpha(my3_accent(), 0.20)
                        } else {
                            color::with_alpha(my3_text(), 0.07)
                        },
                    );
                    ui.icon(
                        kind_icon,
                        content_x + 21.0,
                        y + 20.0,
                        22.0,
                        if item.enabled {
                            my3_accent()
                        } else {
                            my3_muted()
                        },
                    );
                }

                // Status badge pill ("ACTIVE" vs "OFF")
                let status_str = if item.enabled { "ACTIVE" } else { "OFF" };
                let status_w = if item.enabled { 58.0 } else { 40.0 };
                let text_x = content_x + 64.0;
                let max_title_w = (content_w - 280.0 - status_w).max(60.0);
                let fitted_title = ui.fit_text(Face::SemiBold, 14.5, &item.title, max_title_w);
                let title_w = ui.text(
                    Face::SemiBold,
                    14.5,
                    text_x,
                    y + 9.0,
                    my3_text(),
                    &fitted_title,
                );
                let badge_x = text_x + title_w + 8.0;
                ui.chip([badge_x, y + 11.0, status_w, 18.0], status_str, item.enabled);

                ui.text_clipped(
                    Face::Regular,
                    11.5,
                    text_x,
                    y + 34.0,
                    (content_w - 270.0).max(70.0),
                    my3_muted(),
                    &item.subtitle,
                );

                // Enable/Disable M3 switch + Export & Delete buttons
                let switch_t = self.anim.step_switch(&format!("local_{}", item.file), item.enabled, 0.016);
                ui.m3_switch_animated(toggle_r[0] + 2.0, y + 17.0, switch_t);
                if let Some(c) = ui.clip_rect(toggle_r) {
                    self.targets.push((c, Action::ToggleLocal(orig_idx)));
                }
                button(
                    ui,
                    &mut self.targets,
                    export_r,
                    "Export",
                    Action::ExportLocal(orig_idx),
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    delete_r,
                    "Delete",
                    Action::DeleteLocal(orig_idx),
                    false,
                );
            }
            ui.set_clip(None);
            return;
        }

        // ---- Sub-View 2: Integrated Mini File Manager (`InstalledSubTab::FileManager`) ----
        // Row 1: Back, Forward, Up + Clickable Breadcrumb Trail + Import & New Folder CTAs
        let nav_y = 94.0 + slide_y;
        let nav_btn_w = 32.0;
        let has_back = !self.catalog.fm_back_stack.is_empty();
        let has_fwd = !self.catalog.fm_forward_stack.is_empty();
        let has_up = !self.catalog.fm_current_dir.is_empty();
        button(
            ui,
            &mut self.targets,
            [content_x, nav_y, nav_btn_w, 30.0],
            "←",
            Action::FmBack,
            has_back,
        );
        button(
            ui,
            &mut self.targets,
            [content_x + 36.0, nav_y, nav_btn_w, 30.0],
            "→",
            Action::FmForward,
            has_fwd,
        );
        button(
            ui,
            &mut self.targets,
            [content_x + 72.0, nav_y, nav_btn_w, 30.0],
            "↑",
            Action::FmUp,
            has_up,
        );

        let right_cta_w = if compact { 256.0 } else { 296.0 };
        let imp_btn_w = (right_cta_w - 8.0) * 0.26;
        let imp_fld_w = (right_cta_w - 8.0) * 0.46;
        let new_folder_w = right_cta_w - 8.0 - imp_btn_w - imp_fld_w;
        let btn1_x = content_x + content_w - right_cta_w;
        let btn2_x = btn1_x + imp_btn_w + 4.0;
        let btn3_x = btn2_x + imp_fld_w + 4.0;
        button(
            ui,
            &mut self.targets,
            [btn1_x, nav_y, imp_btn_w, 30.0],
            "Import",
            Action::FmImportHere,
            false,
        );
        button(
            ui,
            &mut self.targets,
            [btn2_x, nav_y, imp_fld_w, 30.0],
            "Import Folder",
            Action::FmImportFolderHere,
            true,
        );
        button(
            ui,
            &mut self.targets,
            [btn3_x, nav_y, new_folder_w, 30.0],
            "+ Folder",
            Action::FmOpenNewFolder,
            false,
        );

        // Clickable Breadcrumb Bar between Up button and Right CTAs
        let bc_x = content_x + 110.0;
        let bc_w = (content_x + content_w - right_cta_w - 8.0 - bc_x).max(60.0);
        ui.rounded(bc_x, nav_y, bc_w, 30.0, 10.0, my3_surface());
        ui.border(bc_x, nav_y, bc_w, 30.0, 10.0, my3_border());
        let mut cur_bx = bc_x + 6.0;
        let root_lbl = format!("P{}", self.catalog.config.profile + 1);
        let root_bw = (ui.measure(Face::SemiBold, 11.5, &root_lbl) + 12.0).min(bc_w - 10.0);
        let root_br = [cur_bx, nav_y + 4.0, root_bw, 22.0];
        ui.rounded(
            root_br[0],
            root_br[1],
            root_br[2],
            root_br[3],
            6.0,
            if self.catalog.fm_current_dir.is_empty() {
                my3_accent_soft()
            } else {
                my3_surface_high()
            },
        );
        ui.centered_fit(Face::SemiBold, 11.0, root_br, my3_accent(), &root_lbl);
        self.targets.push((root_br, Action::FmBreadcrumb(0)));
        cur_bx += root_bw + 4.0;

        if !self.catalog.fm_current_dir.is_empty() {
            let parts: Vec<&str> = self
                .catalog
                .fm_current_dir
                .split('/')
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, seg) in parts.iter().enumerate() {
                if cur_bx + 28.0 > bc_x + bc_w {
                    break;
                }
                ui.text(Face::Regular, 11.0, cur_bx, nav_y + 7.0, my3_muted(), "/");
                cur_bx += 8.0;
                let avail = (bc_x + bc_w - 6.0 - cur_bx).max(24.0);
                let fit_seg = ui.fit_text(Face::Medium, 11.0, seg, (avail - 10.0).max(16.0));
                let seg_w = (ui.measure(Face::Medium, 11.0, &fit_seg) + 10.0).min(avail);
                let seg_r = [cur_bx, nav_y + 4.0, seg_w, 22.0];
                let is_last = idx + 1 == parts.len();
                ui.rounded(
                    seg_r[0],
                    seg_r[1],
                    seg_r[2],
                    seg_r[3],
                    6.0,
                    if is_last {
                        my3_accent_soft()
                    } else {
                        my3_surface_high()
                    },
                );
                ui.centered_fit(
                    Face::Medium,
                    11.0,
                    seg_r,
                    if is_last { my3_text() } else { my3_muted() },
                    &fit_seg,
                );
                self.targets.push((seg_r, Action::FmBreadcrumb(idx + 1)));
                cur_bx += seg_w + 4.0;
            }
        }

        // Row 2: Quick Root Folder Pills (Root, Worlds, Mods, Packs, Shaders, Controls, Shots, Reports)
        let root_y = 128.0 + slide_y;
        let root_dirs = crate::document_store::FM_ROOT_DIRS;
        let r_gap = 4.0;
        let r_w = ((content_w - r_gap * (root_dirs.len() as f32 - 1.0)) / root_dirs.len() as f32)
            .max(38.0);
        for (i, (rel, label)) in root_dirs.iter().enumerate() {
            let rx = content_x + i as f32 * (r_w + r_gap);
            let active = self.catalog.fm_current_dir == *rel
                || (!rel.is_empty()
                    && self
                        .catalog
                        .fm_current_dir
                        .strip_prefix(*rel)
                        .is_some_and(|rest| rest.starts_with('/')));
            button(
                ui,
                &mut self.targets,
                [rx, root_y, r_w, 26.0],
                label,
                Action::FmNavigateRoot(rel),
                active,
            );
        }

        // Row 3: Multi-Select & Clipboard Action Toolbar
        let tool_y = 158.0 + slide_y;
        let sel_count = self.catalog.fm_selected.len();
        let clip_count = self
            .catalog
            .fm_clipboard
            .as_ref()
            .map_or(0, |(v, _)| v.len());
        let paste_label = if clip_count > 0 {
            format!("Paste ({clip_count})")
        } else {
            "Paste".into()
        };
        let del_label = if sel_count > 0 {
            format!("Delete ({sel_count})")
        } else {
            "Delete".into()
        };
        let has_dir_sel = self.catalog.fm_selected.iter().any(|rel| {
            self.catalog
                .fm_entries
                .iter()
                .any(|e| e.is_dir && &e.rel_path == rel)
        });
        let export_lbl = if has_dir_sel {
            "Export Folder".to_string()
        } else {
            "Export".to_string()
        };
        let tools: [(&str, Action, bool); 8] = [
            ("All", Action::FmSelectAll, false),
            ("Clear", Action::FmClearSelection, false),
            ("Copy", Action::FmCopy, sel_count > 0),
            ("Cut", Action::FmCut, sel_count > 0),
            (&paste_label, Action::FmPaste, clip_count > 0),
            ("Rename", Action::FmOpenRenameSelected, sel_count == 1),
            (&export_lbl, Action::FmExportSelected, sel_count > 0),
            (&del_label, Action::FmRequestDeleteSelected, sel_count > 0),
        ];
        let t_gap = 4.0;
        let t_w = ((content_w - t_gap * (tools.len() as f32 - 1.0)) / tools.len() as f32).max(38.0);
        for (i, (lbl, act, hi)) in tools.into_iter().enumerate() {
            let tx = content_x + i as f32 * (t_w + t_gap);
            button(ui, &mut self.targets, [tx, tool_y, t_w, 26.0], lbl, act, hi);
        }

        // Scrollable File & Directory Rows
        let top = 190.0 + slide_y;
        let bottom = h - 42.0;
        if self.catalog.fm_entries.is_empty() {
            self.list_view = None;
            let empty_h = (bottom - top - 8.0).clamp(96.0, 152.0);
            ui.rounded(content_x, top, content_w, empty_h, 16.0, my3_surface());
            ui.border(content_x, top, content_w, empty_h, 16.0, my3_border());
            ui.icon(
                Icon::Folder,
                content_x + 20.0,
                top + 20.0,
                24.0,
                my3_accent(),
            );
            ui.text(
                Face::SemiBold,
                15.0,
                content_x + 54.0,
                top + 18.0,
                my3_text(),
                "This folder is empty",
            );
            ui.hint_line(
                content_x + 54.0,
                top + 40.0,
                (content_w - 72.0).max(80.0),
                "Use Import to copy files from Android storage, + Folder to create a directory, or Paste from clipboard.",
                my3_muted(),
            );
            return;
        }

        let row_h = 52.0;
        let total_h = self.catalog.fm_entries.len() as f32 * row_h;
        let max_scroll = (total_h - (bottom - top)).max(0.0);
        self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
        self.list_view = Some([top, bottom, max_scroll]);

        ui.set_clip(Some([
            content_x - 2.0,
            top,
            content_w + 4.0,
            (bottom - top).max(1.0),
        ]));
        let entries_snapshot = self.catalog.fm_entries.clone();
        for (idx, entry) in entries_snapshot.iter().enumerate() {
            let y = top + idx as f32 * row_h - self.catalog.scroll;
            let card_h = 46.0;
            let selected = self.catalog.fm_selected.contains(&entry.rel_path);
            let check_r = [content_x + 6.0, y + 7.0, 32.0, 32.0];
            let actions_w = if compact { 256.0 } else { 304.0 };
            let open_r = [
                content_x + 40.0,
                y,
                (content_w - 44.0 - actions_w).max(60.0),
                card_h,
            ];
            let btn_w = (actions_w - 12.0) / 4.0;
            let exp_r = [content_x + content_w - actions_w, y + 8.0, btn_w, 30.0];
            let info_r = [exp_r[0] + btn_w + 4.0, y + 8.0, btn_w, 30.0];
            let ren_r = [info_r[0] + btn_w + 4.0, y + 8.0, btn_w, 30.0];
            let del_r = [ren_r[0] + btn_w + 4.0, y + 8.0, btn_w, 30.0];

            self.list_targets.push((open_r, Action::FmOpenEntry(idx)));
            self.list_targets
                .push((check_r, Action::FmToggleSelect(idx)));
            self.list_targets.push((exp_r, Action::FmExportSingle(idx)));
            self.list_targets.push((info_r, Action::FmOpenDetails(idx)));
            self.list_targets.push((ren_r, Action::FmOpenRename(idx)));
            self.list_targets
                .push((del_r, Action::FmRequestDeleteSingle(idx)));

            if y + card_h < top || y > bottom {
                continue;
            }
            ui.rounded(
                content_x,
                y,
                content_w,
                card_h,
                12.0,
                if selected {
                    my3_nav_active()
                } else {
                    my3_card_bg()
                },
            );
            ui.border(
                content_x,
                y,
                content_w,
                card_h,
                12.0,
                if selected {
                    my3_accent()
                } else {
                    my3_card_border()
                },
            );

            ui.m3_checkbox(content_x + 11.0, y + 13.0, 20.0, selected, "");
            if let Some(c) = ui.clip_rect(check_r) {
                self.targets.push((c, Action::FmToggleSelect(idx)));
            }

            let entry_icon = if entry.is_dir {
                Icon::Folder
            } else if entry.name.ends_with(".hmod")
                || entry.name.ends_with(".hnmod")
                || entry.name.ends_with(".jar")
                || entry.name.ends_with(".mod.json")
            {
                Icon::Mods
            } else if entry.name.ends_with(".hshader") {
                Icon::Shaders
            } else if entry.name.ends_with(".zip") {
                Icon::Packs
            } else {
                Icon::FileText
            };
            ui.rounded(
                content_x + 38.0,
                y + 7.0,
                32.0,
                32.0,
                9.0,
                if entry.is_dir {
                    my3_accent_soft()
                } else {
                    my3_surface_high()
                },
            );
            ui.icon(
                entry_icon,
                content_x + 46.0,
                y + 15.0,
                16.0,
                if entry.is_dir {
                    my3_accent()
                } else {
                    my3_text()
                },
            );

            let tx = content_x + 78.0;
            let max_tw = (content_w - 86.0 - actions_w).max(50.0);
            ui.text_clipped(
                Face::SemiBold,
                13.5,
                tx,
                y + 5.0,
                max_tw,
                my3_text(),
                &entry.name,
            );
            let meta_line = if entry.is_dir {
                format!("Folder  •  {} item(s)  •  Tap to open", entry.size_bytes)
            } else {
                format!(
                    "{}  •  {}  •  {}",
                    entry.kind_label,
                    crate::catalog::format_file_size(entry.size_bytes),
                    crate::document_store::format_timestamp_utc(entry.modified_secs)
                )
            };
            ui.text_clipped(
                Face::Regular,
                10.5,
                tx,
                y + 24.0,
                max_tw,
                my3_muted(),
                &meta_line,
            );
            if let Some(c) = ui.clip_rect(open_r) {
                self.targets.push((c, Action::FmOpenEntry(idx)));
            }

            button(
                ui,
                &mut self.targets,
                exp_r,
                "Export",
                Action::FmExportSingle(idx),
                false,
            );
            button(
                ui,
                &mut self.targets,
                info_r,
                "Details",
                Action::FmOpenDetails(idx),
                false,
            );
            button(
                ui,
                &mut self.targets,
                ren_r,
                "Rename",
                Action::FmOpenRename(idx),
                false,
            );
            button(
                ui,
                &mut self.targets,
                del_r,
                "Delete",
                Action::FmRequestDeleteSingle(idx),
                false,
            );
        }
        ui.set_clip(None);
    }

    /// The page the new stage replaced. It stays as the reference for what the stage must keep
    /// doing (search, tabs, paging, downloads); nothing draws it now, so it is allowed to sit
    /// unused until the two have been compared side by side and it can be deleted.
    #[allow(dead_code)]
    fn draw_music_fullscreen(
        &mut self,
        ui: &mut Ui,
        w: f32,
        full_h: f32,
        ime_top_dp: Option<f32>,
    ) {
        use horizon_client::internet_music::{
            self, format_bytes, format_duration, format_ms, MusicSort,
        };

        if !self.catalog.music_fetched_initial
            && !self.catalog.music_searching
            && self.catalog.music_results.is_empty()
        {
            self.catalog.search_music(&self.home);
        }

        let snap = internet_music::snapshot();
        let playlists = internet_music::playlists();
        let downloads = internet_music::active_downloads();
        let active_dl_count = downloads.iter().filter(|d| !d.done).count();
        let vanilla_off = internet_music::is_vanilla_music_disabled();

        let pad = 16.0;
        let inner_w = (w - pad * 2.0).max(240.0);

        // Fullscreen Material You 3 panel backdrop
        ui.rounded(8.0, 8.0, w - 16.0, full_h - 16.0, 20.0, my3_surface());
        ui.stroke_rounded(8.0, 8.0, w - 16.0, full_h - 16.0, 20.0, 1.0, my3_border());

        // Top Header Bar
        button(
            ui,
            &mut self.targets,
            [pad + 4.0, 16.0, 76.0, 32.0],
            "Back",
            Action::CloseMusic,
            false,
        );
        ui.rounded(pad + 88.0, 18.0, 28.0, 28.0, 8.0, my3_accent_soft());
        ui.icon(Icon::Music, pad + 94.0, 24.0, 16.0, my3_accent());
        ui.text(Face::SemiBold, 17.5, pad + 124.0, 16.0, my3_text(), "Musics");

        let status_line = if self.catalog.music_status.is_empty() {
            "Stream & download songs"
        } else {
            &self.catalog.music_status
        };
        let status_fit = ui.fit_text(Face::Regular, 10.5, status_line, (inner_w - 540.0).max(60.0));
        if inner_w >= 640.0 {
            ui.text(
                Face::Regular,
                10.5,
                pad + 124.0,
                36.0,
                my3_muted(),
                &status_fit,
            );
        }

        // Top-right Mode Tabs (Discover | Playlists), Downloads, & Vanilla Music Toggle
        let vanilla_lbl = if vanilla_off {
            "MC Music: Off"
        } else {
            "MC Music: On"
        };
        let dl_lbl = if active_dl_count > 0 {
            format!("Downloads ({active_dl_count})")
        } else if !downloads.is_empty() {
            format!("Downloads ({})", downloads.len())
        } else {
            "Downloads".to_owned()
        };
        let vanilla_w = 104.0;
        let dl_w = 106.0;
        let tab_w = 88.0;
        let right_block_w = vanilla_w + dl_w + tab_w * 2.0 + 18.0;
        let tabs_x = (w - pad - right_block_w - 4.0).max(pad + 195.0);
        button(
            ui,
            &mut self.targets,
            [tabs_x, 16.0, tab_w, 32.0],
            "Discover",
            Action::MusicTab(false),
            !self.catalog.music_tab_playlists,
        );
        button(
            ui,
            &mut self.targets,
            [tabs_x + tab_w + 6.0, 16.0, tab_w, 32.0],
            "Playlists",
            Action::MusicTab(true),
            self.catalog.music_tab_playlists,
        );
        button(
            ui,
            &mut self.targets,
            [tabs_x + tab_w * 2.0 + 12.0, 16.0, dl_w, 32.0],
            &dl_lbl,
            Action::MusicOpenDownloads,
            active_dl_count > 0,
        );
        button(
            ui,
            &mut self.targets,
            [tabs_x + tab_w * 2.0 + dl_w + 18.0, 16.0, vanilla_w, 32.0],
            vanilla_lbl,
            Action::MusicToggleDisableVanilla,
            vanilla_off,
        );

        let player_bar_h = 64.0;
        let player_y = full_h - player_bar_h - 12.0;

        if !self.catalog.music_tab_playlists {
            // Search Row + Sort By Button
            let search_y = 58.0;
            let sort_btn_w = 128.0;
            let search_btn_w = 92.0;
            let field_w = (inner_w - search_btn_w - sort_btn_w - 24.0).max(120.0);
            let field_rect = ui.text_field(
                pad + 4.0,
                search_y,
                field_w,
                36.0,
                "",
                &self.catalog.music_query,
                "Search songs, artists, or paste https:// audio URL...",
                self.catalog.editing == Some("music_query"),
            );
            self.targets.push((field_rect, Action::Field("music_query")));
            button(
                ui,
                &mut self.targets,
                [pad + 4.0 + field_w + 8.0, search_y, search_btn_w, 36.0],
                if self.catalog.music_searching {
                    "Searching..."
                } else {
                    "Search"
                },
                Action::MusicSearch,
                true,
            );
            let sort_lbl = format!("Sort: {}", self.catalog.music_sort.label());
            button(
                ui,
                &mut self.targets,
                [pad + 4.0 + field_w + search_btn_w + 16.0, search_y, sort_btn_w, 36.0],
                &sort_lbl,
                Action::MusicOpenSort,
                false,
            );

            // Quick Genre / Trending Chips (independent from search query text)
            let chip_y = 102.0;
            let chips = ["Trending", "Lo-Fi", "Chill", "Synthwave", "Electronic", "Ambient"];
            let chip_gap = 6.0;
            let chip_w = ((inner_w - 8.0 - chip_gap * (chips.len() as f32 - 1.0)) / chips.len() as f32)
                .clamp(68.0, 112.0);
            for (ci, chip) in chips.iter().enumerate() {
                let cx = pad + 4.0 + ci as f32 * (chip_w + chip_gap);
                if cx + chip_w > w - pad {
                    break;
                }
                let active = if *chip == "Trending" {
                    self.catalog.music_genre.is_none()
                } else {
                    self.catalog
                        .music_genre
                        .as_deref()
                        .is_some_and(|g| g.eq_ignore_ascii_case(chip))
                };
                button(
                    ui,
                    &mut self.targets,
                    [cx, chip_y, chip_w, 28.0],
                    chip,
                    Action::MusicSelectGenre(chip),
                    active,
                );
            }

            // Song Results List + Bottom-Middle Pagination Bar
            let pager_h = 34.0;
            let pager_y = player_y - pager_h - 6.0;
            let top = 138.0;
            let bottom = (pager_y - 6.0).max(top + 60.0);
            let row_h = 68.0;
            let total_h = self.catalog.music_results.len() as f32 * row_h;
            let max_scroll = (total_h - (bottom - top)).max(0.0);
            self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
            self.list_view = Some([top, bottom, max_scroll]);

            ui.set_clip(Some([pad, top, inner_w, (bottom - top).max(1.0)]));
            if self.catalog.music_results.is_empty() {
                let msg = if self.catalog.music_searching {
                    "Searching internet music..."
                } else {
                    "Search for a song above or tap a genre chip to browse music."
                };
                ui.text(Face::Regular, 13.0, pad + 12.0, top + 20.0, my3_muted(), msg);
            }
            for (idx, track) in self.catalog.music_results.iter().enumerate() {
                let y = top + idx as f32 * row_h - self.catalog.scroll;
                if y + 60.0 < top || y > bottom {
                    continue;
                }
                let row_x = pad + 4.0;
                let row_w = (inner_w - 16.0).max(200.0);
                let is_playing_this = snap.has_track() && snap.current_url == track.stream_url;
                let is_downloaded = internet_music::is_track_downloaded(track);
                let is_downloading = downloads.iter().any(|d| d.id == track.id && !d.done);
                ui.rounded(
                    row_x,
                    y,
                    row_w,
                    60.0,
                    14.0,
                    if is_playing_this {
                        my3_accent_soft()
                    } else {
                        my3_card_bg()
                    },
                );
                ui.border(
                    row_x,
                    y,
                    row_w,
                    60.0,
                    14.0,
                    if is_playing_this {
                        my3_accent()
                    } else {
                        my3_card_border()
                    },
                );

                // Song cover icon
                let drawn = if let Some((iw, ih, rgba)) = self.catalog.music_icons.get(&track.id) {
                    ui.image(&track.id, *iw, *ih, rgba, row_x + 8.0, y + 8.0, 44.0, 44.0)
                } else {
                    false
                };
                if !drawn {
                    ui.rounded(row_x + 8.0, y + 8.0, 44.0, 44.0, 10.0, my3_accent_soft());
                    ui.icon(Icon::Music, row_x + 19.0, y + 19.0, 22.0, my3_accent());
                }

                // "+" Save-to-Playlist button directly beside the song logo/icon
                let plus_rect = [row_x + 58.0, y + 13.0, 34.0, 34.0];
                ui.rounded(
                    plus_rect[0],
                    plus_rect[1],
                    plus_rect[2],
                    plus_rect[3],
                    10.0,
                    my3_surface(),
                );
                ui.border(
                    plus_rect[0],
                    plus_rect[1],
                    plus_rect[2],
                    plus_rect[3],
                    10.0,
                    my3_border(),
                );
                ui.icon(
                    Icon::Plus,
                    plus_rect[0] + 9.0,
                    plus_rect[1] + 9.0,
                    16.0,
                    my3_text(),
                );
                self.list_targets
                    .push((plus_rect, Action::MusicOpenSaveResult(idx)));
                if let Some(c) = ui.clip_rect(plus_rect) {
                    self.targets.push((c, Action::MusicOpenSaveResult(idx)));
                }

                // Download song button right beside "+"
                let dl_rect = [row_x + 96.0, y + 13.0, 34.0, 34.0];
                ui.rounded(
                    dl_rect[0],
                    dl_rect[1],
                    dl_rect[2],
                    dl_rect[3],
                    10.0,
                    if is_downloaded || is_downloading {
                        my3_accent_soft()
                    } else {
                        my3_surface()
                    },
                );
                ui.border(
                    dl_rect[0],
                    dl_rect[1],
                    dl_rect[2],
                    dl_rect[3],
                    10.0,
                    if is_downloaded || is_downloading {
                        my3_accent()
                    } else {
                        my3_border()
                    },
                );
                ui.icon(
                    if is_downloaded {
                        Icon::Check
                    } else {
                        Icon::Download
                    },
                    dl_rect[0] + 9.0,
                    dl_rect[1] + 9.0,
                    16.0,
                    if is_downloaded || is_downloading {
                        my3_accent()
                    } else {
                        my3_text()
                    },
                );
                self.list_targets
                    .push((dl_rect, Action::MusicDownloadResult(idx)));
                if let Some(c) = ui.clip_rect(dl_rect) {
                    self.targets.push((c, Action::MusicDownloadResult(idx)));
                }

                // Play button on right + duration badge
                let play_rect = [row_x + row_w - 94.0, y + 12.0, 84.0, 36.0];
                let dur_str = if track.duration_secs > 0 {
                    format_duration(track.duration_secs)
                } else {
                    "Stream".to_owned()
                };
                let dur_w = 52.0;
                let dur_x = play_rect[0] - dur_w - 8.0;
                ui.rounded(dur_x, y + 17.0, dur_w, 26.0, 8.0, my3_surface());
                ui.centered_fit(
                    Face::Medium,
                    11.0,
                    [dur_x, y + 17.0, dur_w, 26.0],
                    my3_muted(),
                    &dur_str,
                );

                let text_x = row_x + 138.0;
                let text_max = (dur_x - text_x - 8.0).max(80.0);
                let title_fit = ui.fit_text(Face::SemiBold, 14.5, &track.title, text_max);
                let sub = if is_downloading {
                    format!("{} • Downloading...", track.artist)
                } else if is_downloaded {
                    format!("{} • Downloaded", track.artist)
                } else {
                    format!("{} • {}", track.artist, track.source)
                };
                let sub_fit = ui.fit_text(Face::Regular, 12.0, &sub, text_max);
                ui.text(Face::SemiBold, 14.5, text_x, y + 10.0, my3_text(), &title_fit);
                ui.text(Face::Regular, 12.0, text_x, y + 31.0, my3_muted(), &sub_fit);

                let card_tap = [text_x, y, (dur_x + dur_w - text_x).max(40.0), 60.0];
                self.list_targets
                    .push((card_tap, Action::MusicPlayResult(idx)));
                if let Some(c) = ui.clip_rect(card_tap) {
                    self.targets.push((c, Action::MusicPlayResult(idx)));
                }
                self.list_targets
                    .push((play_rect, Action::MusicPlayResult(idx)));
                if let Some(c) = ui.clip_rect(play_rect) {
                    let lbl = if is_playing_this && snap.playing {
                        "Playing"
                    } else {
                        "Play"
                    };
                    button(
                        ui,
                        &mut self.targets,
                        play_rect,
                        lbl,
                        Action::MusicPlayResult(idx),
                        is_playing_this,
                    );
                    let _ = c;
                }
            }
            ui.set_clip(None);

            // Bottom-middle Search Pagination (Previous | Page N | Next)
            let prev_w = 104.0;
            let page_w = 90.0;
            let next_w = 104.0;
            let pager_total = prev_w + page_w + next_w + 16.0;
            let pager_x = (w - pager_total) * 0.5;
            if self.catalog.music_page > 0 {
                button(
                    ui,
                    &mut self.targets,
                    [pager_x, pager_y, prev_w, 30.0],
                    "Previous",
                    Action::MusicPrevPage,
                    false,
                );
            } else {
                ui.rounded(pager_x, pager_y, prev_w, 30.0, 10.0, my3_card_bg());
                ui.centered_fit(
                    Face::Medium,
                    11.5,
                    [pager_x, pager_y, prev_w, 30.0],
                    my3_muted(),
                    "Previous",
                );
            }
            ui.rounded(pager_x + prev_w + 8.0, pager_y, page_w, 30.0, 10.0, my3_surface());
            ui.border(pager_x + prev_w + 8.0, pager_y, page_w, 30.0, 10.0, my3_border());
            ui.centered_fit(
                Face::SemiBold,
                11.5,
                [pager_x + prev_w + 8.0, pager_y, page_w, 30.0],
                my3_text(),
                &format!("Page {}", self.catalog.music_page + 1),
            );
            if self.catalog.music_has_next {
                button(
                    ui,
                    &mut self.targets,
                    [pager_x + prev_w + page_w + 16.0, pager_y, next_w, 30.0],
                    "Next",
                    Action::MusicNextPage,
                    true,
                );
            } else {
                ui.rounded(
                    pager_x + prev_w + page_w + 16.0,
                    pager_y,
                    next_w,
                    30.0,
                    10.0,
                    my3_card_bg(),
                );
                ui.centered_fit(
                    Face::Medium,
                    11.5,
                    [pager_x + prev_w + page_w + 16.0, pager_y, next_w, 30.0],
                    my3_muted(),
                    "Next",
                );
            }
        } else {
            // Playlists View (includes Downloaded & Exported Music's offline playlists)
            let selected_name = self
                .catalog
                .music_selected_playlist
                .clone()
                .filter(|n| playlists.iter().any(|p| p.name == *n))
                .or_else(|| playlists.first().map(|p| p.name.clone()))
                .unwrap_or_else(|| "Favorites".to_owned());
            let is_virtual = internet_music::is_virtual_playlist(&selected_name);

            // Create New Playlist Row
            let new_y = 58.0;
            let create_w = 132.0;
            let field_w = (inner_w - create_w - 16.0).max(120.0);
            let np_rect = ui.text_field(
                pad + 4.0,
                new_y,
                field_w,
                34.0,
                "",
                &self.catalog.music_new_playlist_name,
                "New playlist name...",
                self.catalog.editing == Some("music_new_playlist"),
            );
            self.targets
                .push((np_rect, Action::Field("music_new_playlist")));
            button(
                ui,
                &mut self.targets,
                [pad + 4.0 + field_w + 8.0, new_y, create_w, 34.0],
                "+ Create Playlist",
                Action::MusicCreatePlaylist,
                true,
            );

            // Wrapping Playlist Selector Chips so Downloaded & Exported Music's are always visible
            let mut px = pad + 4.0;
            let mut py = 100.0;
            let chips_right = w - pad - (if is_virtual { 112.0 } else { 190.0 });
            for (pi, pl) in playlists.iter().enumerate() {
                let chip_lbl = format!("{} ({})", pl.name, pl.tracks.len());
                let cw = (chip_lbl.len() as f32 * 7.2 + 22.0).clamp(96.0, 200.0);
                if px + cw > chips_right && px > pad + 4.0 {
                    px = pad + 4.0;
                    py += 34.0;
                }
                let active = pl.name == selected_name;
                button(
                    ui,
                    &mut self.targets,
                    [px, py, cw, 28.0],
                    &chip_lbl,
                    Action::MusicSelectPlaylist(pi),
                    active,
                );
                px += cw + 6.0;
            }
            button(
                ui,
                &mut self.targets,
                [
                    w - pad - (if is_virtual { 106.0 } else { 184.0 }),
                    100.0,
                    102.0,
                    30.0,
                ],
                "Play All",
                Action::MusicPlaySelectedPlaylist,
                true,
            );
            if !is_virtual {
                button(
                    ui,
                    &mut self.targets,
                    [w - pad - 76.0, 100.0, 72.0, 30.0],
                    "Delete",
                    Action::MusicDeleteSelectedPlaylist,
                    false,
                );
            }

            let tracks = playlists
                .iter()
                .find(|p| p.name == selected_name)
                .map(|p| p.tracks.clone())
                .unwrap_or_default();

            let top = (py + 36.0).max(138.0);
            let bottom = (player_y - 8.0).max(top + 60.0);
            let row_h = 68.0;
            let total_h = tracks.len() as f32 * row_h;
            let max_scroll = (total_h - (bottom - top)).max(0.0);
            self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
            self.list_view = Some([top, bottom, max_scroll]);

            ui.set_clip(Some([pad, top, inner_w, (bottom - top).max(1.0)]));
            if tracks.is_empty() {
                let empty_msg = if selected_name == internet_music::DOWNLOADED_PLAYLIST_NAME {
                    "No downloaded songs yet. Tap the Download icon beside any song in Discover."
                } else if selected_name == internet_music::EXPORTED_PLAYLIST_NAME {
                    "Put .mp3 / .ogg / .m4a / .wav / .flac files in the musics folder (File Manager -> Musics) to play offline!"
                } else {
                    "This playlist is empty. Go to Discover and tap + next to any song to add it!"
                };
                ui.text(Face::Regular, 12.5, pad + 12.0, top + 20.0, my3_muted(), empty_msg);
            }
            for (idx, track) in tracks.iter().enumerate() {
                let y = top + idx as f32 * row_h - self.catalog.scroll;
                if y + 60.0 < top || y > bottom {
                    continue;
                }
                let row_x = pad + 4.0;
                let row_w = (inner_w - 16.0).max(200.0);
                let is_playing_this = snap.has_track() && snap.current_url == track.stream_url;
                ui.rounded(
                    row_x,
                    y,
                    row_w,
                    60.0,
                    14.0,
                    if is_playing_this {
                        my3_accent_soft()
                    } else {
                        my3_card_bg()
                    },
                );
                ui.border(row_x, y, row_w, 60.0, 14.0, my3_card_border());

                let drawn = if let Some((iw, ih, rgba)) = self.catalog.music_icons.get(&track.id) {
                    ui.image(&track.id, *iw, *ih, rgba, row_x + 8.0, y + 8.0, 44.0, 44.0)
                } else {
                    false
                };
                if !drawn {
                    ui.rounded(row_x + 8.0, y + 8.0, 44.0, 44.0, 10.0, my3_accent_soft());
                    ui.icon(Icon::Music, row_x + 19.0, y + 19.0, 22.0, my3_accent());
                }

                let plus_rect = [row_x + 58.0, y + 13.0, 34.0, 34.0];
                ui.rounded(
                    plus_rect[0],
                    plus_rect[1],
                    plus_rect[2],
                    plus_rect[3],
                    10.0,
                    my3_surface(),
                );
                ui.border(
                    plus_rect[0],
                    plus_rect[1],
                    plus_rect[2],
                    plus_rect[3],
                    10.0,
                    my3_border(),
                );
                ui.icon(
                    Icon::Plus,
                    plus_rect[0] + 9.0,
                    plus_rect[1] + 9.0,
                    16.0,
                    my3_text(),
                );
                self.list_targets
                    .push((plus_rect, Action::MusicOpenSavePlaylistTrack(idx)));
                if let Some(_c) = ui.clip_rect(plus_rect) {
                    self.targets
                        .push((plus_rect, Action::MusicOpenSavePlaylistTrack(idx)));
                }

                let rem_rect = [row_x + row_w - 78.0, y + 13.0, 68.0, 34.0];
                let play_rect = [rem_rect[0] - 82.0, y + 13.0, 74.0, 34.0];
                let dur_str = if track.duration_secs > 0 {
                    format_duration(track.duration_secs)
                } else if !track.stream_url.starts_with("https://") {
                    "Offline".to_owned()
                } else {
                    "Stream".to_owned()
                };
                let dur_x = play_rect[0] - 58.0;
                ui.rounded(dur_x, y + 17.0, 50.0, 26.0, 8.0, my3_surface());
                ui.centered_fit(
                    Face::Medium,
                    11.0,
                    [dur_x, y + 17.0, 50.0, 26.0],
                    my3_muted(),
                    &dur_str,
                );

                let text_x = row_x + 100.0;
                let text_max = (dur_x - text_x - 8.0).max(80.0);
                let title_fit = ui.fit_text(Face::SemiBold, 14.5, &track.title, text_max);
                let sub_fit = ui.fit_text(Face::Regular, 12.0, &track.artist, text_max);
                ui.text(Face::SemiBold, 14.5, text_x, y + 10.0, my3_text(), &title_fit);
                ui.text(Face::Regular, 12.0, text_x, y + 31.0, my3_muted(), &sub_fit);

                if ui.clip_rect(play_rect).is_some() {
                    button(
                        ui,
                        &mut self.targets,
                        play_rect,
                        if is_playing_this && snap.playing {
                            "Playing"
                        } else {
                            "Play"
                        },
                        Action::MusicPlayPlaylistTrack(idx),
                        is_playing_this,
                    );
                }
                if ui.clip_rect(rem_rect).is_some() {
                    button(
                        ui,
                        &mut self.targets,
                        rem_rect,
                        if is_virtual { "Delete" } else { "Remove" },
                        Action::MusicRemoveTrackFromPlaylist(idx),
                        false,
                    );
                }
            }
            ui.set_clip(None);
        }

        // Bottom Now-Playing Player Bar
        ui.rounded(pad + 4.0, player_y, inner_w - 8.0, player_bar_h, 16.0, my3_card_bg());
        ui.border(pad + 4.0, player_y, inner_w - 8.0, player_bar_h, 16.0, my3_accent());

        let info_x = pad + 16.0;
        let now_title = if snap.has_track() {
            snap.current_title.as_str()
        } else {
            "No song playing"
        };
        let now_sub = if snap.has_track() {
            if !snap.status.is_empty() {
                snap.status.clone()
            } else if snap.buffering {
                "Buffering audio stream...".to_owned()
            } else if !snap.active_playlist.is_empty() {
                format!("{} • Playlist: {}", snap.current_artist, snap.active_playlist)
            } else {
                snap.current_artist.clone()
            }
        } else {
            "Tap any song above to start listening".to_owned()
        };
        let controls_w = 398.0;
        let info_max = (inner_w - controls_w - 28.0).max(90.0);
        let nt_fit = ui.fit_text(Face::SemiBold, 13.5, now_title, info_max);
        let ns_fit = ui.fit_text(Face::Regular, 11.0, &now_sub, info_max);
        ui.text(Face::SemiBold, 13.5, info_x, player_y + 8.0, my3_text(), &nt_fit);
        ui.text(Face::Regular, 11.0, info_x, player_y + 27.0, my3_muted(), &ns_fit);

        // Interactive Seek Bar inside Now-Playing Bar
        let seek_x = info_x;
        let seek_w = (info_max - 4.0).max(80.0);
        let seek_y = player_y + 46.0;
        let frac = if snap.duration_ms > 0 {
            (snap.position_ms as f32 / snap.duration_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        ui.rounded(seek_x, seek_y, seek_w, 6.0, 3.0, my3_surface());
        if frac > 0.0 {
            ui.rounded(seek_x, seek_y, (seek_w * frac).max(6.0), 6.0, 3.0, my3_accent());
        }
        for seg in 0..8 {
            let sw = seek_w / 8.0;
            let sx = seek_x + seg as f32 * sw;
            self.targets.push((
                [sx, seek_y - 6.0, sw, 18.0],
                Action::MusicSeekFrac((seg as f32 + 0.5) / 8.0),
            ));
        }

        // Transport + Volume Buttons on Right
        let ctrl_x = (w - pad - controls_w - 8.0).max(info_x + info_max + 8.0);
        let time_lbl = if snap.duration_ms > 0 {
            format!("{} / {}", format_ms(snap.position_ms), format_ms(snap.duration_ms))
        } else {
            format_ms(snap.position_ms)
        };
        ui.text(Face::Medium, 10.5, ctrl_x, player_y + 6.0, my3_muted(), &time_lbl);

        let by = player_y + 24.0;
        button(ui, &mut self.targets, [ctrl_x, by, 52.0, 32.0], "Prev", Action::MusicPrev, false);
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 56.0, by, 68.0, 32.0],
            if snap.playing { "Pause" } else { "Play" },
            Action::MusicTogglePause,
            true,
        );
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 128.0, by, 58.0, 32.0],
            "+10s",
            Action::MusicSeekBy(10_000),
            false,
        );
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 190.0, by, 52.0, 32.0],
            "Next",
            Action::MusicNext,
            false,
        );
        let vol_lbl = if snap.muted {
            "Muted".to_owned()
        } else {
            format!("Vol {}%", (snap.volume * 100.0).round() as i32)
        };
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 248.0, by, 72.0, 32.0],
            &vol_lbl,
            Action::MusicToggleMute,
            snap.muted,
        );
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 324.0, by, 32.0, 32.0],
            "-",
            Action::MusicStepVolume(-0.15),
            false,
        );
        button(
            ui,
            &mut self.targets,
            [ctrl_x + 360.0, by, 32.0, 32.0],
            "+",
            Action::MusicStepVolume(0.15),
            false,
        );
    }

    /// Modal dialogs for the Integrated Mini File Manager:
    /// - Mandatory Delete Confirmation (`FmModal::ConfirmDelete`)
    /// - Rename with `Ui::text_field` & path-traversal validation (`FmModal::Rename`)
    /// - Create New Folder with `Ui::text_field` (`FmModal::NewFolder`)
    /// - View File Details with metadata & read-only text preview (`FmModal::Details`)
    fn draw_fm_modal(&mut self, ui: &mut Ui, w: f32, h: f32, ime_top_dp: Option<f32>) {
        let Some(modal) = self.catalog.fm_modal.clone() else {
            return;
        };
        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;

        let modal_t = self.anim.modal_anim.clamp(0.2, 1.0);
        ui.rounded(
            0.0,
            0.0,
            w,
            h,
            0.0,
            horizon_client::hud::rgba(6, 5, 12, (185.0 * modal_t) as u8),
        );

        match modal {
            crate::catalog::FmModal::ConfirmDelete { paths } => {
                let mw = (w - 32.0).min(420.0);
                let mh = 190.0;
                let mx = (w - mw) * 0.5;
                let my = (h - mh) * 0.5;
                ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
                ui.border(mx, my, mw, mh, 12.0, my3_border());
                ui.icon(Icon::Trash, mx + 20.0, my + 20.0, 22.0, my3_accent());
                let title = if paths.len() == 1 {
                    "Delete selected item?".to_owned()
                } else {
                    format!("Delete {} selected items?", paths.len())
                };
                ui.text(
                    Face::SemiBold,
                    18.0,
                    mx + 50.0,
                    my + 18.0,
                    my3_text(),
                    &title,
                );
                let preview_names = paths.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
                ui.text_clipped(
                    Face::Medium,
                    12.5,
                    mx + 20.0,
                    my + 54.0,
                    mw - 40.0,
                    my3_accent(),
                    &preview_names,
                );
                ui.hint_line(
                    mx + 20.0,
                    my + 80.0,
                    mw - 40.0,
                    "This permanently deletes the selected file(s) from this profile and cannot be undone.",
                    my3_muted(),
                );
                let bw = (mw - 52.0) * 0.5;
                button(
                    ui,
                    &mut self.targets,
                    [mx + 20.0, my + mh - 54.0, bw, 38.0],
                    "Cancel",
                    Action::FmCloseModal,
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    [mx + 32.0 + bw, my + mh - 54.0, bw, 38.0],
                    "Confirm Delete",
                    Action::FmConfirmDelete,
                    true,
                );
            }
            crate::catalog::FmModal::Rename { target_rel } => {
                let mw = (w - 32.0).min(430.0);
                let mh = 196.0;
                let mx = (w - mw) * 0.5;
                let mut my = (h - mh) * 0.5;
                if let Some(ime_y) = ime_top_dp {
                    my = my.min((ime_y - mh - 8.0).max(6.0));
                }
                ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
                ui.border(mx, my, mw, mh, 12.0, my3_border());
                ui.text(
                    Face::SemiBold,
                    18.0,
                    mx + 20.0,
                    my + 16.0,
                    my3_text(),
                    "Rename File or Folder",
                );
                ui.hint_line(
                    mx + 20.0,
                    my + 42.0,
                    mw - 40.0,
                    &format!("Target: /{target_rel} (Slashes and '..' are rejected)"),
                    my3_muted(),
                );
                let field_r = ui.text_field(
                    mx + 20.0,
                    my + 68.0,
                    mw - 40.0,
                    48.0,
                    "NEW NAME",
                    &self.catalog.fm_input_text,
                    "Enter new filename",
                    self.catalog.editing == Some("fm_rename"),
                );
                self.targets.push((field_r, Action::Field("fm_rename")));
                let bw = (mw - 52.0) * 0.5;
                button(
                    ui,
                    &mut self.targets,
                    [mx + 20.0, my + mh - 52.0, bw, 38.0],
                    "Cancel",
                    Action::FmCloseModal,
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    [mx + 32.0 + bw, my + mh - 52.0, bw, 38.0],
                    "Save Name",
                    Action::FmSubmitRename,
                    true,
                );
            }
            crate::catalog::FmModal::NewFolder => {
                let mw = (w - 32.0).min(430.0);
                let mh = 196.0;
                let mx = (w - mw) * 0.5;
                let mut my = (h - mh) * 0.5;
                if let Some(ime_y) = ime_top_dp {
                    my = my.min((ime_y - mh - 8.0).max(6.0));
                }
                ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
                ui.border(mx, my, mw, mh, 12.0, my3_border());
                ui.text(
                    Face::SemiBold,
                    18.0,
                    mx + 20.0,
                    my + 16.0,
                    my3_text(),
                    "Create New Folder",
                );
                let loc = if self.catalog.fm_current_dir.is_empty() {
                    "/".to_owned()
                } else {
                    format!("/{}", self.catalog.fm_current_dir)
                };
                ui.hint_line(
                    mx + 20.0,
                    my + 42.0,
                    mw - 40.0,
                    &format!("Location: {loc}"),
                    my3_muted(),
                );
                let field_r = ui.text_field(
                    mx + 20.0,
                    my + 68.0,
                    mw - 40.0,
                    48.0,
                    "FOLDER NAME",
                    &self.catalog.fm_input_text,
                    "Enter folder name",
                    self.catalog.editing == Some("fm_new_folder"),
                );
                self.targets.push((field_r, Action::Field("fm_new_folder")));
                let bw = (mw - 52.0) * 0.5;
                button(
                    ui,
                    &mut self.targets,
                    [mx + 20.0, my + mh - 52.0, bw, 38.0],
                    "Cancel",
                    Action::FmCloseModal,
                    false,
                );
                button(
                    ui,
                    &mut self.targets,
                    [mx + 32.0 + bw, my + mh - 52.0, bw, 38.0],
                    "Create Folder",
                    Action::FmSubmitNewFolder,
                    true,
                );
            }
            crate::catalog::FmModal::Details(details) => {
                let mw = (w - 36.0).min(560.0);
                let mh = (h - 32.0).min(340.0);
                let mx = (w - mw) * 0.5;
                let my = (h - mh) * 0.5;
                ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
                ui.border(mx, my, mw, mh, 12.0, my3_border());
                ui.text_clipped(
                    Face::SemiBold,
                    17.5,
                    mx + 20.0,
                    my + 14.0,
                    mw - 80.0,
                    my3_text(),
                    &details.name,
                );
                let close_r = [mx + mw - 50.0, my + 12.0, 34.0, 34.0];
                icon_action_button(
                    ui,
                    &mut self.targets,
                    close_r,
                    my3_surface_high(),
                    Icon::Close,
                    Action::FmCloseModal,
                );

                let meta_summary = format!(
                    "Path: /{}  •  Kind: {}  •  Size: {} ({} bytes)  •  Modified: {}",
                    details.rel_path,
                    details.kind_label,
                    crate::catalog::format_file_size(details.size_bytes),
                    details.size_bytes,
                    details.modified_label
                );
                ui.hint_line(mx + 20.0, my + 40.0, mw - 40.0, &meta_summary, my3_accent());
                ui.rounded(mx + 18.0, my + 62.0, mw - 36.0, 1.0, 0.0, my3_border());

                let box_y = my + 70.0;
                let box_h = (mh - 126.0).max(60.0);
                ui.rounded(mx + 18.0, box_y, mw - 36.0, box_h, 12.0, my3_card_bg());
                ui.border(mx + 18.0, box_y, mw - 36.0, box_h, 12.0, my3_card_border());
                ui.set_clip(Some([mx + 22.0, box_y + 4.0, mw - 44.0, box_h - 8.0]));
                for (i, line) in details.preview_lines.iter().enumerate() {
                    let ly = box_y + 8.0 + i as f32 * 16.0;
                    if ly + 14.0 > box_y + box_h {
                        break;
                    }
                    ui.text_clipped(Face::Mono, 10.5, mx + 26.0, ly, mw - 52.0, my3_text(), line);
                }
                ui.set_clip(None);

                let btn_y = my + mh - 46.0;
                if let Some(entry_idx) = self
                    .catalog
                    .fm_entries
                    .iter()
                    .position(|e| e.rel_path == details.rel_path)
                {
                    let bw = (mw - 56.0) / 4.0;
                    button(
                        ui,
                        &mut self.targets,
                        [mx + 18.0, btn_y, bw, 34.0],
                        "Rename",
                        Action::FmOpenRename(entry_idx),
                        false,
                    );
                    button(
                        ui,
                        &mut self.targets,
                        [mx + 24.0 + bw, btn_y, bw, 34.0],
                        "Export",
                        Action::FmExportSingle(entry_idx),
                        false,
                    );
                    button(
                        ui,
                        &mut self.targets,
                        [mx + 30.0 + bw * 2.0, btn_y, bw, 34.0],
                        "Delete",
                        Action::FmRequestDeleteSingle(entry_idx),
                        false,
                    );
                    button(
                        ui,
                        &mut self.targets,
                        [mx + 36.0 + bw * 3.0, btn_y, bw, 34.0],
                        "Done",
                        Action::FmCloseModal,
                        true,
                    );
                } else {
                    button(
                        ui,
                        &mut self.targets,
                        [mx + mw - 128.0, btn_y, 110.0, 34.0],
                        "Close",
                        Action::FmCloseModal,
                        true,
                    );
                }
            }
        }
    }

    /// Full screen Material 3 view for update detection and automated installation.
    fn draw_update_fullscreen_ui(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let status = crate::updater::get_status();
        let (info, is_downloading, is_downloaded) = match &status {
            crate::updater::UpdateStatus::Available(info) => (Some(info.clone()), false, false),
            crate::updater::UpdateStatus::Downloading { .. } => {
                let info = self.catalog.update_info.clone().or_else(crate::updater::last_release_info);
                (info, true, false)
            }
            crate::updater::UpdateStatus::Downloaded { .. } => {
                let info = self.catalog.update_info.clone().or_else(crate::updater::last_release_info);
                (info, false, true)
            }
            crate::updater::UpdateStatus::Error(_) => {
                let info = self.catalog.update_info.clone().or_else(crate::updater::last_release_info);
                (info, false, false)
            }
            _ => (None, false, false),
        };

        if let Some(ref i) = info {
            self.catalog.update_info = Some(i.clone());
            if !self.catalog.update_ui_open
                && status != crate::updater::UpdateStatus::Dismissed
                && crate::updater::should_auto_prompt()
            {
                self.catalog.update_ui_open = true;
                crate::updater::mark_auto_prompt_shown();
            }
        }

        if !self.catalog.update_ui_open {
            return;
        }

        crate::updater::mark_auto_prompt_shown();

        let Some(info) = self.catalog.update_info.clone() else {
            return;
        };

        // Material 3 Animation: smooth slide-up and fade-in
        self.catalog.update_anim_time = (self.catalog.update_anim_time + 0.06).min(1.0);
        let ease = 1.0 - (1.0 - self.catalog.update_anim_time).powi(3);
        let slide_y = (1.0 - ease) * 60.0;

        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;

        // Full screen background scrim
        ui.rounded(
            0.0,
            0.0,
            w,
            h,
            0.0,
            horizon_client::hud::rgba(8, 7, 16, (235.0 * ease) as u8),
        );

        // Center Material 3 Container Card
        let mw = (w - 32.0).clamp(320.0, 680.0);
        let mh = (h - 28.0).clamp(340.0, 520.0);
        let mx = (w - mw) * 0.5;
        let my = (h - mh) * 0.5 + slide_y;

        ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
        ui.border(mx, my, mw, mh, 12.0, my3_border());

        // Header with Material Icon & Accent Glow
        let head_y = my + 18.0;
        let icon_box_r = [mx + 20.0, head_y, 44.0, 44.0];
        ui.rounded(
            icon_box_r[0],
            icon_box_r[1],
            icon_box_r[2],
            icon_box_r[3],
            14.0,
            my3_accent_soft(),
        );
        ui.border(
            icon_box_r[0],
            icon_box_r[1],
            icon_box_r[2],
            icon_box_r[3],
            14.0,
            my3_accent(),
        );
        ui.icon(
            Icon::HorizonLogo,
            mx + 31.0,
            head_y + 11.0,
            22.0,
            my3_accent(),
        );

        let title_x = mx + 74.0;
        ui.text(
            Face::SemiBold,
            18.5,
            title_x,
            head_y + 2.0,
            my3_text(),
            "Vortex+ Update",
        );
        let badge_text = format!(
            "v{}  →  v{}",
            crate::updater::installed_version_name(),
            info.version
        );
        let badge_w = ui.measure(Face::SemiBold, 11.0, &badge_text) + 16.0;
        let badge_r = [title_x, head_y + 24.0, badge_w, 20.0];
        ui.rounded(
            badge_r[0],
            badge_r[1],
            badge_r[2],
            badge_r[3],
            6.0,
            my3_surface_high(),
        );
        ui.border(
            badge_r[0],
            badge_r[1],
            badge_r[2],
            badge_r[3],
            6.0,
            my3_accent(),
        );
        ui.centered_fit(Face::SemiBold, 11.0, badge_r, my3_accent(), &badge_text);

        // Changelog Content Box
        let box_y = head_y + 54.0;
        let box_h = mh - 138.0;
        let box_w = mw - 40.0;
        ui.rounded(mx + 20.0, box_y, box_w, box_h, 16.0, my3_surface_high());
        ui.border(mx + 20.0, box_y, box_w, box_h, 16.0, my3_border());

        ui.text(
            Face::SemiBold,
            13.0,
            mx + 32.0,
            box_y + 12.0,
            my3_accent(),
            "What's New in this release:",
        );

        let lines: Vec<&str> = info.changelog.lines().collect();
        let line_h = 18.0;
        let text_top = box_y + 34.0;
        let text_bottom = box_y + box_h - 10.0;
        let mut cur_ty = text_top;
        ui.set_clip(Some([
            mx + 28.0,
            text_top,
            box_w - 16.0,
            (text_bottom - text_top).max(1.0),
        ]));
        for line in lines {
            if cur_ty + line_h > text_bottom {
                break;
            }
            let is_header = line.starts_with('#');
            let is_bullet = line.starts_with('-') || line.starts_with('*');
            let (draw_text, face, size, col) = if is_header {
                (
                    line.trim_start_matches('#').trim(),
                    Face::SemiBold,
                    13.0,
                    my3_text(),
                )
            } else if is_bullet {
                (line, Face::Regular, 12.0, my3_text())
            } else {
                (line, Face::Regular, 11.5, my3_muted())
            };
            ui.text(face, size, mx + 32.0, cur_ty, col, draw_text);
            cur_ty += line_h;
        }
        ui.set_clip(None);

        // Progress or Status Bar when downloading / installing
        let status_y = my + mh - 70.0;
        match &status {
            crate::updater::UpdateStatus::Downloading {
                progress,
                downloaded,
                total,
            } => {
                let track_w = mw - 40.0;
                let track_r = [mx + 20.0, status_y, track_w, 8.0];
                ui.rounded(
                    track_r[0],
                    track_r[1],
                    track_r[2],
                    track_r[3],
                    4.0,
                    my3_border(),
                );
                let fill_w = (track_w * progress).clamp(4.0, track_w);
                ui.rounded(
                    track_r[0],
                    track_r[1],
                    fill_w,
                    track_r[3],
                    4.0,
                    my3_accent(),
                );
                let prog_lbl = format!(
                    "Downloading: {:.1} / {:.1} MiB ({:.0}%)",
                    *downloaded as f32 / 1048576.0,
                    *total as f32 / 1048576.0,
                    progress * 100.0
                );
                ui.text(
                    Face::Medium,
                    11.0,
                    mx + 20.0,
                    status_y - 16.0,
                    my3_accent(),
                    &prog_lbl,
                );
            }
            crate::updater::UpdateStatus::Downloaded { .. } => {
                ui.text(
                    Face::Medium,
                    11.5,
                    mx + 20.0,
                    status_y - 14.0,
                    my3_accent(),
                    "Download complete. Ready to install.",
                );
            }
            crate::updater::UpdateStatus::Error(e) => {
                ui.text(
                    Face::Medium,
                    11.0,
                    mx + 20.0,
                    status_y - 14.0,
                    horizon_client::hud::rgba(239, 68, 68, 255),
                    e,
                );
            }
            _ => {}
        }

        // Bottom CTA Buttons
        let btn_y = my + mh - 44.0;
        let btn_h = 32.0;
        let dismiss_w = 90.0;
        let update_btn_w = 170.0;

        button(
            ui,
            &mut self.targets,
            [mx + 20.0, btn_y, dismiss_w, btn_h],
            "Later",
            Action::CloseUpdateScreen,
            false,
        );

        let (btn_lbl, btn_act, btn_enabled) = if is_downloading {
            ("Downloading...", Action::TriggerUpdateInstall, false)
        } else if is_downloaded {
            ("Install Now", Action::TriggerUpdateInstall, true)
        } else {
            ("Download Update", Action::TriggerUpdateInstall, true)
        };

        button(
            ui,
            &mut self.targets,
            [mx + mw - 20.0 - update_btn_w, btn_y, update_btn_w, btn_h],
            btn_lbl,
            btn_act,
            btn_enabled,
        );
    }

    /// Material You 3 Project Detail Dialog showing Modrinth PFP, Description,
    /// Gallery Screenshots, and selectable Versions to Download.
    fn draw_project_modal(&mut self, ui: &mut Ui, w: f32, h: f32) {
        // The install label asks the catalog about the project the modal is showing, so work it out
        // before the modal is borrowed mutably for drawing.
        let Some(install_label) = self.catalog.project_modal.as_ref().map(|modal| {
            let version = modal
                .versions
                .get(modal.selected_version)
                .map_or_else(|| "Latest".to_owned(), |v| v.number.clone());
            if let Some(bundled) = modal.bundled_id {
                if self.catalog.bundled_enabled.contains(bundled) {
                    "Installed (Tap to Disable)".to_owned()
                } else {
                    format!("Enable Built-in ({version})")
                }
            } else if let Some(state) = self.catalog.download_label(&modal.project) {
                state
            } else {
                format!("Download {} ({version})", modal.project.kind.label())
            }
        }) else {
            return;
        };
        // Read before the modal is borrowed mutably: `busy` takes the whole catalog, and the
        // body below holds `&mut self.catalog.project_modal` for its whole length.
        let catalog_busy = self.catalog.busy();
        let Some(modal) = &mut self.catalog.project_modal else {
            return;
        };
        self.targets.clear();
        self.list_targets.clear();

        // Scrim backdrop
        let alpha = (185.0 * self.anim.modal_anim.clamp(0.2, 1.0)) as u8;
        ui.rounded(
            0.0,
            0.0,
            w,
            h,
            0.0,
            horizon_client::hud::rgba(6, 5, 12, alpha),
        );

        let scale_in = 0.94 + 0.06 * self.anim.modal_anim.clamp(0.0, 1.0);
        let mw = ((w - 44.0).min(640.0) * scale_in).max(280.0);
        let mh = ((h - 36.0).min(385.0) * scale_in).max(230.0);
        let mx = (w - mw) * 0.5;
        let my = (h - mh) * 0.5;

        ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
        ui.border(mx, my, mw, mh, 12.0, my3_border());

        // Modal Top Header (PFP + Title + Author/Downloads + Close Button)
        let icon_drawn = if let Some((iw, ih, rgba)) = self.catalog.icons.get(&modal.project.id) {
            ui.image(
                &modal.project.id,
                *iw,
                *ih,
                rgba,
                mx + 18.0,
                my + 16.0,
                50.0,
                50.0,
            )
        } else {
            false
        };
        if !icon_drawn {
            ui.rounded(mx + 18.0, my + 16.0, 50.0, 50.0, 14.0, my3_accent_soft());
            ui.icon(
                page_icon(self.catalog.page),
                mx + 31.0,
                my + 29.0,
                24.0,
                my3_accent(),
            );
        }

        let close_rect = [mx + mw - 54.0, my + 16.0, 38.0, 38.0];
        icon_action_button(
            ui,
            &mut self.targets,
            close_rect,
            my3_surface_high(),
            Icon::Close,
            Action::CloseProjectModal,
        );

        let title_max = (mw - 146.0).max(100.0);
        let fitted_title = ui.fit_text(Face::SemiBold, 18.5, &modal.project.title, title_max);
        ui.text(
            Face::SemiBold,
            18.5,
            mx + 78.0,
            my + 16.0,
            my3_text(),
            &fitted_title,
        );

        let mut meta_parts = vec![format!("by {}", modal.author)];
        if modal.downloads > 0 {
            meta_parts.push(format!("{} downloads", format_downloads(modal.downloads)));
        }
        if !modal.license.is_empty() {
            meta_parts.push(modal.license.clone());
        }
        if modal.loading {
            meta_parts.push("Syncing Modrinth details...".into());
        }
        let meta_line = meta_parts.join("  •  ");
        let fitted_meta = ui.fit_text(Face::Regular, 12.5, &meta_line, title_max);
        ui.text(
            Face::Regular,
            12.5,
            mx + 78.0,
            my + 41.0,
            my3_muted(),
            &fitted_meta,
        );

        // Divider under modal header
        ui.rounded(mx + 16.0, my + 74.0, mw - 32.0, 1.0, 0.0, my3_border());

        // Scrollable Body Area (Description + Gallery Screenshots + Versions List)
        let body_top = my + 82.0;
        let body_bottom = my + mh - 62.0;
        let inner_x = mx + 18.0;
        let inner_w = mw - 36.0;

        let desc_lines =
            wrap_text_lines(ui, Face::Regular, 13.0, &modal.description, inner_w - 8.0);
        let desc_h = (desc_lines.len() as f32 * 18.5).max(24.0);
        let gallery_h = if modal.screenshots.is_empty() {
            0.0
        } else {
            118.0
        };
        let versions_h = 28.0 + (modal.versions.len().min(6) as f32) * 38.0;
        let total_content_h = 24.0 + desc_h + gallery_h + versions_h + 16.0;
        let max_scroll = (total_content_h - (body_bottom - body_top)).max(0.0);
        modal.scroll = modal.scroll.clamp(0.0, max_scroll);
        self.list_view = Some([body_top, body_bottom, max_scroll]);

        ui.set_clip(Some([
            mx + 4.0,
            body_top,
            mw - 8.0,
            (body_bottom - body_top).max(1.0),
        ]));
        let mut cy = body_top - modal.scroll;

        // Section 1: About / Description
        if cy + 20.0 >= body_top && cy <= body_bottom {
            ui.text(
                Face::SemiBold,
                14.0,
                inner_x,
                cy,
                my3_accent(),
                "About Project",
            );
        }
        cy += 22.0;
        for line in &desc_lines {
            if cy + 18.0 >= body_top && cy <= body_bottom {
                ui.text(Face::Regular, 13.0, inner_x, cy, my3_text(), line);
            }
            cy += 18.5;
        }
        cy += 8.0;

        // Section 2: Screenshots (from Modrinth gallery)
        if !modal.screenshots.is_empty() {
            if cy + 20.0 >= body_top && cy <= body_bottom {
                ui.text(
                    Face::SemiBold,
                    14.0,
                    inner_x,
                    cy,
                    my3_accent(),
                    "Screenshots",
                );
            }
            cy += 22.0;
            let count = modal.screenshots.len().min(3) as f32;
            let gap = 10.0;
            let card_w = ((inner_w - gap * (count - 1.0)) / count).clamp(110.0, 200.0);
            let card_h = 84.0;
            if cy + card_h >= body_top && cy <= body_bottom {
                for (idx, (caption, sw, sh, rgba)) in modal.screenshots.iter().take(3).enumerate() {
                    let sx = inner_x + idx as f32 * (card_w + gap);
                    ui.rounded(sx, cy, card_w, card_h, 12.0, my3_card_bg());
                    ui.border(sx, cy, card_w, card_h, 12.0, my3_card_border());
                    let key = format!("shot:{}:{idx}", modal.project.id);
                    let _ = ui.image(
                        &key,
                        *sw,
                        *sh,
                        rgba,
                        sx + 3.0,
                        cy + 3.0,
                        card_w - 6.0,
                        card_h - 22.0,
                    );
                    let cap_fit = ui.fit_text(Face::Regular, 11.0, caption, card_w - 12.0);
                    ui.text(
                        Face::Regular,
                        11.0,
                        sx + 6.0,
                        cy + card_h - 17.0,
                        my3_muted(),
                        &cap_fit,
                    );
                }
            }
            cy += card_h + 12.0;
        }

        // Section 3: Selectable Versions to Download
        if cy + 20.0 >= body_top && cy <= body_bottom {
            ui.text(
                Face::SemiBold,
                14.0,
                inner_x,
                cy,
                my3_accent(),
                "Available Versions",
            );
        }
        cy += 24.0;
        for (v_idx, ver) in modal.versions.iter().take(6).enumerate() {
            let selected = modal.selected_version == v_idx;
            let row_rect = [inner_x, cy, inner_w, 34.0];
            self.list_targets
                .push((row_rect, Action::SelectModalVersion(v_idx)));
            if cy + 34.0 >= body_top && cy <= body_bottom {
                ui.rounded(
                    inner_x,
                    cy,
                    inner_w,
                    34.0,
                    10.0,
                    if selected {
                        my3_accent_soft()
                    } else {
                        my3_card_bg()
                    },
                );
                ui.border(
                    inner_x,
                    cy,
                    inner_w,
                    34.0,
                    10.0,
                    if selected {
                        my3_accent()
                    } else {
                        my3_card_border()
                    },
                );
                let ver_title = format!(
                    "{}v{}  •  MC {}  ({})",
                    if selected { "● " } else { "○ " },
                    ver.number,
                    ver.game_versions.first().map_or("26.3", String::as_str),
                    if ver.loaders.is_empty() {
                        modal.project.source.label().to_owned()
                    } else {
                        ver.loaders.join(", ")
                    }
                );
                let fitted_v = ui.fit_text(Face::Medium, 13.0, &ver_title, inner_w - 24.0);
                ui.text(
                    Face::Medium,
                    13.0,
                    inner_x + 12.0,
                    cy + 7.0,
                    if selected { my3_text() } else { my3_muted() },
                    &fitted_v,
                );
                if let Some(c) = ui.clip_rect(row_rect) {
                    self.targets.push((c, Action::SelectModalVersion(v_idx)));
                }
            }
            cy += 38.0;
        }

        ui.set_clip(None);
        // Modal Bottom Action Bar
        ui.rounded(mx + 16.0, my + mh - 56.0, mw - 32.0, 1.0, 0.0, my3_border());

        let busy_here = catalog_busy
            && self.catalog.downloading.as_ref().is_some_and(|(_, id)| *id == modal.project.id);
        if busy_here {
            // The dialog does not close under the player: it turns into the install, with the
            // same bar, the same step and the same real numbers as the full-page view.
            let frac = self.catalog.progress_fraction().clamp(0.0, 1.0);
            let stage = self.catalog.progress_stage();
            let total = self.catalog.downloading_total_bytes.load(Ordering::Relaxed);
            let done = self.catalog.downloading_done_bytes.load(Ordering::Relaxed);
            let bar_y = my + mh - 96.0;
            let bar_x = mx + 18.0;
            let bar_w = mw - 36.0;
            ui.rounded(bar_x, bar_y, bar_w, 7.0, 3.5, my3_surface_high());
            if frac > 0.0 {
                ui.rounded(bar_x, bar_y, (bar_w * frac).max(7.0), 7.0, 3.5, my3_accent());
            }
            let stats = if total > 0 {
                format!("{} / {}  ·  {:.0}%", mib(done.min(total)), mib(total), frac * 100.0)
            } else {
                format!("{:.0}%", frac * 100.0)
            };
            let line = ui.fit_text(Face::Regular, 11.5, &stage, bar_w - 90.0);
            ui.text(Face::Regular, 11.5, bar_x, bar_y - 17.0, my3_muted(), &line);
            let stats = ui.fit_text(Face::Medium, 11.5, &stats, 90.0);
            ui.text(Face::Medium, 11.5, bar_x + bar_w - 88.0, bar_y - 17.0, my3_text(), &stats);
            let paused = self.catalog.is_paused();
            let cancel_rect = ui.button_pill(
                [mx + 18.0, my + mh - 48.0, 108.0, 38.0], Some(Icon::Close), "Cancel", 0.0, 1.0);
            let pause_rect = ui.button_pill(
                [mx + 136.0, my + mh - 48.0, mw - 154.0, 38.0],
                Some(if paused { Icon::Play } else { Icon::Pause }),
                if paused { "Resume install" } else { "Pause install" },
                1.0, 1.0);
            self.targets.push((cancel_rect, Action::CancelCatalogDownload));
            self.targets.push((pause_rect, Action::PauseCatalogDownload));
            return;
        }

        button(
            ui,
            &mut self.targets,
            [mx + 18.0, my + mh - 48.0, 108.0, 38.0],
            "Close",
            Action::CloseProjectModal,
            false,
        );
        button(
            ui,
            &mut self.targets,
            [mx + 136.0, my + mh - 48.0, mw - 154.0, 38.0],
            &install_label,
            Action::InstallModalProject,
            true,
        );
    }

    fn draw_diagnostics_summary_modal(&mut self, ui: &mut Ui, w: f32, h: f32) {
        self.targets.clear();
        self.list_targets.clear();
        self.list_view = None;

        let modal_t = self.anim.modal_anim.clamp(0.25, 1.0);
        ui.rounded(
            0.0,
            0.0,
            w,
            h,
            0.0,
            horizon_client::hud::rgba(4, 6, 14, (198.0 * modal_t) as u8),
        );

        let mw = (w - 28.0).clamp(320.0, 560.0);
        let mh = (h - 24.0).clamp(248.0, 356.0);
        let mx = (w - mw) * 0.5;
        let my = (h - mh) * 0.5 + (1.0 - modal_t) * 10.0;

        ui.rounded(
            mx + 2.0,
            my + 6.0,
            mw,
            mh,
            22.0,
            horizon_client::hud::rgba(0, 0, 0, 175),
        );
        ui.rounded(mx, my, mw, mh, 12.0, my3_surface());
        ui.border(mx, my, mw, mh, 12.0, my3_accent());

        // Header icon & title
        ui.rounded(mx + 18.0, my + 14.0, 36.0, 36.0, 11.0, my3_accent_soft());
        ui.icon(Icon::Terminal, mx + 27.0, my + 23.0, 18.0, my3_accent());
        ui.text(
            Face::SemiBold,
            17.0,
            mx + 64.0,
            my + 13.0,
            my3_text(),
            "Diagnostics & Runtime Health Summary",
        );
        ui.text(
            Face::Regular,
            11.5,
            mx + 64.0,
            my + 33.0,
            my3_muted(),
            "Live renderer pipeline, profile state, error log & telemetry status",
        );

        ui.rounded(mx + 16.0, my + 58.0, mw - 32.0, 1.0, 0.0, my3_border());

        // 2x2 Metric Grid Cards
        let c = &self.catalog.config;
        let gx = mx + 18.0;
        let gw = mw - 36.0;
        let half_w = (gw - 10.0) * 0.5;
        let card1_y = my + 68.0;
        let card2_y = card1_y + 52.0;

        let gpu_txt = format!(
            "{}  •  {}% Scale  •  {}",
            c.renderer.label(),
            c.render_scale.percent(),
            c.device.display_label()
        );
        let prof_txt = format!(
            "Profile {}  •  UI {}  •  {}",
            c.profile + 1,
            c.ui_scale_label(),
            c.input_host.label()
        );
        let anim_txt = format!(
            "Launcher Anim: {}  •  Game Anim: {}",
            if c.disable_launcher_animations {
                "OFF"
            } else {
                "ON"
            },
            if c.disable_game_animations {
                "OFF"
            } else {
                "ON"
            }
        );
        let perf_txt = format!(
            "SuperPerf: {}  •  FastUpload: {}  •  ADPF: {}",
            if c.super_perf_mode { "ON" } else { "OFF" },
            if c.fast_chunk_upload { "ON" } else { "OFF" },
            if c.device.performance_hints {
                "ON"
            } else {
                "OFF"
            }
        );

        for (r_idx, (title, val, x_off, y_pos)) in [
            ("GRAPHICS & DISPLAY PIPELINE", gpu_txt.as_str(), gx, card1_y),
            (
                "ACTIVE PROFILE & INPUT HOST",
                prof_txt.as_str(),
                gx + half_w + 10.0,
                card1_y,
            ),
            ("ANIMATION & MOTION STATE", anim_txt.as_str(), gx, card2_y),
            (
                "PERFORMANCE & UPLOAD BOOST",
                perf_txt.as_str(),
                gx + half_w + 10.0,
                card2_y,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let _ = r_idx;
            ui.rounded(x_off, y_pos, half_w, 46.0, 12.0, my3_card_bg());
            ui.border(x_off, y_pos, half_w, 46.0, 12.0, my3_card_border());
            ui.text(
                Face::SemiBold,
                9.5,
                x_off + 10.0,
                y_pos + 6.0,
                my3_accent(),
                title,
            );
            let fit_v = ui.fit_text(Face::Medium, 11.2, val, half_w - 20.0);
            ui.text(
                Face::Medium,
                11.2,
                x_off + 10.0,
                y_pos + 23.0,
                my3_text(),
                &fit_v,
            );
        }

        // Summary & Error Log Box
        let log_y = card2_y + 54.0;
        let log_h = (mh - (log_y - my) - 60.0).max(52.0);
        ui.rounded(gx, log_y, gw, log_h, 12.0, my3_card_bg());
        ui.border(gx, log_y, gw, log_h, 12.0, my3_card_border());

        let (summary_str, err_str) = match &self.cached_diagnostics {
            Some((at, summary, err)) if at.elapsed() < std::time::Duration::from_secs(2) => {
                (summary.clone(), err.clone())
            }
            _ => {
                let summary = crate::diagnostics::summary(&self.home);
                let err = std::fs::read_to_string(self.home.join("android-error.txt"))
                    .ok()
                    .map(|e| crate::diagnostics::redact(&e))
                    .unwrap_or_else(|| {
                        "None — last session exited cleanly with zero unhandled errors.".into()
                    });
                self.cached_diagnostics =
                    Some((std::time::Instant::now(), summary.clone(), err.clone()));
                (summary, err)
            }
        };

        ui.text(
            Face::SemiBold,
            10.0,
            gx + 12.0,
            log_y + 6.0,
            my3_accent(),
            "DIAGNOSTICS SUMMARY & LAST HANDLED ERROR",
        );
        let fit_sum = ui.fit_text(Face::Regular, 11.0, &summary_str, gw - 24.0);
        ui.text(
            Face::Regular,
            11.0,
            gx + 12.0,
            log_y + 22.0,
            my3_text(),
            &fit_sum,
        );
        let fit_err = ui.fit_text(
            Face::Mono,
            10.2,
            &format!("Last Error: {err_str}"),
            gw - 24.0,
        );
        ui.text(
            Face::Mono,
            10.2,
            gx + 12.0,
            log_y + 39.0,
            my3_muted(),
            &fit_err,
        );

        // Bottom Action Buttons: Close | Open Reports | Export ZIP
        let btn_y = my + mh - 46.0;
        let bw3 = (gw - 16.0) / 3.0;
        button(
            ui,
            &mut self.targets,
            [gx, btn_y, bw3, 36.0],
            "Close",
            Action::CloseDiagnosticsSummary,
            false,
        );
        button(
            ui,
            &mut self.targets,
            [gx + bw3 + 8.0, btn_y, bw3, 36.0],
            "Open Reports",
            Action::OpenReportsFolder,
            false,
        );
        button(
            ui,
            &mut self.targets,
            [gx + (bw3 + 8.0) * 2.0, btn_y, bw3, 36.0],
            "Export ZIP",
            Action::ExportDiagnostics,
            true,
        );
    }

    fn draw_controls_studio_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
    ) {
        use horizon_client::touch::{ControlStyle, Settings as TouchSettings};

        let header_y = 62.0 + slide_y;
        ui.text(
            Face::SemiBold,
            19.5,
            content_x,
            header_y,
            my3_text(),
            "Controls Studio",
        );
        ui.text(
            Face::Regular,
            11.0,
            content_x,
            header_y + 23.0,
            my3_muted(),
            "Import custom control layouts (Pojav, Zalith, FCL, MCPE, Horizon) or customize HUD controls",
        );

        let touch_cfg = self.touch_settings();
        let active_style = touch_cfg.control_style;

        // Mode selector: the one segmented control, full width, so the two styles read as a
        // switch on this page rather than as two separate cards.
        let mode_y = header_y + 44.0;
        let group = [content_x, mode_y, content_w, 34.0];
        for (i, (label, style)) in [
            ("MCPE Classic", ControlStyle::Mcpe),
            ("GoyControl / Java", ControlStyle::GoyControl),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = active_style == style;
            ui.m3_connected_segment(group, i, 2, label, selected, None);
            let cell = [content_x + i as f32 * content_w * 0.5, mode_y, content_w * 0.5, 34.0];
            self.targets.push((cell, Action::SelectControlMode(style)));
        }

        // Studio toolbar buttons
        let bar_y = mode_y + 42.0;
        let btn_specs = [
            ("Import Custom Control", Action::ImportControlProfile, true),
            ("Layout Editor", Action::OpenControlEditor, true),
            ("Export JSON", Action::ExportControlProfile, false),
            ("Duplicate", Action::CopyActivePreset, false),
        ];
        let cols = if compact { 2 } else { 4 };
        let gap = 8.0;
        let btn_w = (content_w - gap * (cols as f32 - 1.0)) / cols as f32;
        for (idx, (label, act, primary)) in btn_specs.into_iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let bx = content_x + col as f32 * (btn_w + gap);
            let by = bar_y + row as f32 * 36.0;
            button(ui, &mut self.targets, [bx, by, btn_w, 30.0], label, act, primary);
        }

        let game_home = self.catalog.config.game_home(&self.home);
        let list_top = bar_y + if compact { 78.0 } else { 40.0 };
        let list_bottom = h - 42.0;
        let mut entries = Vec::new();
        for style in [ControlStyle::GoyControl, ControlStyle::Mcpe] {
            for (idx, meta) in TouchSettings::list_presets(&game_home, style)
                .into_iter()
                .enumerate()
            {
                entries.push((style, idx, meta));
            }
        }
        let step_y = 64.0;
        let max_scroll =
            (entries.len() as f32 * step_y - (list_bottom - list_top)).max(0.0);
        self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
        self.list_view = Some([list_top, list_bottom, max_scroll]);

        ui.set_clip(Some([
            content_x - 2.0,
            list_top,
            content_w + 4.0,
            (list_bottom - list_top).max(1.0),
        ]));
        for (row_i, (style, idx, meta)) in entries.into_iter().enumerate() {
            let ry = list_top + row_i as f32 * step_y - self.catalog.scroll;
            if ry + 58.0 < list_top || ry > list_bottom {
                continue;
            }
            let active = active_style == style && touch_cfg.preset_id == meta.id;
            let card = [content_x, ry, content_w, 56.0];
            ui.rounded(
                card[0],
                card[1],
                card[2],
                card[3],
                14.0,
                if active { my3_surface_high() } else { my3_card_bg() },
            );
            ui.border(
                card[0],
                card[1],
                card[2],
                card[3],
                14.0,
                if active { my3_accent() } else { my3_card_border() },
            );
            let badge_w = 88.0;
            let badge_x = content_x + 12.0;
            let badge_y = ry + 16.0;
            ui.rounded(
                badge_x,
                badge_y,
                badge_w,
                24.0,
                10.0,
                if active { my3_accent_soft() } else { my3_surface() },
            );
            ui.centered_fit(
                Face::SemiBold,
                9.5,
                [badge_x + 4.0, badge_y, badge_w - 8.0, 24.0],
                my3_text(),
                if style == ControlStyle::GoyControl {
                    "GOYCONTROL"
                } else {
                    "MCPE"
                },
            );
            let text_x = badge_x + badge_w + 12.0;
            let btns_reserve = if meta.is_default { 134.0 } else { 216.0 };
            let text_w = (content_w - badge_w - btns_reserve).max(70.0);
            let title = ui.fit_text(Face::SemiBold, 13.5, &meta.name, text_w);
            let desc = ui.fit_text(Face::Regular, 10.5, &meta.description, text_w);
            ui.text(Face::SemiBold, 13.5, text_x, ry + 10.0, my3_text(), &title);
            ui.text(Face::Regular, 10.5, text_x, ry + 30.0, my3_muted(), &desc);

            let act_rect = [content_x + content_w - 94.0, ry + 13.0, 82.0, 30.0];
            let action = Action::ActivateStudioPreset(style, idx as u32);
            if !meta.is_default {
                let del_rect = [content_x + content_w - 178.0, ry + 13.0, 76.0, 30.0];
                let del_action = Action::DeleteStudioPreset(style, idx as u32);
                let theme = horizon_client::ui_theme::active_theme();
                ui.rounded(
                    del_rect[0],
                    del_rect[1],
                    del_rect[2],
                    del_rect[3],
                    del_rect[3] * 0.5,
                    color::with_alpha(theme.danger, 0.16),
                );
                ui.border(
                    del_rect[0],
                    del_rect[1],
                    del_rect[2],
                    del_rect[3],
                    del_rect[3] * 0.5,
                    color::with_alpha(theme.danger, 0.50),
                );
                ui.centered_fit(
                    Face::SemiBold,
                    11.0,
                    del_rect,
                    theme.text_primary,
                    "Delete",
                );
                if let Some(clipped) = ui.clip_rect(del_rect) {
                    self.targets.push((clipped, del_action.clone()));
                }
                self.list_targets.push((del_rect, del_action));
            }
            if active {
                ui.primary_pill(act_rect, act_rect[3] * 0.5);
            } else {
                ui.rounded(act_rect[0], act_rect[1], act_rect[2], act_rect[3],
                    act_rect[3] * 0.5, color::with_alpha(my3_text(), 0.07));
                ui.border(act_rect[0], act_rect[1], act_rect[2], act_rect[3],
                    act_rect[3] * 0.5, my3_border());
            }
            ui.centered_fit(
                Face::SemiBold,
                11.0,
                act_rect,
                if active { my3_on_accent() } else { my3_text() },
                if active { "Active" } else { "Use" },
            );
            let card_use_rect = if meta.is_default {
                card
            } else {
                [card[0], card[1], (content_w - 184.0).max(40.0), card[3]]
            };
            if let Some(clipped) = ui.clip_rect(card_use_rect) {
                self.targets.push((clipped, action.clone()));
            }
            if !meta.is_default
                && let Some(clipped) = ui.clip_rect(act_rect)
            {
                self.targets.push((clipped, action.clone()));
            }
            self.list_targets.push((act_rect, action));
        }
        ui.set_clip(None);
    }

    /// Revamped Settings tab matching `45062.jpg` with 2-column MY3 category cards
    /// and dedicated sub-pages for Video, Launcher, Controls, Experimental, and Diagnostics.
    #[allow(clippy::too_many_arguments)]
    /// The launcher's own logo, `size` dp square at `(x, y)`: the sheet's rainbow mark with the
    /// wordmark beside it. Drawn from the same assets the app icon is cut from, so the launcher
    /// and the icon on the phone's home screen are the same logo.
    fn draw_brand_badge(&mut self, ui: &mut Ui, x: f32, y: f32, size: f32) {
        ui.vortex_logo(x + size * 0.5, y + size * 0.5, size, 1.0);
        let text_x = x + size + 12.0;
        let word_w = (size * 4.4).min((ui.w - text_x - 24.0).max(90.0));
        let word_h = word_w / (512.0 / 33.0);
        ui.vortex_wordmark(text_x, y + size * 0.24, word_w, 1.0);
        ui.text(
            Face::Regular,
            9.0,
            text_x,
            y + size * 0.24 + word_h + 6.0,
            my3_muted(),
            &format!("ANDROID {}  •  VORTEX STUDIO", crate::backend::VERSION),
        );
    }

    fn draw_settings_page(
        &mut self,
        ui: &mut Ui,
        content_x: f32,
        content_w: f32,
        h: f32,
        compact: bool,
        slide_y: f32,
        ime_top_dp: Option<f32>,
    ) {
        let cat = self.catalog.settings_category;
        if cat == SettingsCategory::Overview {
            ui.text(
                Face::SemiBold,
                20.0,
                content_x,
                62.0 + slide_y,
                my3_text(),
                "Settings",
            );
            ui.accent_rule(content_x, 84.0 + slide_y, 34.0);
            // The app icon's own mark, on the title's line: the same logo the phone's home screen
            // shows, so the settings page wears the app's brand.
            ui.vortex_logo(content_x + content_w - 18.0, 77.0 + slide_y, 30.0, 1.0);

            let cards: [(Icon, &str, &str, Action); 9] = [
                (
                    Icon::Monitor,
                    "Video Settings",
                    "Rendering, resolution and performance",
                    Action::SettingsCat(SettingsCategory::Video),
                ),
                (
                    Icon::Gear,
                    "Launcher Settings",
                    "Theme customization, Discord Rich Presence, profiles & preferences",
                    Action::SettingsCat(SettingsCategory::Launcher),
                ),
                (
                    Icon::Gamepad,
                    "Controls",
                    "HUD touch layout, buttons, sensitivity and profiles",
                    Action::SettingsCat(SettingsCategory::Controls),
                ),
                (
                    Icon::Mouse,
                    "Mouse Customization",
                    "Cursor icon, pointer size, opacity & virtual mouse",
                    Action::SettingsCat(SettingsCategory::Mouse),
                ),
                (
                    Icon::Gamepad,
                    "Controls Studio",
                    "Import custom controls, edit HUD & switch presets",
                    Action::Page(Page::ControlsStudio),
                ),
                (
                    Icon::Flask,
                    "Experimental Stuff",
                    "Unstable features. We put the weird shit here.",
                    Action::SettingsCat(SettingsCategory::Experimental),
                ),
                (
                    Icon::Terminal,
                    "Diagnostics",
                    "Logs, device info and troubleshooting",
                    Action::SettingsCat(SettingsCategory::Diagnostics),
                ),
                (
                    Icon::MicrosoftGrid,
                    "Account",
                    "Microsoft and Xbox sign-in",
                    Action::Account,
                ),
                (
                    Icon::HorizonLogo,
                    "About",
                    "Check for updates and the installed version",
                    Action::SettingsCat(SettingsCategory::About),
                ),
            ];

            let grid_top = 100.0 + slide_y;
            let list_bottom = h - 34.0;
            let gap_x = 14.0;
            let gap_y = 10.0;
            let rows = if compact { 9 } else { 5 };
            let card_h = if compact {
                ((list_bottom - grid_top - gap_y * 8.0) / 9.0).clamp(48.0, 62.0)
            } else {
                ((list_bottom - grid_top - gap_y * 4.0) / 5.0).clamp(50.0, 68.0)
            };
            let total_h = rows as f32 * card_h + (rows - 1) as f32 * gap_y;
            let max_scroll = (total_h - (list_bottom - grid_top)).max(0.0);
            self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
            self.list_view = Some([grid_top, list_bottom, max_scroll]);

            ui.set_clip(Some([
                content_x - 2.0,
                grid_top,
                content_w + 4.0,
                (list_bottom - grid_top).max(1.0),
            ]));

            for (idx, (icon, title, subtitle, action)) in cards.into_iter().enumerate() {
                let (cx, cy, card_w) = if compact {
                    (
                        content_x,
                        grid_top + idx as f32 * (card_h + gap_y) - self.catalog.scroll,
                        content_w,
                    )
                } else if idx == 8 {
                    (
                        content_x,
                        grid_top + 4.0 * (card_h + gap_y) - self.catalog.scroll,
                        content_w,
                    )
                } else {
                    let col = idx % 2;
                    let row = idx / 2;
                    let w2 = (content_w - gap_x) * 0.5;
                    (
                        content_x + col as f32 * (w2 + gap_x),
                        grid_top + row as f32 * (card_h + gap_y) - self.catalog.scroll,
                        w2,
                    )
                };
                if cy + card_h < grid_top || cy > list_bottom {
                    continue;
                }
                let rect = [cx, cy, card_w, card_h];

                ui.rounded(cx, cy, card_w, card_h, 18.0, color::with_alpha(my3_text(), 0.05));
                ui.border(cx, cy, card_w, card_h, 18.0, my3_card_border());

                // The icon sits on its own tinted tile, so each row scans by shape before text.
                let tile = (card_h - 20.0).clamp(28.0, 40.0);
                ui.rounded(cx + 12.0, cy + (card_h - tile) * 0.5, tile, tile, tile * 0.34,
                    color::with_alpha(my3_accent(), 0.16));
                let icon_size = tile * 0.52;
                ui.icon(
                    icon,
                    cx + 12.0 + (tile - icon_size) * 0.5,
                    cy + (card_h - icon_size) * 0.5,
                    icon_size,
                    my3_accent(),
                );
                // A chevron at the trailing edge marks the row as a door, not a label.
                ui.icon(Icon::ArrowRight, cx + card_w - 22.0, cy + (card_h - 14.0) * 0.5, 14.0,
                    color::with_alpha(my3_muted(), 0.8));

                let text_x = cx + 22.0 + tile;
                let text_max = (card_w - tile - 52.0).max(60.0);
                let fitted_title = ui.fit_text(Face::SemiBold, 15.5, title, text_max);
                let fitted_sub = ui.fit_text(Face::Regular, 12.5, subtitle, text_max);
                let text_block_y = cy + (card_h - 40.0) * 0.5;
                ui.text(
                    Face::SemiBold,
                    15.5,
                    text_x,
                    text_block_y,
                    my3_text(),
                    &fitted_title,
                );
                ui.text(
                    Face::Regular,
                    12.5,
                    text_x,
                    text_block_y + 22.0,
                    my3_muted(),
                    &fitted_sub,
                );

                self.list_targets.push((rect, action));
                self.targets.push((rect, action));
            }
            ui.set_clip(None);
            return;
        }

        // Sub-category Header Bar with hierarchical Back button
        let header_y = 60.0 + slide_y;
        let back_cat = if cat == SettingsCategory::Theme {
            SettingsCategory::Launcher
        } else {
            SettingsCategory::Overview
        };
        button(
            ui,
            &mut self.targets,
            [content_x, header_y, 88.0, 32.0],
            "← Back",
            Action::SettingsCat(back_cat),
            false,
        );
        let fitted_cat = ui.fit_text(
            Face::SemiBold,
            18.5,
            cat.title(),
            (content_w - 104.0).max(80.0),
        );
        ui.text(
            Face::SemiBold,
            18.5,
            content_x + 100.0,
            header_y + 3.0,
            my3_text(),
            &fitted_cat,
        );

        let list_top = 102.0 + slide_y;
        let list_bottom = h - 42.0;
        let card_h = 58.0;
        let step_y = 66.0;

        let opts = self.game_settings();
        let touch_cfg = self.touch_settings();

        match cat {
            SettingsCategory::Video => {
                let c = &self.catalog.config;
                let count = 17;
                let extra_ime = if ime_top_dp.is_some() { 180.0 } else { 0.0 };
                let max_scroll =
                    (count as f32 * step_y + extra_ime - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let renderer_str = format!("{} v", c.renderer.label());
                let res_pct = c.render_scale.percent().clamp(25, 100);
                let res_frac = ((res_pct - 25) as f32 / 75.0).clamp(0.0, 1.0);
                let res_str = if self.catalog.editing == Some("render_scale") {
                    self.catalog.render_scale_text.clone()
                } else {
                    format!("{res_pct}%")
                };
                let hz_str = format!("{} v", c.device.display_label());
                let aspect_str = format!("{} v", c.screen.aspect.label());
                let orient_str = format!("{} v", c.orientation.label());
                let rd_str = format!("{} chunks", opts.render_distance);
                let rd_frac = ((opts.render_distance - 2) as f32 / 30.0).clamp(0.0, 1.0);
                let sd_str = format!("{} chunks", opts.simulation_distance);
                let sd_frac = ((opts.simulation_distance - 5) as f32 / 27.0).clamp(0.0, 1.0);
                let fov_str = format!("{:.0}°", opts.fov);
                let fov_frac = ((opts.fov - 30.0) / 80.0).clamp(0.0, 1.0);
                let preset_str = format!("{} ›", capitalize(&opts.graphics_preset));
                let fps_str = if opts.max_fps >= 260 {
                    "Unlimited ›".to_owned()
                } else {
                    format!("{} FPS ›", opts.max_fps)
                };
                let clouds_str = match opts.clouds.as_str() {
                    "false" => "Off ›",
                    "fast" => "Fast ›",
                    _ => "Fancy ›",
                };
                let game_anim_off = c.disable_game_animations || touch_cfg.disable_game_animations;

                let rows: [(&str, &str, SettingControl<'_>); 18] = [
                    (
                        "DISPLAY, RESOLUTION & RENDERER PIPELINE",
                        "Hardware GPU backend, 3D resolution scale, refresh rate & display geometry",
                        SettingControl::SectionHeader(c.renderer.label(), Icon::Monitor),
                    ),
                    (
                        "Rendering backend (Vulkan / GLES)",
                        "Hardware GPU driver pipeline used when launching Minecraft",
                        SettingControl::Button(&renderer_str, Action::Renderer, true),
                    ),
                    (
                        "Client resolution scale",
                        "3D framebuffer resolution percentage (also adjustable live in-game via Floating Menu)",
                        if self.catalog.editing == Some("render_scale") {
                            SettingControl::TextField {
                                label: "SCALE %",
                                value: &self.catalog.render_scale_text,
                                hint: "25 - 100%",
                                active: true,
                                action: Action::Field("render_scale"),
                            }
                        } else {
                            SettingControl::Slider {
                                value_label: &res_str,
                                fraction: res_frac,
                                minus_action: Action::RenderScaleDelta(-5),
                                plus_action: Action::RenderScaleDelta(5),
                            }
                        },
                    ),
                    (
                        "Display refresh rate",
                        "Preferred Android screen refresh rate (60Hz / 90Hz / 120Hz)",
                        SettingControl::Button(&hz_str, Action::DisplayHz, false),
                    ),
                    (
                        "Display aspect ratio",
                        "Native fullscreen, 16:9 widescreen, 4:3 classic or square",
                        SettingControl::Button(&aspect_str, Action::Aspect, false),
                    ),
                    (
                        "Screen orientation",
                        "Sensor landscape, locked landscape or portrait layout",
                        SettingControl::Button(&orient_str, Action::Orientation, false),
                    ),
                    (
                        "Immersive fullscreen",
                        "Hide Android system navigation bars during launcher and gameplay",
                        SettingControl::Toggle(c.screen.immersive, Action::Immersive),
                    ),
                    (
                        "Avoid camera cutout / notch",
                        "Inset HUD away from punch-hole cameras and curved display edges",
                        SettingControl::Toggle(c.screen.avoid_cutout, Action::Cutout),
                    ),
                    (
                        "Keep screen from turning off",
                        "Prevent the display from sleeping while Vortex+ is open",
                        SettingControl::Toggle(c.screen.keep_screen_on, Action::KeepScreenOn),
                    ),
                    (
                        "IN-GAME GRAPHICS, DISTANCES & MOTION",
                        "Chunk visibility, simulation radius, FOV, framerate & animation controls",
                        SettingControl::SectionHeader("Minecraft Video", Icon::Shaders),
                    ),
                    (
                        "Render Distance",
                        "Visible chunk radius (6–8 chunks recommended on Mali-G52 with shaders)",
                        SettingControl::Slider {
                            value_label: &rd_str,
                            fraction: rd_frac,
                            minus_action: Action::RenderDistDelta(-2),
                            plus_action: Action::RenderDistDelta(2),
                        },
                    ),
                    (
                        "Simulation Distance",
                        "Active entity and block-tick radius around the player",
                        SettingControl::Slider {
                            value_label: &sd_str,
                            fraction: sd_frac,
                            minus_action: Action::SimDistDelta(-1),
                            plus_action: Action::SimDistDelta(1),
                        },
                    ),
                    (
                        "Field of View (FOV)",
                        "Horizontal camera view angle in degrees",
                        SettingControl::Slider {
                            value_label: &fov_str,
                            fraction: fov_frac,
                            minus_action: Action::FovDelta(-5.0),
                            plus_action: Action::FovDelta(5.0),
                        },
                    ),
                    (
                        "Graphics Quality Preset",
                        "Cycle between Fast, Fancy and Fabulous rendering modes",
                        SettingControl::Button(&preset_str, Action::CycleGraphicsPreset, false),
                    ),
                    (
                        "Max Framerate Ceiling",
                        "Cap gameplay FPS to save power or unlock for high-refresh displays",
                        SettingControl::Button(&fps_str, Action::CycleMaxFps, false),
                    ),
                    (
                        "Vertical Sync & Cloud Rendering",
                        "Tap switch to toggle VSync, or cycle Clouds in in-game video options",
                        SettingControl::Toggle(opts.vsync, Action::ToggleVsync),
                    ),
                    (
                        "Menu Background Blur",
                        "Cached zero-lag backdrop blur when opening inventory or pause menus",
                        SettingControl::Toggle(opts.menu_blur > 0, Action::ToggleMenuBlur),
                    ),
                    (
                        "Disable In-Game Animations",
                        "Turn off animated block textures, chunk fade, hand bobbing & UI transitions completely",
                        SettingControl::Toggle(game_anim_off, Action::ToggleGameAnimations),
                    ),
                ];
                let _ = clouds_str;

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));
                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }
                ui.set_clip(None);
            }
            SettingsCategory::Launcher => {
                let c = &self.catalog.config;
                let count = 15;
                let extra_ime = if ime_top_dp.is_some() { 180.0 } else { 0.0 };
                let max_scroll =
                    (count as f32 * step_y + extra_ime - (list_bottom - list_top)).max(0.0);
                if self.catalog.editing == Some("server")
                    && let Some(ime_y) = ime_top_dp
                {
                    let server_y = list_top + 11.0 * step_y - self.catalog.scroll;
                    if server_y + card_h > ime_y - 12.0 {
                        self.catalog.scroll = (list_top + 11.0 * step_y + card_h - (ime_y - 16.0))
                            .clamp(0.0, max_scroll);
                    }
                }
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let ui_scale_str = format!("{} v", c.ui_scale_label());
                let profile_str = format!("Profile {} v", c.profile + 1);
                let input_str = format!("{} v", c.input_host.label());
                let worker_str = if c.worker_limit == 0 {
                    "Auto (Big.LITTLE Safe) v".to_owned()
                } else {
                    format!("{} threads v", c.worker_limit)
                };
                let cache_str = if c.cache_budget_mib == 0 {
                    "Default (80 MiB) v".to_owned()
                } else {
                    format!("{} MiB v", c.cache_budget_mib)
                };
                let server_str = if c.server.is_empty() {
                    "Singleplayer / Tap to set".to_owned()
                } else {
                    c.server.clone()
                };
                let game_anim_off = c.disable_game_animations || touch_cfg.disable_game_animations;
                let gesture_on = c.gesture_controls || touch_cfg.gesture_controls;

                // Vortex Settings' own row: the way into the new page. It is one row, at the top of
                // this list; every row below it is exactly as it was.
                let vortex_summary = crate::vortex_page::summary(&crate::vortex_launcher_settings(
                    &self.catalog.config.game_home(&self.home),
                ));
                let rows: [(&str, &str, SettingControl<'_>); 17] = [
                    (
                        "Vortex Settings",
                        "Battery saver, health indicator, emotes and the armor HUD",
                        SettingControl::Button(&vortex_summary, Action::OpenVortexSettings, true),
                    ),
                    (
                        "In-game Clients",
                        "Feather, RK Client and the others, with the page that is always their current build",
                        SettingControl::Button("Browse", Action::OpenClients, false),
                    ),
                    (
                        "Launcher UI scale (Phone DPI)",
                        "Adapts launcher cards, text and buttons to your screen DPI",
                        SettingControl::Button(&ui_scale_str, Action::UiScale, false),
                    ),
                    (
                        "Disable Launcher Animations",
                        "Turn off page transitions, nav rail slides, shimmer & modal animations in launcher",
                        SettingControl::Toggle(
                            c.disable_launcher_animations,
                            Action::ToggleLauncherAnimations,
                        ),
                    ),
                    (
                        "Click Sound",
                        "A soft bubble when you press a button in the launcher. Off keeps the whole launcher silent",
                        SettingControl::Toggle(c.click_sound, Action::ToggleClickSound),
                    ),
                    (
                        "Disable In-Game Animations",
                        "Turn off animated block textures, chunk fade, view bobbing & HUD animations in-game",
                        SettingControl::Toggle(game_anim_off, Action::ToggleGameAnimations),
                    ),
                    (
                        "Gesture Control",
                        "Hide the whole touch HUD and play by touching the world: drag the screen to look, tap to interact and hold to mine. Turn off to get the buttons back",
                        SettingControl::Toggle(gesture_on, Action::ToggleGestureControls),
                    ),
                    (
                        "Mobile Shader Compatibility",
                        "On: packs use the safe built-in mobile shader instead of their own GPU programs. Off by default, so a downloaded pack actually runs; if a pack closes the game, Vortex+ turns this back on by itself",
                        SettingControl::Toggle(
                            c.shader_compatibility,
                            Action::ToggleShaderCompatibility,
                        ),
                    ),
                    (
                        "Enable Discord Rich Presence",
                        "Show detailed Vortex+ status on Discord (mode, server, dimension, players, biome & health)",
                        SettingControl::Toggle(
                            opts.extras.discord_presence,
                            Action::ToggleDiscordPresence,
                        ),
                    ),
                    (
                        "PROFILES, WORKER THREADS & STORAGE",
                        "Isolated game profiles, CPU worker threads, RAM cache & direct server launch",
                        SettingControl::SectionHeader(&profile_str, Icon::Folder),
                    ),
                    (
                        "Active game profile",
                        "Each profile isolates its own worlds, mods and options",
                        SettingControl::Button(&profile_str, Action::Profile, false),
                    ),
                    (
                        "Input host mode",
                        "Switch between touchscreen HUD and physical mouse/keyboard",
                        SettingControl::Button(&input_str, Action::InputHost, false),
                    ),
                    (
                        "Chunk worker thread ceiling",
                        "Background worldgen and chunk meshing worker limit",
                        SettingControl::Button(&worker_str, Action::WorkerLimit, false),
                    ),
                    (
                        "Reusable RAM cache budget",
                        "Pooled audio & mesh buffer cache ceiling",
                        SettingControl::Button(&cache_str, Action::CacheBudget, false),
                    ),
                    (
                        "Quick-join server address",
                        "Optional server IP:port to connect immediately on Play",
                        SettingControl::TextField {
                            label: "SERVER IP",
                            value: &c.server,
                            hint: &server_str,
                            active: self.catalog.editing == Some("server"),
                            action: Action::Field("server"),
                        },
                    ),
                    (
                        "Open game & world folders",
                        "Manage saves, resource packs, mods and screenshots in Android Files",
                        SettingControl::Button("Open Files", Action::GameFiles, false),
                    ),
                    (
                        "Screenshots directory",
                        "Open the screenshots folder in Android Files",
                        SettingControl::Button("Screenshots", Action::ScreenshotFiles, false),
                    ),
                ];

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));
                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }
                ui.set_clip(None);
            }
            SettingsCategory::Theme => {
                use horizon_client::ui_theme::{
                    BackgroundMode, GradientDirection, THEME_ACCENT_SWATCHES,
                    THEME_BG_SWATCHES_DARK, THEME_BG_SWATCHES_LIGHT, ThemeAppearance, ThemePreset,
                    color,
                };
                let theme_cfg = self.catalog.config.theme.clone();
                let resolved = theme_cfg.resolve();
                // The Winter Event row is part of the page now; the extra 56 keeps the shelf's
                // scroll range honest for both background shapes.
                let total_h = if theme_cfg.background_mode == BackgroundMode::Gradient {
                    868.0
                } else {
                    758.0
                };
                let extra_ime = if ime_top_dp.is_some() { 200.0 } else { 0.0 };
                let max_scroll = (total_h + extra_ime - (list_bottom - list_top)).max(0.0);
                if let Some(ime_y) = ime_top_dp {
                    let target_row_y = match self.catalog.editing {
                        Some("theme_accent") => Some(list_top + 494.0),
                        Some("theme_bg" | "theme_surface") => Some(list_top + 578.0),
                        Some("theme_grad_start" | "theme_grad_mid" | "theme_grad_end") => {
                            Some(list_top + 706.0)
                        }
                        _ => None,
                    };
                    if let Some(raw_y) = target_row_y {
                        let vis_y = raw_y - self.catalog.scroll;
                        if vis_y + 56.0 > ime_y - 12.0 {
                            self.catalog.scroll =
                                (raw_y + 56.0 - (ime_y - 16.0)).clamp(0.0, max_scroll);
                        }
                    }
                }
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));
                let mut cy = list_top - self.catalog.scroll;

                // 1. Live Interactive Theme Preview Card (with smooth pulse on change)
                let pulse = 0.985 + 0.015 * self.anim.theme_pulse;
                let prev_h = 96.0;
                let pw = content_w * pulse;
                let px = content_x + (content_w - pw) * 0.5;
                if cy + prev_h >= list_top && cy <= list_bottom {
                    ui.rounded(px, cy, pw, prev_h, 16.0, resolved.surface);
                    ui.clipped([px + 2.0, cy + 2.0, pw - 4.0, prev_h - 4.0], |ui| {
                        ui.draw_theme_background(
                            px + 2.0,
                            cy + 2.0,
                            pw - 4.0,
                            prev_h - 4.0,
                            &resolved,
                        );
                    });
                    ui.stroke_rounded(px, cy, pw, prev_h, 16.0, 1.5, resolved.accent);

                    // Mini surface card inside Live Preview
                    let inner_w = (pw - 28.0).max(160.0);
                    let inner_x = px + 14.0;
                    let inner_y = cy + 12.0;
                    ui.rounded(inner_x, inner_y, inner_w, 72.0, 12.0, resolved.surface);
                    ui.border(inner_x, inner_y, inner_w, 72.0, 12.0, resolved.border);
                    ui.rounded(
                        inner_x + 12.0,
                        inner_y + 12.0,
                        42.0,
                        20.0,
                        6.0,
                        resolved.accent_soft,
                    );
                    ui.centered_fit(
                        Face::SemiBold,
                        9.5,
                        [inner_x + 12.0, inner_y + 12.0, 42.0, 20.0],
                        resolved.accent,
                        "LIVE",
                    );
                    let p_title = format!(
                        "{} • {} • {}",
                        theme_cfg.preset.label(),
                        if resolved.is_light { "Light" } else { "Dark" },
                        if self.catalog.config.use_wallpaper_background {
                            "Live Wallpaper"
                        } else {
                            theme_cfg.background_mode.label()
                        }
                    );
                    let fit_pt =
                        ui.fit_text(Face::SemiBold, 13.5, &p_title, (inner_w - 190.0).max(80.0));
                    ui.text(
                        Face::SemiBold,
                        13.5,
                        inner_x + 62.0,
                        inner_y + 11.0,
                        resolved.text_primary,
                        &fit_pt,
                    );
                    let p_sub = format!(
                        "Accent {}  •  Background {}",
                        theme_cfg.custom_accent_hex,
                        if resolved.is_gradient {
                            format!(
                                "{} → {}",
                                theme_cfg.gradient_start_hex, theme_cfg.gradient_end_hex
                            )
                        } else {
                            theme_cfg.custom_bg_hex.clone()
                        }
                    );
                    let fit_ps =
                        ui.fit_text(Face::Regular, 11.0, &p_sub, (inner_w - 190.0).max(80.0));
                    ui.text(
                        Face::Regular,
                        11.0,
                        inner_x + 12.0,
                        inner_y + 42.0,
                        resolved.text_muted,
                        &fit_ps,
                    );

                    // Reset to Default button inside Live Preview card
                    let reset_r = [inner_x + inner_w - 118.0, inner_y + 18.0, 106.0, 36.0];
                    button(
                        ui,
                        &mut self.targets,
                        reset_r,
                        "Reset Default",
                        Action::ResetTheme,
                        false,
                    );
                    self.list_targets.push((reset_r, Action::ResetTheme));
                }
                cy += prev_h + 14.0;

                // 2. Appearance Mode (Dark vs Light) + Live Wallpaper Toggle / Picker
                if cy + 44.0 >= list_top && cy <= list_bottom {
                    let half = (content_w - 10.0) * 0.5;
                    let quarter = (half - 6.0) * 0.5;
                    for (i, (lbl, mode, active)) in [
                        ("Dark", ThemeAppearance::Dark, !resolved.is_light),
                        ("Light", ThemeAppearance::Light, resolved.is_light),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = [content_x + i as f32 * (quarter + 6.0), cy, quarter, 38.0];
                        button(
                            ui,
                            &mut self.targets,
                            r,
                            lbl,
                            Action::SetThemeAppearance(mode),
                            active,
                        );
                        self.list_targets
                            .push((r, Action::SetThemeAppearance(mode)));
                    }
                    let wp_toggle_r = [content_x + half + 10.0, cy, quarter, 38.0];
                    let wp_lbl = if self.catalog.config.use_wallpaper_background {
                        "Live BG: On"
                    } else {
                        "Live BG: Off"
                    };
                    button(
                        ui,
                        &mut self.targets,
                        wp_toggle_r,
                        wp_lbl,
                        Action::ToggleWallpaperBackground,
                        self.catalog.config.use_wallpaper_background,
                    );
                    self.list_targets
                        .push((wp_toggle_r, Action::ToggleWallpaperBackground));
                    let wp_pick_r = [content_x + half + 10.0 + quarter + 6.0, cy, quarter, 38.0];
                    button(
                        ui,
                        &mut self.targets,
                        wp_pick_r,
                        "Wallpapers",
                        Action::OpenWallpapers,
                        false,
                    );
                    self.list_targets.push((wp_pick_r, Action::OpenWallpapers));
                }
                cy += 50.0;
                // 2a. Winter Event: the one weather switch. On is snow over whatever background
                // is below it; off is the launcher exactly as it was before the event.
                if cy + 52.0 >= list_top && cy <= list_bottom {
                    let winter = self.catalog.config.winter_event;
                    ui.rounded(content_x, cy, content_w, 46.0, 12.0, my3_card_bg());
                    ui.border(content_x, cy, content_w, 46.0, 12.0, my3_card_border());
                    ui.rounded(content_x + 10.0, cy + 8.0, 30.0, 30.0, 15.0,
                        color::with_alpha(0xF2FAFF, if winter { 0.30 } else { 0.10 }));
                    ui.text(Face::SemiBold, 15.0, content_x + 16.0, cy + 14.0,
                        if winter { 0xF2FAFF } else { my3_muted() }, "❄");
                    ui.text(Face::Medium, 12.5, content_x + 50.0, cy + 8.0, my3_text(),
                        "Winter Event");
                    ui.text(Face::Regular, 10.5, content_x + 50.0, cy + 25.0, my3_muted(),
                        &ui.fit_text(Face::Regular, 10.5,
                            "Snow over the launcher. Off keeps it normal, with no snow at all",
                            (content_w - 190.0).max(80.0)));
                    let w_r = [content_x + content_w - 128.0, cy + 8.0, 118.0, 30.0];
                    button(ui, &mut self.targets, w_r,
                        if winter { "❄ On" } else { "❄ Off" },
                        Action::ToggleWinterEvent, winter);
                    self.list_targets.push((w_r, Action::ToggleWinterEvent));
                }
                cy += 56.0;
                if cy + 44.0 >= list_top && cy <= list_bottom {
                    let fifth = (content_w - 24.0) / 5.0;
                    let theme_bg_active = !self.catalog.config.use_wallpaper_background;
                    for (i, (lbl, bmode, active)) in [
                        (
                            "Solid BG",
                            BackgroundMode::Solid,
                            theme_bg_active && theme_cfg.background_mode == BackgroundMode::Solid,
                        ),
                        (
                            "Gradient BG",
                            BackgroundMode::Gradient,
                            theme_bg_active
                                && theme_cfg.background_mode == BackgroundMode::Gradient,
                        ),
                        (
                            "Horizon BG",
                            BackgroundMode::Horizon,
                            theme_bg_active && theme_cfg.background_mode == BackgroundMode::Horizon,
                        ),
                        (
                            "Nightly BG",
                            BackgroundMode::Nightly,
                            theme_bg_active && theme_cfg.background_mode == BackgroundMode::Nightly,
                        ),
                        (
                            "Custom GIF",
                            BackgroundMode::Custom,
                            theme_bg_active && theme_cfg.background_mode == BackgroundMode::Custom,
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = [content_x + i as f32 * (fifth + 6.0), cy, fifth, 38.0];
                        button(
                            ui,
                            &mut self.targets,
                            r,
                            lbl,
                            Action::SetThemeBackgroundMode(bmode),
                            active,
                        );
                        self.list_targets
                            .push((r, Action::SetThemeBackgroundMode(bmode)));
                    }
                }
                cy += 50.0;

                // 2b. Global UI Opacity Control
                if cy + 62.0 >= list_top && cy <= list_bottom {
                    let op_val = theme_cfg.ui_opacity.clamp(0.10, 1.0);
                    let op_frac = ((op_val - 0.10) / 0.90).clamp(0.0, 1.0);
                    let op_str = format!("{:.0}%", op_val * 100.0);
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        cy,
                        content_w,
                        58.0,
                        "UI Opacity",
                        "Adjust transparency across the entire UI interface layout",
                        SettingControl::Slider {
                            value_label: &op_str,
                            fraction: op_frac,
                            minus_action: Action::UiOpacityDelta(-1),
                            plus_action: Action::UiOpacityDelta(1),
                        },
                    );
                }
                cy += 68.0;

                // 3. Preset Themes Grid (8 Presets: 2 rows x 4 columns on wide, or 4 rows x 2 columns on compact)
                ui.text(
                    Face::SemiBold,
                    12.5,
                    content_x,
                    cy,
                    my3_accent(),
                    "PRESET THEMES",
                );
                // The shelf is the same presets with room to show them; the grid above is the
                // quick row, this is the page.
                let shelf_r = [content_x, cy - 6.0, content_w.min(200.0), 22.0];
                if shelf_r[1] + shelf_r[3] >= list_top && shelf_r[1] <= list_bottom {
                    ui.text(Face::Medium, 10.5, shelf_r[0], shelf_r[1] + 4.0, my3_muted(), "Open the shelf ›");
                    self.targets.push((shelf_r, Action::OpenThemeShelf));
                }
                self.list_targets.push((shelf_r, Action::OpenThemeShelf));
                cy += 22.0;
                let p_cols = if compact { 2 } else { 4 };
                let p_gap = 8.0;
                let p_w = (content_w - p_gap * (p_cols as f32 - 1.0)) / p_cols as f32;
                let p_h = 54.0;
                let p_rows = ThemePreset::ALL.len().div_ceil(p_cols);
                for (idx, preset) in ThemePreset::ALL.into_iter().enumerate() {
                    let col = idx % p_cols;
                    let row = idx / p_cols;
                    let rx = content_x + col as f32 * (p_w + p_gap);
                    let ry = cy + row as f32 * (p_h + p_gap);
                    let r = [rx, ry, p_w, p_h];
                    let active = theme_cfg.preset == preset;
                    self.list_targets
                        .push((r, Action::SelectThemePreset(preset)));
                    if ry + p_h >= list_top && ry <= list_bottom {
                        ui.rounded(
                            rx,
                            ry,
                            p_w,
                            p_h,
                            12.0,
                            if active {
                                my3_nav_active()
                            } else {
                                my3_card_bg()
                            },
                        );
                        ui.stroke_rounded(
                            rx,
                            ry,
                            p_w,
                            p_h,
                            12.0,
                            if active { 1.8 } else { 1.0 },
                            if active {
                                my3_accent()
                            } else {
                                my3_card_border()
                            },
                        );
                        let (p_bg, _, p_acc, _, _, _, _) = preset.palette_rgb();
                        ui.rounded(rx + 10.0, ry + 11.0, 16.0, 16.0, 8.0, color::hex(p_bg, 255));
                        ui.stroke_rounded(
                            rx + 10.0,
                            ry + 11.0,
                            16.0,
                            16.0,
                            8.0,
                            1.2,
                            color::hex(p_acc, 255),
                        );
                        ui.rounded(
                            rx + 20.0,
                            ry + 15.0,
                            12.0,
                            12.0,
                            6.0,
                            color::hex(p_acc, 255),
                        );
                        let fit_lbl = ui.fit_text(Face::SemiBold, 11.8, preset.label(), p_w - 42.0);
                        ui.text(
                            Face::SemiBold,
                            11.8,
                            rx + 36.0,
                            ry + 8.0,
                            my3_text(),
                            &fit_lbl,
                        );
                        let fit_sub =
                            ui.fit_text(Face::Regular, 9.5, preset.subtitle(), p_w - 20.0);
                        ui.text(
                            Face::Regular,
                            9.5,
                            rx + 10.0,
                            ry + 31.0,
                            my3_muted(),
                            &fit_sub,
                        );
                        if let Some(c) = ui.clip_rect(r) {
                            self.targets.push((c, Action::SelectThemePreset(preset)));
                        }
                    }
                }
                cy += p_rows as f32 * (p_h + p_gap) + 8.0;

                // 4. Custom Accent Color Swatches + Hex Input
                ui.text(
                    Face::SemiBold,
                    12.5,
                    content_x,
                    cy,
                    my3_accent(),
                    "CUSTOM ACCENT COLOR",
                );
                cy += 22.0;
                if cy + 52.0 >= list_top && cy <= list_bottom {
                    ui.rounded(content_x, cy, content_w, 50.0, 12.0, my3_card_bg());
                    ui.border(content_x, cy, content_w, 50.0, 12.0, my3_card_border());
                    let sw_size = 30.0;
                    let sw_gap = 8.0;
                    for (i, (rgb, hex_str, _name)) in THEME_ACCENT_SWATCHES.into_iter().enumerate()
                    {
                        let sx = content_x + 12.0 + i as f32 * (sw_size + sw_gap);
                        if sx + sw_size > content_x + content_w - 134.0 {
                            break;
                        }
                        let sr = [sx, cy + 10.0, sw_size, sw_size];
                        let is_sel = theme_cfg.custom_accent_hex.eq_ignore_ascii_case(hex_str);
                        ui.rounded(sr[0], sr[1], sr[2], sr[3], 15.0, color::hex(rgb, 255));
                        if is_sel {
                            ui.stroke_rounded(
                                sr[0] - 2.0,
                                sr[1] - 2.0,
                                sr[2] + 4.0,
                                sr[3] + 4.0,
                                17.0,
                                2.0,
                                my3_text(),
                            );
                        }
                        if let Some(c) = ui.clip_rect(sr) {
                            self.targets.push((c, Action::SelectAccentSwatch(rgb)));
                            self.list_targets.push((c, Action::SelectAccentSwatch(rgb)));
                        }
                    }
                    let hex_btn_r = ui.text_field(
                        content_x + content_w - 126.0,
                        cy + 5.0,
                        114.0,
                        40.0,
                        "ACCENT HEX",
                        &theme_cfg.custom_accent_hex,
                        "#9A7BFF",
                        self.catalog.editing == Some("theme_accent"),
                    );
                    if let Some(c) = ui.clip_rect(hex_btn_r) {
                        self.targets.push((c, Action::Field("theme_accent")));
                    }
                    self.list_targets
                        .push((hex_btn_r, Action::Field("theme_accent")));
                }
                cy += 62.0;

                // 5. Custom Background & Surface Colors
                ui.text(
                    Face::SemiBold,
                    12.5,
                    content_x,
                    cy,
                    my3_accent(),
                    "CUSTOM SOLID BACKGROUND & SURFACE COLORS",
                );
                cy += 22.0;
                if cy + 52.0 >= list_top && cy <= list_bottom {
                    ui.rounded(content_x, cy, content_w, 50.0, 12.0, my3_card_bg());
                    ui.border(content_x, cy, content_w, 50.0, 12.0, my3_card_border());
                    let bg_swatches = if resolved.is_light {
                        THEME_BG_SWATCHES_LIGHT
                    } else {
                        THEME_BG_SWATCHES_DARK
                    };
                    let sw_size = 30.0;
                    let sw_gap = 8.0;
                    for (i, (rgb, hex_str, _name)) in bg_swatches.into_iter().enumerate() {
                        let sx = content_x + 12.0 + i as f32 * (sw_size + sw_gap);
                        if sx + sw_size > content_x + content_w - 238.0 {
                            break;
                        }
                        let sr = [sx, cy + 10.0, sw_size, sw_size];
                        let is_sel = theme_cfg.custom_bg_hex.eq_ignore_ascii_case(hex_str);
                        ui.rounded(sr[0], sr[1], sr[2], sr[3], 15.0, color::hex(rgb, 255));
                        ui.stroke_rounded(
                            sr[0],
                            sr[1],
                            sr[2],
                            sr[3],
                            15.0,
                            if is_sel { 2.0 } else { 1.0 },
                            if is_sel { my3_accent() } else { my3_border() },
                        );
                        if let Some(c) = ui.clip_rect(sr) {
                            self.targets.push((c, Action::SelectBgSwatch(rgb)));
                            self.list_targets.push((c, Action::SelectBgSwatch(rgb)));
                        }
                    }
                    let bg_hex_r = ui.text_field(
                        content_x + content_w - 232.0,
                        cy + 5.0,
                        108.0,
                        40.0,
                        "BG HEX",
                        &theme_cfg.custom_bg_hex,
                        "#13111C",
                        self.catalog.editing == Some("theme_bg"),
                    );
                    if let Some(c) = ui.clip_rect(bg_hex_r) {
                        self.targets.push((c, Action::Field("theme_bg")));
                    }
                    self.list_targets
                        .push((bg_hex_r, Action::Field("theme_bg")));

                    let surf_hex_r = ui.text_field(
                        content_x + content_w - 118.0,
                        cy + 5.0,
                        108.0,
                        40.0,
                        "CARD HEX",
                        &theme_cfg.custom_surface_hex,
                        "#1D192B",
                        self.catalog.editing == Some("theme_surface"),
                    );
                    if let Some(c) = ui.clip_rect(surf_hex_r) {
                        self.targets.push((c, Action::Field("theme_surface")));
                    }
                    self.list_targets
                        .push((surf_hex_r, Action::Field("theme_surface")));
                }
                cy += 62.0;

                // 6. Custom Gradient Direction & Color Stops
                ui.text(
                    Face::SemiBold,
                    12.5,
                    content_x,
                    cy,
                    my3_accent(),
                    "CUSTOM GRADIENT DIRECTION & COLOR STOPS",
                );
                cy += 22.0;
                if cy + 44.0 >= list_top && cy <= list_bottom {
                    let dir_w = (content_w - 18.0) * 0.25;
                    for (i, dir) in GradientDirection::ALL.into_iter().enumerate() {
                        let r = [content_x + i as f32 * (dir_w + 6.0), cy, dir_w, 36.0];
                        button(
                            ui,
                            &mut self.targets,
                            r,
                            dir.label(),
                            Action::SetGradientDirection(dir),
                            theme_cfg.gradient_direction == dir,
                        );
                        self.list_targets
                            .push((r, Action::SetGradientDirection(dir)));
                    }
                }
                cy += 44.0;

                if cy + 54.0 >= list_top && cy <= list_bottom {
                    ui.rounded(content_x, cy, content_w, 50.0, 12.0, my3_card_bg());
                    ui.border(content_x, cy, content_w, 50.0, 12.0, my3_card_border());
                    let stop_w = ((content_w - 36.0) / 3.0).max(80.0);
                    for (i, (lbl, hex_val, field_name)) in [
                        (
                            "Stop 1",
                            theme_cfg.gradient_start_hex.as_str(),
                            "theme_grad_start",
                        ),
                        (
                            if theme_cfg.use_three_stops {
                                "Mid Stop"
                            } else {
                                "Mid (Off)"
                            },
                            theme_cfg.gradient_mid_hex.as_str(),
                            "theme_grad_mid",
                        ),
                        (
                            "End Stop",
                            theme_cfg.gradient_end_hex.as_str(),
                            "theme_grad_end",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = ui.text_field(
                            content_x + 8.0 + i as f32 * (stop_w + 8.0),
                            cy + 5.0,
                            stop_w,
                            40.0,
                            lbl,
                            hex_val,
                            "#1A1333",
                            self.catalog.editing == Some(field_name),
                        );
                        if let Some(c) = ui.clip_rect(r) {
                            self.targets.push((c, Action::Field(field_name)));
                        }
                        self.list_targets.push((r, Action::Field(field_name)));
                    }
                }
                cy += 58.0;

                if cy + 44.0 >= list_top && cy <= list_bottom {
                    let half = (content_w - 8.0) * 0.5;
                    let three_r = [content_x, cy, half, 38.0];
                    button(
                        ui,
                        &mut self.targets,
                        three_r,
                        if theme_cfg.use_three_stops {
                            "3-Stop Gradient: Enabled"
                        } else {
                            "2-Stop Gradient (Tap for 3)"
                        },
                        Action::ToggleGradientThreeStops,
                        theme_cfg.use_three_stops,
                    );
                    self.list_targets
                        .push((three_r, Action::ToggleGradientThreeStops));

                    let mid_lbl = format!(
                        "Mid Stop Position: {:.0}%",
                        theme_cfg.gradient_mid_pos * 100.0
                    );
                    let mid_r = [content_x + half + 8.0, cy, half, 38.0];
                    button(
                        ui,
                        &mut self.targets,
                        mid_r,
                        &mid_lbl,
                        Action::StepGradientMidPos(1),
                        false,
                    );
                    self.list_targets
                        .push((mid_r, Action::StepGradientMidPos(1)));
                }

                ui.set_clip(None);
            }
            SettingsCategory::Controls => {
                let studio_offset = 196.0;
                let zalith_studio_available = crate::native_ime::zalith_studio_available();
                let count = 26 + usize::from(zalith_studio_available);
                let max_scroll =
                    (studio_offset + count as f32 * step_y - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let style = touch_cfg.control_style;
                let is_mcpe = style == horizon_client::touch::ControlStyle::Mcpe;
                let is_goy = style == horizon_client::touch::ControlStyle::GoyControl;
                let sys_name = style.label();
                let game_home = self.catalog.config.game_home(&self.home);
                let sys_presets = horizon_client::touch::Settings::list_presets(&game_home, style);
                let preset_label = format!(
                    "{} ({} presets) v",
                    touch_cfg.preset_name,
                    sys_presets.len()
                );
                let preset_sub = format!(
                    "{}  •  controls/{}/{}.json{}",
                    touch_cfg.preset_description,
                    style.storage_subdir(),
                    touch_cfg.preset_id,
                    if touch_cfg.is_default_preset() {
                        " (Protected Default)"
                    } else {
                        ""
                    }
                );
                let editor_title = format!("{} Control Editor", sys_name);
                let editor_sub = match style {
                    horizon_client::touch::ControlStyle::Mcpe => {
                        "Customize MCPE controls with exact Minecraft sprites, size, opacity & alignment"
                    }
                    horizon_client::touch::ControlStyle::GoyControl => {
                        "Customize GoyControl buttons, custom keys, toggle, swipe & pass-through"
                    }
                };
                let preset_row_title = format!("{} Preset Selector", sys_name);
                let copy_title = format!("Copy {} Preset ('{}')", sys_name, touch_cfg.preset_name);
                let copy_btn_label = if self.catalog.editing == Some("profile_name")
                    && self.catalog.config.preset_edit_mode == "copy"
                {
                    "Typing Name..."
                } else if self.catalog.editing == Some("profile_desc")
                    && self.catalog.config.preset_edit_mode == "copy"
                {
                    "Typing Desc..."
                } else {
                    "Copy Preset"
                };
                let edit_meta_title = format!("Edit {} Preset Name & Description", sys_name);
                let edit_meta_sub = if touch_cfg.is_default_preset() {
                    "Default layout is protected and cannot be renamed or overwritten; use Copy Preset"
                } else {
                    "Pencil / Edit: rename or update description of the selected user preset"
                };
                let edit_meta_btn = if touch_cfg.is_default_preset() {
                    "Protected"
                } else if self.catalog.editing == Some("profile_name")
                    && self.catalog.config.preset_edit_mode == "edit"
                {
                    "Typing Name..."
                } else if self.catalog.editing == Some("profile_desc")
                    && self.catalog.config.preset_edit_mode == "edit"
                {
                    "Typing Desc..."
                } else {
                    "Edit (Pencil)"
                };

                let mouse_sens = format!("{:.0}%", opts.sensitivity * 200.0);
                let touch_sens = format!("{:.0}%", touch_cfg.sensitivity * 100.0);
                let btn_scale = format!("{:.0}%", touch_cfg.button_scale * 100.0);
                let ptr_size = format!("{:.0}%", touch_cfg.virtual_mouse_pointer_scale * 100.0);
                let gyro_sens = format!("{:.0}%", touch_cfg.gyro_sensitivity * 100.0);
                let touch_sens_frac = ((touch_cfg.sensitivity - 0.20) / 2.30).clamp(0.0, 1.0);
                let btn_scale_frac = ((touch_cfg.button_scale - 0.50) / 1.50).clamp(0.0, 1.0);
                let ptr_size_frac =
                    ((touch_cfg.virtual_mouse_pointer_scale - 0.50) / 1.50).clamp(0.0, 1.0);
                let gyro_sens_frac = ((touch_cfg.gyro_sensitivity - 0.20) / 2.80).clamp(0.0, 1.0);
                let mouse_sens_frac = opts.sensitivity.clamp(0.0, 1.0);
                let scheme_str = touch_cfg.mode.label();
                let zone_str = touch_cfg.joystick_style.move_area.label();
                let invert_y_active = opts.invert_y || touch_cfg.invert_y;
                let sprint_latch_active = opts.toggle_sprint || touch_cfg.sprint_toggle;

                let mut rows: Vec<(&str, &str, SettingControl<'_>)> = vec![
                    (
                        "LAYOUT STUDIO, IMPORT & EXPORT PRESETS",
                        "Material 3 HUD editor, automatic MCPE/GoyControl file importer & location picker export",
                        SettingControl::SectionHeader(sys_name, Icon::MenuEquals),
                    ),
                    (
                        &editor_title,
                        editor_sub,
                        SettingControl::Button(
                            "Customize Controls",
                            Action::OpenControlEditor,
                            true,
                        ),
                    ),
                    (
                        &preset_row_title,
                        &preset_sub,
                        SettingControl::Button(&preset_label, Action::ControlProfileChooser, false),
                    ),
                    (
                        "Import Custom Control from File Manager",
                        "Pick a control .json file (Pojav, Zalith, FCL, MCPE, or GoyControl); auto-detects and activates",
                        SettingControl::Button("Import Custom Control", Action::ImportControlProfile, true),
                    ),
                    (
                        "Export Active Control Preset",
                        "Open system File Manager to choose where to save your exported control .json",
                        SettingControl::Button("Export Controls", Action::ExportControlProfile, false),
                    ),
                    (
                        &copy_title,
                        "Duplicate selected layout into a new independent preset (asks to replace if same name)",
                        if self.catalog.editing == Some("profile_name") {
                            SettingControl::TextField {
                                label: "PRESET NAME",
                                value: &self.catalog.config.custom_profile_name,
                                hint: "Enter preset name",
                                active: true,
                                action: Action::Field("profile_name"),
                            }
                        } else {
                            SettingControl::Button(copy_btn_label, Action::CopyActivePreset, false)
                        },
                    ),
                    (
                        &edit_meta_title,
                        edit_meta_sub,
                        if self.catalog.editing == Some("profile_desc") {
                            SettingControl::TextField {
                                label: "DESCRIPTION",
                                value: &self.catalog.config.custom_profile_desc,
                                hint: "Enter preset description",
                                active: true,
                                action: Action::Field("profile_desc"),
                            }
                        } else {
                            SettingControl::Button(
                                edit_meta_btn,
                                Action::EditActivePresetMeta,
                                false,
                            )
                        },
                    ),
                    (
                        "CAMERA LOOK & AIMING SENSITIVITY",
                        "Touch swipe responsiveness, 3D look multiplier, Y-axis inversion & crosshair mode",
                        SettingControl::SectionHeader("CAMERA", Icon::Shaders),
                    ),
                    (
                        "Sensitivity (Touch Look Speed)",
                        "Direct finger drag camera rotation speed multiplier",
                        SettingControl::Slider {
                            value_label: &touch_sens,
                            fraction: touch_sens_frac,
                            minus_action: Action::TouchSensDelta(-0.10),
                            plus_action: Action::TouchSensDelta(0.10),
                        },
                    ),
                    (
                        "3D Camera Base Sensitivity",
                        "Base in-game 3D look sensitivity stored in options.txt",
                        SettingControl::Slider {
                            value_label: &mouse_sens,
                            fraction: mouse_sens_frac,
                            minus_action: Action::MouseSensDelta(-0.05),
                            plus_action: Action::MouseSensDelta(0.05),
                        },
                    ),
                    (
                        "Invert Y-Axis",
                        "Inverts vertical camera look direction for touch and mouse",
                        SettingControl::Toggle(invert_y_active, Action::ToggleInvertY),
                    ),
                    (
                        "Split Touch (Aim & Look)",
                        "Separates aiming and camera look with center crosshair",
                        SettingControl::Toggle(touch_cfg.crosshair(), Action::ToggleSplitControls),
                    ),
                    (
                        "MOVEMENT, HUD SCALE & ERGONOMICS",
                        "On-screen button scale, thumbstick vs D-Pad, active touch zone & haptics",
                        SettingControl::SectionHeader("ERGONOMICS", Icon::Settings),
                    ),
                    (
                        "HUD Button Scale",
                        "Global size multiplier for on-screen touch buttons",
                        SettingControl::Slider {
                            value_label: &btn_scale,
                            fraction: btn_scale_frac,
                            minus_action: Action::ButtonScaleDelta(-0.10),
                            plus_action: Action::ButtonScaleDelta(0.10),
                        },
                    ),
                    (
                        "Movement Control Scheme",
                        "Switch between classic D-Pad buttons and analog thumb joystick",
                        SettingControl::Button(scheme_str, Action::ToggleControlScheme, false),
                    ),
                    (
                        "Joystick Active Touch Zone",
                        "Choose Follow Finger, Mid-Bottom Left, Right Side, or Fixed origin",
                        SettingControl::Button(zone_str, Action::CycleJoystickZone, false),
                    ),
                    (
                        "Left-Handed HUD Mirroring",
                        "Mirrors movement controls to the right side of the screen",
                        SettingControl::Toggle(touch_cfg.left_handed, Action::ToggleLeftHanded),
                    ),
                    (
                        "Toggle Sprint Mode",
                        "Latch sprint on a single tap instead of holding the sprint button",
                        SettingControl::Toggle(sprint_latch_active, Action::ToggleSprintLatch),
                    ),
                    (
                        "Inventory Walk Controls",
                        "Keep movement controls active while inventory or chest screens are open",
                        SettingControl::Toggle(
                            touch_cfg.inventory_controls,
                            Action::ToggleInventoryControls,
                        ),
                    ),
                    (
                        "Auto-Jump",
                        "Automatically jump when walking up 1-block terrain steps",
                        SettingControl::Toggle(opts.auto_jump, Action::ToggleAutoJump),
                    ),
                    (
                        "Haptic Touch Vibration",
                        "Tactile vibration feedback when pressing HUD buttons and breaking blocks",
                        SettingControl::Toggle(touch_cfg.vibrate, Action::ToggleTouchVibrate),
                    ),
                    (
                        "VIRTUAL MOUSE & GYROSCOPE MOTION",
                        "Windows 11 menu cursor scaling and motion-assisted gyroscope aiming",
                        SettingControl::SectionHeader("POINTER & GYRO", Icon::Play),
                    ),
                    (
                        "Authoritative Virtual Mouse",
                        "Enable virtual mouse pointer in menus and on-demand in GoyControl",
                        SettingControl::Toggle(
                            touch_cfg.virtual_mouse_enabled,
                            Action::ToggleVirtualMouseEnabled,
                        ),
                    ),
                    (
                        "Show V+ Overlay Button",
                        "Display the floating V+ Control Hub button in menus and when controls are hidden",
                        SettingControl::Toggle(
                            !touch_cfg.overlay_hidden,
                            Action::ToggleOverlayButton,
                        ),
                    ),
                    (
                        "Virtual Cursor Scale",
                        "Adjust size of the Windows 11 virtual mouse arrow in menus",
                        SettingControl::Slider {
                            value_label: &ptr_size,
                            fraction: ptr_size_frac,
                            minus_action: Action::PointerSizeDelta(-0.10),
                            plus_action: Action::PointerSizeDelta(0.10),
                        },
                    ),
                    (
                        "Gyroscope Aiming",
                        "Tilt your phone for fine bow and crosshair aiming adjustments",
                        SettingControl::Toggle(touch_cfg.gyroscope, Action::ToggleGyro),
                    ),
                    (
                        "Gyroscope Sensitivity",
                        "Fine-tune motion tilt speed when Gyroscope Aiming is enabled",
                        SettingControl::Slider {
                            value_label: &gyro_sens,
                            fraction: gyro_sens_frac,
                            minus_action: Action::GyroSensDelta(-0.10),
                            plus_action: Action::GyroSensDelta(0.10),
                        },
                    ),
                ];

                if zalith_studio_available {
                    rows.insert(4, (
                        "Zalith Control Studio (Experimental)",
                        "Choose a saved Zalith layout to edit; gameplay integration is not available yet",
                        SettingControl::Button("Open Studio", Action::OpenExperimentalZalithStudio, false),
                    ));
                }

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));

                // M3 Expressive Control Engine Hero Selector Cards
                let picker_y = list_top - self.catalog.scroll;
                if picker_y + 66.0 >= list_top && picker_y <= list_bottom {
                    let half_w = (content_w - 10.0) * 0.5;
                    for (i, (title, sub, badge, selected, action)) in [
                        (
                            "MCPE (Default)",
                            "Vanilla touch sprites, D-Pad & thumbstick",
                            "CLASSIC HUD",
                            is_mcpe,
                            Action::SelectControlMode(horizon_client::touch::ControlStyle::Mcpe),
                        ),
                        (
                            "Java like controlls",
                            "Custom multi-bind HUD, macros & pass-through",
                            "PRO OVERLAY",
                            is_goy,
                            Action::SelectControlMode(
                                horizon_client::touch::ControlStyle::GoyControl,
                            ),
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let rx = content_x + i as f32 * (half_w + 10.0);
                        let rect = [rx, picker_y, half_w, 66.0];
                        if let Some(c) = ui.clip_rect(rect) {
                            self.targets.push((c, action));
                        }
                        self.list_targets.push((rect, action));
                        ui.rounded(
                            rx,
                            picker_y,
                            half_w,
                            66.0,
                            18.0,
                            if selected {
                                my3_surface()
                            } else {
                                my3_card_bg()
                            },
                        );
                        ui.border(
                            rx,
                            picker_y,
                            half_w,
                            66.0,
                            18.0,
                            if selected {
                                my3_accent()
                            } else {
                                my3_card_border()
                            },
                        );
                        if selected {
                            ui.rounded(rx + 4.0, picker_y + 12.0, 4.0, 42.0, 2.0, my3_accent());
                        }
                        let rad_x = rx + 16.0;
                        let rad_y = picker_y + 23.0;
                        ui.stroke_rounded(
                            rad_x,
                            rad_y,
                            20.0,
                            20.0,
                            10.0,
                            1.8,
                            if selected { my3_accent() } else { my3_muted() },
                        );
                        if selected {
                            ui.rounded(rad_x + 5.0, rad_y + 5.0, 10.0, 10.0, 5.0, my3_accent());
                        }
                        let chip_w = 78.0;
                        let chip_x = rx + half_w - chip_w - 10.0;
                        ui.rounded(
                            chip_x,
                            picker_y + 10.0,
                            chip_w,
                            20.0,
                            10.0,
                            if selected {
                                my3_accent_soft()
                            } else {
                                my3_surface_high()
                            },
                        );
                        ui.centered_fit(
                            Face::SemiBold,
                            8.5,
                            [chip_x + 4.0, picker_y + 10.0, chip_w - 8.0, 20.0],
                            if selected { my3_accent() } else { my3_muted() },
                            if selected { "ACTIVE" } else { badge },
                        );
                        let text_x = rx + 44.0;
                        let max_w = (half_w - 134.0).max(56.0);
                        let fitted = ui.fit_text(Face::SemiBold, 14.5, title, max_w);
                        ui.text(
                            Face::SemiBold,
                            14.5,
                            text_x,
                            picker_y + 11.0,
                            my3_text(),
                            &fitted,
                        );
                        let sub_max_w = (half_w - 54.0).max(60.0);
                        let fitted_sub = ui.fit_text(Face::Regular, 11.5, sub, sub_max_w);
                        ui.text(
                            Face::Regular,
                            11.5,
                            text_x,
                            picker_y + 36.0,
                            my3_muted(),
                            &fitted_sub,
                        );
                    }
                }

                // Material Design 3 Control Studio Workbench Card (Two-tier: Full-width Header + 3-Button Action Bar)
                let wb_y = list_top + 74.0 - self.catalog.scroll;
                let wb_h = 114.0;
                if wb_y + wb_h >= list_top && wb_y <= list_bottom {
                    ui.rounded(content_x, wb_y, content_w, wb_h, 20.0, my3_surface());
                    ui.border(content_x, wb_y, content_w, wb_h, 20.0, my3_accent());
                    ui.rounded(
                        content_x + 14.0,
                        wb_y + 12.0,
                        42.0,
                        42.0,
                        13.0,
                        my3_accent_soft(),
                    );
                    ui.icon(
                        Icon::Gamepad,
                        content_x + 25.0,
                        wb_y + 23.0,
                        20.0,
                        my3_accent(),
                    );
                    let studio_hdr = format!(
                        "{} Studio  •  Active Preset: {}",
                        sys_name, touch_cfg.preset_name
                    );
                    let hdr_max = (content_w - 82.0).max(120.0);
                    let fitted_hdr = ui.fit_text(Face::SemiBold, 14.0, &studio_hdr, hdr_max);
                    ui.text(
                        Face::SemiBold,
                        14.0,
                        content_x + 66.0,
                        wb_y + 10.0,
                        my3_text(),
                        &fitted_hdr,
                    );
                    let path_tag = format!(
                        "Storage: {}/{}.json  •  {} buttons",
                        style.storage_subdir(),
                        touch_cfg.preset_id,
                        if is_goy {
                            touch_cfg.custom_buttons.len()
                        } else {
                            14 + touch_cfg.custom_buttons.len()
                        }
                    );
                    let fitted_path = ui.fit_text(Face::Regular, 11.2, &path_tag, hdr_max);
                    ui.text(
                        Face::Regular,
                        11.2,
                        content_x + 66.0,
                        wb_y + 30.0,
                        my3_muted(),
                        &fitted_path,
                    );
                    let fitted_desc =
                        ui.fit_text(Face::Regular, 10.8, &touch_cfg.preset_description, hdr_max);
                    ui.text(
                        Face::Regular,
                        10.8,
                        content_x + 66.0,
                        wb_y + 47.0,
                        my3_accent(),
                        &fitted_desc,
                    );

                    // Studio Quick Action Buttons along the bottom row of the Workbench Card
                    let btn_gap = 8.0;
                    let btn_w_sm = ((content_w - 28.0 - 2.0 * btn_gap) / 3.0).max(76.0);
                    let btn_y_wb = wb_y + 68.0;
                    let r_editor = [content_x + 14.0, btn_y_wb, btn_w_sm, 36.0];
                    let r_import = [r_editor[0] + btn_w_sm + btn_gap, btn_y_wb, btn_w_sm, 36.0];
                    let r_export = [r_import[0] + btn_w_sm + btn_gap, btn_y_wb, btn_w_sm, 36.0];
                    for (rect, lbl, act, primary) in [
                        (r_editor, "Open Editor", Action::OpenControlEditor, true),
                        (r_import, "Import JSON", Action::ImportControlProfile, false),
                        (r_export, "Export Save", Action::ExportControlProfile, false),
                    ] {
                        button(ui, &mut self.targets, rect, lbl, act, primary);
                        self.list_targets.push((rect, act));
                    }
                }

                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + studio_offset + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }
                ui.set_clip(None);
            }
            SettingsCategory::Mouse => {
                use horizon_client::touch::CursorIcon;

                let preview_h = 84.0;
                let rows_start = preview_h + 14.0;
                let slider_count = 4;
                let picker_hdr_y = rows_start + slider_count as f32 * step_y + 8.0;
                let cols = if compact { 2 } else { 3 };
                let picker_rows = CursorIcon::ALL.len().div_ceil(cols);
                let picker_card_h = 66.0;
                let picker_gap = 10.0;
                let total_h = picker_hdr_y
                    + 28.0
                    + picker_rows as f32 * (picker_card_h + picker_gap)
                    + 12.0;
                let max_scroll = (total_h - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));

                let py = list_top - self.catalog.scroll;
                if py + preview_h >= list_top && py <= list_bottom {
                    ui.rounded(content_x, py, content_w, preview_h, 18.0, my3_surface());
                    ui.border(content_x, py, content_w, preview_h, 18.0, my3_accent());

                    let box_s = 60.0;
                    let box_x = content_x + 12.0;
                    let box_y = py + (preview_h - box_s) * 0.5;
                    ui.rounded(box_x, box_y, box_s, box_s, 14.0, my3_surface_high());
                    ui.border(box_x, box_y, box_s, box_s, 14.0, my3_card_border());
                    ui.cursor_preview(
                        box_x,
                        box_y,
                        box_s,
                        touch_cfg.virtual_mouse_cursor,
                        touch_cfg.virtual_mouse_pointer_scale,
                        touch_cfg.virtual_mouse_opacity,
                    );

                    let reset_w = 112.0;
                    let reset_r = [
                        content_x + content_w - reset_w - 14.0,
                        py + (preview_h - 36.0) * 0.5,
                        reset_w,
                        36.0,
                    ];
                    let text_x = box_x + box_s + 14.0;
                    let text_max = (reset_r[0] - text_x - 12.0).max(60.0);
                    let title_str = format!("Active Cursor: {}", touch_cfg.virtual_mouse_cursor.label());
                    let fitted_title = ui.fit_text(Face::SemiBold, 15.0, &title_str, text_max);
                    ui.text(Face::SemiBold, 15.0, text_x, py + 17.0, my3_text(), &fitted_title);

                    let stats = format!(
                        "Size {:.0}%  •  Opacity {:.0}%  •  Sensitivity {:.0}%",
                        touch_cfg.virtual_mouse_pointer_scale * 100.0,
                        touch_cfg.virtual_mouse_opacity * 100.0,
                        opts.sensitivity * 100.0,
                    );
                    let fitted_stats = ui.fit_text(Face::Regular, 12.0, &stats, text_max);
                    ui.text(Face::Regular, 12.0, text_x, py + 43.0, my3_muted(), &fitted_stats);

                    button(
                        ui,
                        &mut self.targets,
                        reset_r,
                        "Reset Default",
                        Action::ResetMouseCustomization,
                        false,
                    );
                    self.list_targets.push((reset_r, Action::ResetMouseCustomization));
                }

                let size_lbl = format!("{:.0}%", touch_cfg.virtual_mouse_pointer_scale * 100.0);
                let size_frac =
                    ((touch_cfg.virtual_mouse_pointer_scale - 0.50) / 1.50).clamp(0.0, 1.0);
                let op_lbl = format!("{:.0}%", touch_cfg.virtual_mouse_opacity * 100.0);
                let op_frac = ((touch_cfg.virtual_mouse_opacity - 0.15) / 0.85).clamp(0.0, 1.0);
                let sens_lbl = format!("{:.0}%", opts.sensitivity * 100.0);
                let sens_frac = ((opts.sensitivity - 0.05) / 0.95).clamp(0.0, 1.0);

                let rows: [(&str, &str, SettingControl<'_>); 4] = [
                    (
                        "Cursor Size",
                        "Scale of both the physical mouse pointer and virtual menu cursor (50% - 200%)",
                        SettingControl::Slider {
                            value_label: &size_lbl,
                            fraction: size_frac,
                            minus_action: Action::PointerSizeDelta(-0.10),
                            plus_action: Action::PointerSizeDelta(0.10),
                        },
                    ),
                    (
                        "Cursor Opacity",
                        "Transparency of the in-game & launcher custom cursor (15% - 100%)",
                        SettingControl::Slider {
                            value_label: &op_lbl,
                            fraction: op_frac,
                            minus_action: Action::PointerOpacityDelta(-0.05),
                            plus_action: Action::PointerOpacityDelta(0.05),
                        },
                    ),
                    (
                        "Mouse Look Sensitivity",
                        "Camera turn speed for physical mouse and trackpad input",
                        SettingControl::Slider {
                            value_label: &sens_lbl,
                            fraction: sens_frac,
                            minus_action: Action::MouseSensDelta(-0.05),
                            plus_action: Action::MouseSensDelta(0.05),
                        },
                    ),
                    (
                        "Virtual Mouse in Touch Menus",
                        "Show draggable on-screen cursor when using touch controls in menus",
                        SettingControl::Toggle(
                            touch_cfg.virtual_mouse_enabled,
                            Action::ToggleVirtualMouseEnabled,
                        ),
                    ),
                ];

                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + rows_start + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }

                let hdr_y = list_top + picker_hdr_y - self.catalog.scroll;
                if hdr_y + 24.0 >= list_top && hdr_y <= list_bottom {
                    ui.text(
                        Face::SemiBold,
                        12.5,
                        content_x + 4.0,
                        hdr_y + 4.0,
                        my3_accent(),
                        "CURSOR ICON",
                    );
                }

                let grid_y0 = list_top + picker_hdr_y + 28.0 - self.catalog.scroll;
                let gap_x = 12.0;
                let tile_w = (content_w - gap_x * (cols as f32 - 1.0)) / cols as f32;
                for (idx, &icon) in CursorIcon::ALL.iter().enumerate() {
                    let col = idx % cols;
                    let row = idx / cols;
                    let tx = content_x + col as f32 * (tile_w + gap_x);
                    let ty = grid_y0 + row as f32 * (picker_card_h + picker_gap);
                    if ty + picker_card_h < list_top || ty > list_bottom {
                        continue;
                    }
                    let selected = touch_cfg.virtual_mouse_cursor == icon;
                    let rect = [tx, ty, tile_w, picker_card_h];
                    ui.rounded(
                        tx,
                        ty,
                        tile_w,
                        picker_card_h,
                        16.0,
                        if selected { my3_accent_soft() } else { my3_card_bg() },
                    );
                    ui.border(
                        tx,
                        ty,
                        tile_w,
                        picker_card_h,
                        16.0,
                        if selected { my3_accent() } else { my3_card_border() },
                    );
                    let p_box = 44.0;
                    let p_x = tx + 11.0;
                    let p_y = ty + (picker_card_h - p_box) * 0.5;
                    ui.rounded(p_x, p_y, p_box, p_box, 11.0, my3_surface_high());
                    ui.cursor_preview(p_x, p_y, p_box, icon, 1.0, 1.0);

                    let lx = p_x + p_box + 10.0;
                    let lmax = (tile_w - p_box - 28.0).max(40.0);
                    let fitted_lbl = ui.fit_text(Face::SemiBold, 13.5, icon.label(), lmax);
                    ui.text(Face::SemiBold, 13.5, lx, ty + 14.0, my3_text(), &fitted_lbl);
                    let sub_lbl = if selected { "Active" } else { "Tap to equip" };
                    ui.text(
                        Face::Regular,
                        11.5,
                        lx,
                        ty + 36.0,
                        if selected { my3_accent() } else { my3_muted() },
                        sub_lbl,
                    );

                    if let Some(c) = ui.clip_rect(rect) {
                        self.targets.push((c, Action::SelectCursorIcon(icon)));
                    }
                    self.list_targets.push((rect, Action::SelectCursorIcon(icon)));
                }

                ui.set_clip(None);
            }
            SettingsCategory::Experimental => {
                let c = &self.catalog.config;
                let count = 9;
                let max_scroll = (count as f32 * step_y - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let active_mode_badge = if c.super_perf_mode {
                    "Super Perf Active"
                } else if c.battery_perf_mode {
                    "Battery Saver Active"
                } else if c.max_fps_mode {
                    "260 FPS Uncapped"
                } else {
                    "Balanced Default"
                };

                let rows: [(&str, &str, SettingControl<'_>); 9] = [
                    (
                        "PERFORMANCE PROFILES & GPU PIPELINE",
                        "Hardware-tuned presets for Mali-G52 / Adreno GPUs and high-refresh displays",
                        SettingControl::SectionHeader(active_mode_badge, Icon::Flask),
                    ),
                    (
                        "Super Performance Mode",
                        "Aggressive chunk culling, fast clouds, minimal particles & Vulkan batching",
                        SettingControl::Toggle(c.super_perf_mode, Action::ToggleSuperPerf),
                    ),
                    (
                        "Battery Performance Mode",
                        "Caps framerate to 60 FPS with VSync and reduces background worker wakeups",
                        SettingControl::Toggle(c.battery_perf_mode, Action::ToggleBatteryPerf),
                    ),
                    (
                        "Max FPS Mode (Uncapped 260 FPS)",
                        "Disables VSync, unlocks framerate ceiling and requests maximum display Hz",
                        SettingControl::Toggle(c.max_fps_mode, Action::ToggleMaxFpsMode),
                    ),
                    (
                        "LOW-LATENCY INPUT, STREAMING & SCHEDULER",
                        "Direct touch dispatch, 4 MiB chunk upload budget boost & Android ADPF thermal hints",
                        SettingControl::SectionHeader("Engine Tuning", Icon::Gear),
                    ),
                    (
                        "Zero-Latency Touch Pipeline",
                        "Bypasses redundant pointer filtering for instant camera & virtual mouse response",
                        SettingControl::Toggle(
                            c.zero_latency_touch,
                            Action::ToggleZeroLatencyTouch,
                        ),
                    ),
                    (
                        "Fast Chunk Mesh Upload Boost",
                        "Increases per-frame GPU upload budget to 4 MiB to eliminate movement stutter",
                        SettingControl::Toggle(c.fast_chunk_upload, Action::ToggleFastChunkUpload),
                    ),
                    (
                        "Android ADPF Performance Hints",
                        "Sends real-time CPU thermal & frame-work hints to the Android scheduler",
                        SettingControl::Toggle(
                            c.device.performance_hints,
                            Action::PerformanceHints,
                        ),
                    ),
                    (
                        "Detailed GPU Pass Profiling",
                        "Records per-pass GPU timings in diagnostic reports (adds minor overhead)",
                        SettingControl::Toggle(c.device.gpu_profile, Action::GpuProfile),
                    ),
                ];

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));
                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }
                ui.set_clip(None);
            }
            SettingsCategory::Diagnostics => {
                // Copied so the measured lines below can be built while the rows borrow `c`.
                let c = &self.catalog.config.clone();
                let count = 10;
                let max_scroll = (count as f32 * step_y - (list_bottom - list_top)).max(0.0);
                self.catalog.scroll = self.catalog.scroll.clamp(0.0, max_scroll);
                self.list_view = Some([list_top, list_bottom, max_scroll]);

                let has_err = self.home.join("android-error.txt").is_file();
                let health_badge = if has_err {
                    "Crash Log Recorded"
                } else {
                    "Runtime Healthy"
                };

                // The launcher's own frame, measured while the page is being drawn. This is the
                // readout the player can check the Performance switches against.
                let fps_line = horizon_client::launcher_profile::fps_text(
                    self.anim.frame_window.fps(),
                );
                let frame_line = horizon_client::launcher_profile::frame_text(
                    self.anim.frame_window.mean_ms(),
                    self.anim.frame_window.p95_ms(),
                );
                let tier_line = if c.launcher_auto_perf {
                    format!("Auto: {}", self.anim.tier.label())
                } else {
                    "Auto: off".to_owned()
                };
                let auto_sub = if c.launcher_auto_perf {
                    self.anim.tier.detail()
                } else {
                    "Every effect is the player's own choice; the launcher never steps anything down."
                };

                let rows: [(&str, &str, SettingControl<'_>); 10] = [
                    (
                        "RUNTIME HEALTH & CRASH DIAGNOSTICS",
                        "Live engine summary, shader/Vulkan health check, crash logs & ZIP bundle export",
                        SettingControl::SectionHeader(health_badge, Icon::Terminal),
                    ),
                    (
                        "Inspect logs & device summary",
                        "Open interactive Diagnostics & Runtime Health Summary dialog",
                        SettingControl::Button("View Summary", Action::Logs, true),
                    ),
                    (
                        "Export diagnostic report (.zip)",
                        "Packages logs and device info into a local ZIP for troubleshooting",
                        SettingControl::Button("Export ZIP", Action::ExportDiagnostics, false),
                    ),
                    (
                        "LAUNCHER FRAME HEALTH",
                        "This window's own redraw cost, measured while it is drawing",
                        SettingControl::SectionHeader(&tier_line, Icon::Monitor),
                    ),
                    (
                        "Launcher frame time",
                        // The subtitle is borrowed, so the composed line lives beside the rows
                        // for the length of the draw.
                        frame_line.as_str(),
                        SettingControl::Button(&fps_line, Action::PerfResetFrames, true),
                    ),
                    (
                        "Auto performance",
                        auto_sub,
                        SettingControl::Toggle(c.launcher_auto_perf, Action::ToggleAutoPerf),
                    ),
                    (
                        "FRAME TELEMETRY & WORLD STORAGE",
                        "JSONL frame-time recorder and direct access to profile world saves",
                        SettingControl::SectionHeader("Telemetry & Saves", Icon::Folder),
                    ),
                    (
                        "Record gameplay performance",
                        "Captures frame-time and chunk-build telemetry during Play (up to 30 min)",
                        SettingControl::Toggle(c.record_performance, Action::RecordPerformance),
                    ),
                    (
                        "Export raw performance data (.jsonl)",
                        "Share or inspect recorded frame telemetry in Android Files",
                        SettingControl::Button("Export JSONL", Action::ExportPerformance, false),
                    ),
                    (
                        "World backup & file manager",
                        "Open worlds folder in system Files to back up or copy saves",
                        SettingControl::Button("World Files", Action::WorldFiles, false),
                    ),
                ];

                ui.set_clip(Some([
                    content_x - 2.0,
                    list_top,
                    content_w + 4.0,
                    (list_bottom - list_top).max(1.0),
                ]));
                for (i, (title, sub, ctrl)) in rows.into_iter().enumerate() {
                    let y = list_top + i as f32 * step_y - self.catalog.scroll;
                    if y + card_h < list_top || y > list_bottom {
                        continue;
                    }
                    draw_setting_card(
                        ui,
                        &mut self.targets,
                        &mut self.list_targets,
                        &mut self.anim,
                        content_x,
                        y,
                        content_w,
                        card_h,
                        title,
                        sub,
                        ctrl,
                    );
                }
                ui.set_clip(None);
            }
            SettingsCategory::About => {
                self.catalog.scroll = 0.0;
                self.list_view = None;

                let installed_ver = crate::updater::installed_version_name();
                let status = crate::updater::get_status();

                // The brand sheet's lockup first: the rainbow V with its plus over the wordmark,
                // the app icon's logo at the top of the page about the app.
                let brand_h = 96.0;
                ui.rounded(content_x, list_top, content_w, brand_h, 16.0, my3_card_bg());
                ui.border(content_x, list_top, content_w, brand_h, 16.0, my3_card_border());
                self.draw_brand_badge(ui, content_x + 18.0, list_top + 20.0, 54.0);

                // Option 1: Check for updates / Download & Install directly in the launcher
                let update_card_h = if matches!(status, crate::updater::UpdateStatus::Downloading { .. }) {
                    112.0
                } else {
                    94.0
                };
                let uc_y = list_top + brand_h + 12.0;
                ui.rounded(content_x, uc_y, content_w, update_card_h, 16.0, my3_card_bg());
                ui.border(content_x, uc_y, content_w, update_card_h, 16.0, my3_card_border());

                ui.rounded(content_x + 18.0, uc_y + 18.0, 44.0, 44.0, 12.0, my3_accent_soft());
                ui.icon(Icon::Download, content_x + 29.0, uc_y + 29.0, 22.0, my3_accent());

                let (btn_lbl, btn_act, btn_enabled) = match &status {
                    crate::updater::UpdateStatus::Checking => {
                        ("Checking...", Action::CheckForUpdates, false)
                    }
                    crate::updater::UpdateStatus::Available(_) => {
                        ("Download Update", Action::TriggerUpdateInstall, true)
                    }
                    crate::updater::UpdateStatus::Downloading { .. } => {
                        ("Downloading...", Action::TriggerUpdateInstall, false)
                    }
                    crate::updater::UpdateStatus::Downloaded { .. } => {
                        ("Install Now", Action::TriggerUpdateInstall, true)
                    }
                    crate::updater::UpdateStatus::Error(_) => {
                        if crate::updater::last_downloaded_path().is_some() {
                            ("Install Now", Action::TriggerUpdateInstall, true)
                        } else if crate::updater::last_release_info().is_some() {
                            ("Retry", Action::TriggerUpdateInstall, true)
                        } else {
                            ("Retry", Action::CheckForUpdates, true)
                        }
                    }
                    crate::updater::UpdateStatus::Idle | crate::updater::UpdateStatus::Dismissed => {
                        if crate::updater::last_release_info().is_some() {
                            ("Download Update", Action::TriggerUpdateInstall, true)
                        } else {
                            ("Check for Updates", Action::CheckForUpdates, true)
                        }
                    }
                };

                let btn_w = if compact { 126.0 } else { 156.0 };
                let btn_h = 36.0;
                let btn_x = content_x + content_w - btn_w - 16.0;
                let btn_y = uc_y + (update_card_h - btn_h) * 0.5;
                let text_x = content_x + 74.0;
                let text_max = (btn_x - text_x - 14.0).max(80.0);

                ui.text(
                    Face::SemiBold,
                    15.5,
                    text_x,
                    uc_y + 18.0,
                    my3_text(),
                    &ui.fit_text(
                        Face::SemiBold,
                        15.5,
                        &format!("Check for Updates  •  v{installed_ver}"),
                        text_max,
                    ),
                );

                let (sub_text, sub_color) = match &status {
                    crate::updater::UpdateStatus::Checking => (
                        "Checking GitHub Releases for the latest Vortex+ update...".to_owned(),
                        my3_muted(),
                    ),
                    crate::updater::UpdateStatus::Available(info) => (
                        format!(
                            "Update available: v{} ({:.1} MB)",
                            info.version,
                            info.size_bytes as f64 / 1_048_576.0
                        ),
                        my3_accent(),
                    ),
                    crate::updater::UpdateStatus::Downloading {
                        progress,
                        downloaded,
                        total,
                    } => (
                        if *total > 0 {
                            format!(
                                "Downloading update... {:.0}% ({:.1} / {:.1} MB)",
                                progress * 100.0,
                                *downloaded as f64 / 1_048_576.0,
                                *total as f64 / 1_048_576.0
                            )
                        } else {
                            format!(
                                "Downloading update... {:.1} MB",
                                *downloaded as f64 / 1_048_576.0
                            )
                        },
                        my3_accent(),
                    ),
                    crate::updater::UpdateStatus::Downloaded { version, .. } => (
                        format!("Vortex+ v{version} downloaded — tap Install Now"),
                        my3_accent(),
                    ),
                    crate::updater::UpdateStatus::Error(err) => (
                        err.clone(),
                        horizon_client::hud::rgba(239, 68, 68, 255),
                    ),
                    crate::updater::UpdateStatus::Idle | crate::updater::UpdateStatus::Dismissed => {
                        if let Some(info) = crate::updater::last_release_info() {
                            (
                                format!(
                                    "Update available: v{} ({:.1} MB)",
                                    info.version,
                                    info.size_bytes as f64 / 1_048_576.0
                                ),
                                my3_accent(),
                            )
                        } else if crate::updater::last_check_up_to_date() {
                            (
                                format!("You're on the latest version (v{installed_ver})."),
                                my3_accent(),
                            )
                        } else {
                            (
                                "Check for new releases and install updates directly here".to_owned(),
                                my3_muted(),
                            )
                        }
                    }
                };
                ui.text(
                    Face::Regular,
                    12.5,
                    text_x,
                    uc_y + 42.0,
                    sub_color,
                    &ui.fit_text(Face::Regular, 12.5, &sub_text, text_max),
                );

                if let crate::updater::UpdateStatus::Downloading { progress, .. } = &status {
                    let bar_y = uc_y + 74.0;
                    let bar_w = text_max;
                    ui.rounded(text_x, bar_y, bar_w, 7.0, 3.5, my3_surface_high());
                    ui.rounded(
                        text_x,
                        bar_y,
                        (bar_w * progress.clamp(0.04, 1.0)).max(7.0),
                        7.0,
                        3.5,
                        my3_accent(),
                    );
                }

                button(
                    ui,
                    &mut self.targets,
                    [btn_x, btn_y, btn_w, btn_h],
                    btn_lbl,
                    btn_act,
                    btn_enabled,
                );
            }
            // Not reachable from the category grid yet.
            SettingsCategory::Overview | SettingsCategory::Account => {}
        }
    }

    pub(super) fn activate(&mut self, events: &ActiveEventLoop) -> Result<()> {
        if self.session_worker.is_some() && self.chooser.is_none() && !self.exit_confirmation {
            return Ok(());
        }
        let (Some(r), Some(gui)) = (&self.renderer, &self.gui) else {
            return Ok(());
        };
        let mut b = HudBatch::new([r.config.width, r.config.height]);
        let ui = Ui::mobile(&gui.atlas, &mut b, (0.0, 0.0));
        let p = self.focus.and_then(|index| self.targets.get(index)).map_or(
            [
                self.cursor.0 as f32 / ui.density,
                self.cursor.1 as f32 / ui.density,
            ],
            |([x, y, w, h], _)| [x + w / 2.0, y + h / 2.0],
        );
        if self.tutorial.active && !self.tutorial.closing {
            self.handle_tutorial_tap(p[0], p[1]);
            return Ok(());
        }
        let action = self
            .targets
            .iter()
            .rev()
            .find(|([x, y, w, h], _)| {
                (*x..*x + *w).contains(&p[0]) && (*y..*y + *h).contains(&p[1])
            })
            .map(|(_, a)| *a);
        if crate::documents::busy() {
            return Ok(());
        }
        if self.catalog.busy()
            && !matches!(
                action,
                Some(
                    Action::PauseCatalogDownload
                        | Action::CancelCatalogDownload
                        | Action::Page(_)
                        | Action::Account
                )
            )
        {
            return Ok(());
        }
        self.feedback = action.map(|action| (action, std::time::Instant::now()));
        self.focus = None;
        if action.is_some() && horizon_client::official_install::ready(&self.home) {
            let settings = self.game_settings();
            let audio = self.audio.get_or_insert_with(|| {
                let mut audio = horizon_client::audio::Audio::new(
                    &self.home.join(".local/horizon-client/26.3"),
                );
                audio.master = settings.volumes[0];
                let mut volumes = settings.volumes;
                volumes[0] = 1.0;
                horizon_client::settings::set_source_volumes(volumes);
                audio
            });
            // The player's own switch for the click sound. `auto` so a page's redraw is not a
            // restarted note; every real press starts its own.
            if self.catalog.config.click_sound {
                audio.play_launcher_click();
            }
        }
        let action = match action {
            Some(Action::ChooserHighlight(idx)) => self
                .chooser
                .as_mut()
                .and_then(|chooser| chooser.highlight_or_confirm(idx)),
            Some(Action::ChooserConfirm) => self
                .chooser
                .as_ref()
                .and_then(|chooser| chooser.confirmed_action()),
            other => other,
        };
        match action {
            Some(Action::PauseInstall) => {
                let next = !self.install_paused.load(Ordering::Relaxed);
                self.install_paused.store(next, Ordering::Relaxed);
            }
            Some(Action::OpenRoadGame) => {
                if self.worker.is_some() {
                    self.auto_launch_after_install = true;
                    self.road_game = Some(super::cross_road::RoadGame::default());
                }
            }
            Some(Action::CloseRoadGame) => self.road_game = None,
            Some(Action::RoadMove(dx, dy)) => {
                if let Some(road) = &mut self.road_game { road.move_by(i32::from(dx), i32::from(dy)); }
            }
            Some(Action::RestartRoadGame) => {
                self.road_game = Some(super::cross_road::RoadGame::default());
            }
            Some(Action::CancelInstall) => {
                self.auto_launch_after_install = false;
                self.road_game = None;
                self.install_cancelled.store(true, Ordering::Relaxed);
                self.install_paused.store(false, Ordering::Relaxed);
                self.catalog.status = "Cancelling game preparation…".into();
            }
            Some(Action::PauseCatalogDownload) => {
                self.catalog.toggle_pause();
            }
            Some(Action::DismissInstallReceipt) => {
                self.catalog.install_receipt = None;
            }
            Some(Action::OpenVortexSettings) => {
                self.catalog.page = Page::Vortex;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
            }
            Some(Action::VortexCard(index)) => {
                let Some(row) = crate::vortex_page::ROWS.get(index as usize).copied() else {
                    return Ok(());
                };
                let home = self.catalog.config.game_home(&self.home);
                let mut settings = crate::vortex_launcher_settings(&home);
                row.apply(&mut settings);
                // Saved at once, to the same file the game reads: the next Play sees it.
                self.catalog.status = match settings.save(&home) {
                    Ok(()) => format!("{}: {}", row.title(), row.value(&settings)),
                    Err(error) => format!("Could not save Vortex Settings: {error}"),
                };
            }
            Some(Action::OpenInstalledFolder(folder)) => {
                // The system Files app shows the real folder, so what "installed" means is
                // something the player can check rather than take on trust.
                let home = self.catalog.config.game_home(&self.home);
                // The receipt's own folder when it is one of the three, its literal name otherwise
                // (a data pack and a world download keep the name they were installed under).
                let dir = home.join(folder);
                let doc = crate::document_store::folder_id(
                    self.catalog.config.profile,
                    match folder {
                        "resourcepacks" => "packs",
                        "shaderpacks" => "shaders",
                        "horizon-mods" | "horizon-native-mods" => "mods",
                        other => other,
                    },
                );
                if !crate::platform::open_documents(&doc) {
                    self.catalog.status = format!(
                        "Open Files and choose Vortex+ › {} to see {}.",
                        dir.file_name().and_then(|n| n.to_str()).unwrap_or(&folder),
                        dir.display()
                    );
                }
            }
            Some(Action::CancelCatalogDownload) => {
                self.catalog.cancel_download();
                self.catalog.install_receipt = None;
            }
            Some(Action::ConfirmExit) => {
                events.exit();
            }
            Some(Action::SettingsCat(cat)) => {
                self.catalog.settings_category = cat;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
            }
            Some(Action::OpenProject(index)) => {
                if let Some(project) = self.catalog.results.get(index).cloned() {
                    self.catalog
                        .open_project_modal(&self.home, project, None, Some(index));
                }
            }
            Some(Action::OpenBundledProject(id)) => {
                if let Some((_, title, desc)) = horizon_client::mod_list::ANDROID_BUNDLED
                    .iter()
                    .find(|(bid, _, _)| *bid == id)
                {
                    let project = crate::browser::Project {
                        source: crate::browser::SourceId::Horizon,
                        id: (*id).to_owned(),
                        slug: (*id).to_owned(),
                        title: (*title).to_owned(),
                        summary: (*desc).to_owned(),
                        author: "Horizon Built-in".into(),
                        downloads: 0,
                        icon: Some(format!(
                            "https://horizon-rust.github.io/horizon-mods/icons/{id}.png"
                        )),
                        page: String::new(),
                        kind: crate::browser::Kind::Mod,
                        license: "MIT / Apache-2.0".into(),
                        game_versions: vec![crate::browser::GAME.into()],
                        loaders: vec!["horizon".into()],
                    };
                    self.catalog
                        .open_project_modal(&self.home, project, Some(id), None);
                }
            }
            Some(Action::CloseProjectModal) => {
                self.catalog.project_modal = None;
                self.catalog.modal_worker = None;
            }
            Some(Action::SelectModalVersion(v_idx)) => {
                if let Some(modal) = &mut self.catalog.project_modal {
                    modal.selected_version = v_idx;
                }
            }
            Some(Action::InstallModalProject) => {
                if let Some((project, idx)) = self.catalog.project_modal.as_ref().map(|m| {
                    (m.project.clone(), m.catalog_index)
                }) {
                    if let Some(idx) = idx
                        && self.catalog.results.get(idx).is_some()
                    {
                        self.catalog.install_receipt = None;
                        self.catalog.install(&self.home, idx);
                    } else if self.catalog.busy() {
                        // Already working on something: say so instead of silently doing nothing.
                        self.catalog.status =
                            "Finish or cancel the install that is running first.".into();
                        return Ok(());
                    } else {
                        // A project that came from a search on another page still installs: the
                        // catalog keeps its own copy rather than requiring it to be in `results`.
                        self.catalog.install_project(&self.home, project);
                        self.catalog.install_receipt = None;
                    }
                }
                if let Some(modal) = self.catalog.project_modal.take() {
                    self.catalog.modal_worker = None;
                    if let Some(id) = modal.bundled_id {
                        self.toggle_bundled_mod(id)?;
                    }
                }
            }
            Some(Action::UiScale) => self.open_chooser(chooser::Kind::UiScale),
            Some(Action::ChooseUiScale(pct)) => {
                self.catalog.config.ui_scale_percent = pct;
                horizon_client::ui_theme::set_ui_scale_percent(pct);
                self.mark_config_dirty();
                self.chooser = None;
                self.catalog.status = format!(
                    "Launcher UI scale set to {}.",
                    self.catalog.config.ui_scale_label()
                );
            }
            // Video settings mutations
            Some(Action::RenderScaleDelta(delta)) => {
                let next_pct = (self.catalog.config.render_scale.percent() as i32 + delta)
                    .clamp(25, 100) as u32;
                let scale = crate::display::RenderScale::new(next_pct);
                self.catalog.config.render_scale = scale;
                self.mark_config_dirty();
                self.modify_game_settings(|s| {
                    s.horizon.resolution_scale = next_pct;
                });
                self.modify_touch_settings(|t| {
                    t.resolution_scale_percent = next_pct;
                });
            }
            Some(Action::RenderDistDelta(delta)) => {
                self.modify_game_settings(|s| {
                    s.render_distance = (s.render_distance + delta).clamp(2, 32);
                });
            }
            Some(Action::SimDistDelta(delta)) => {
                self.modify_game_settings(|s| {
                    s.simulation_distance = (s.simulation_distance + delta).clamp(5, 32);
                });
            }
            Some(Action::FovDelta(delta)) => {
                self.modify_game_settings(|s| {
                    s.fov = (s.fov + delta).clamp(30.0, 110.0);
                });
            }
            Some(Action::CycleMaxFps) => {
                let mut now_uncapped = false;
                self.modify_game_settings(|s| {
                    s.max_fps = match s.max_fps {
                        0..=45 => 60,
                        46..=75 => 90,
                        76..=105 => 120,
                        106..=200 => 260,
                        _ => 30,
                    };
                    if s.max_fps >= 260 {
                        s.vsync = false;
                        s.horizon.present_mode = horizon_client::graphics::PresentMode::Immediate;
                        s.inactivity_fps_limit = "minimized".into();
                        now_uncapped = true;
                    }
                });
                self.catalog.config.max_fps_mode = now_uncapped;
                if now_uncapped {
                    self.catalog.config.battery_perf_mode = false;
                }
                self.mark_config_dirty();
            }
            Some(Action::CycleGraphicsPreset) => {
                self.modify_game_settings(|s| {
                    s.graphics_preset = match s.graphics_preset.as_str() {
                        "fast" => "fancy".into(),
                        "fancy" => "fabulous".into(),
                        _ => "fast".into(),
                    };
                });
            }
            Some(Action::ToggleVsync) => {
                let mut vsync_now = false;
                let mut fps_now = 120;
                self.modify_game_settings(|s| {
                    s.vsync = !s.vsync;
                    vsync_now = s.vsync;
                    fps_now = s.max_fps;
                    s.horizon.present_mode = if s.vsync {
                        horizon_client::graphics::PresentMode::Fifo
                    } else {
                        horizon_client::graphics::PresentMode::Immediate
                    };
                });
                if vsync_now {
                    self.catalog.config.max_fps_mode = false;
                } else if fps_now >= 260 {
                    self.catalog.config.max_fps_mode = true;
                    self.catalog.config.battery_perf_mode = false;
                }
                self.mark_config_dirty();
            }
            Some(Action::ToggleSmoothLighting) => {
                self.modify_game_settings(|s| s.smooth_lighting = !s.smooth_lighting);
            }
            Some(Action::CycleClouds) => {
                self.modify_game_settings(|s| {
                    s.clouds = match s.clouds.as_str() {
                        "false" => "fast".into(),
                        "fast" => "true".into(),
                        _ => "false".into(),
                    };
                });
            }
            Some(Action::ToggleMenuBlur) => {
                self.modify_game_settings(|s| {
                    s.menu_blur = if s.menu_blur > 0 { 0 } else { 4 };
                });
            }
            // Experimental settings mutations
            Some(Action::ToggleSuperPerf) => {
                self.catalog.config.super_perf_mode = !self.catalog.config.super_perf_mode;
                if self.catalog.config.super_perf_mode {
                    self.catalog.config.battery_perf_mode = false;
                    self.catalog.config.renderer = crate::catalog::RendererMode::Vulkan;
                }
                horizon_client::ui_theme::motion::set_reduced_motion(
                    self.catalog.config.super_perf_mode || self.catalog.config.battery_perf_mode,
                );
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.catalog.status = if self.catalog.config.super_perf_mode {
                    "Super Performance Mode enabled: fast chunk culling, minimal particles & Vulkan batching."
                } else {
                    "Super Performance Mode disabled."
                }
                .into();
            }
            Some(Action::ToggleBatteryPerf) => {
                self.catalog.config.battery_perf_mode = !self.catalog.config.battery_perf_mode;
                if self.catalog.config.battery_perf_mode {
                    self.catalog.config.super_perf_mode = false;
                    self.catalog.config.max_fps_mode = false;
                    self.catalog.config.device.display_hz = 60;
                } else if self.catalog.config.device.display_hz == 60 {
                    self.catalog.config.device.display_hz = 0;
                }
                crate::device_runtime::configure(self.catalog.config.device);
                horizon_client::ui_theme::motion::set_reduced_motion(
                    self.catalog.config.super_perf_mode || self.catalog.config.battery_perf_mode,
                );
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.catalog.status = if self.catalog.config.battery_perf_mode {
                    "Battery Performance Mode enabled: 60 FPS cap with VSync and balanced workers."
                } else {
                    "Battery Performance Mode disabled."
                }
                .into();
            }
            Some(Action::ToggleMaxFpsMode) => {
                self.catalog.config.max_fps_mode = !self.catalog.config.max_fps_mode;
                if self.catalog.config.max_fps_mode {
                    self.catalog.config.battery_perf_mode = false;
                    if self.catalog.config.device.display_hz < 120 {
                        self.catalog.config.device.display_hz = 120;
                    }
                } else {
                    if self.catalog.config.device.display_hz == 120 {
                        self.catalog.config.device.display_hz = 0;
                    }
                    self.modify_game_settings(|s| {
                        s.max_fps = 120;
                        s.vsync = true;
                        s.horizon.present_mode = horizon_client::graphics::PresentMode::Auto;
                    });
                }
                crate::device_runtime::configure(self.catalog.config.device);
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.catalog.status = if self.catalog.config.max_fps_mode {
                    "Max FPS Mode enabled: 260 FPS uncapped with VSync disabled and high-refresh requested."
                } else {
                    "Max FPS Mode disabled (balanced 120 FPS default restored)."
                }
                .into();
            }
            Some(Action::ToggleZeroLatencyTouch) => {
                self.catalog.config.zero_latency_touch = !self.catalog.config.zero_latency_touch;
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.catalog.status = if self.catalog.config.zero_latency_touch {
                    "Zero-Latency Touch Pipeline active: zero deadzone on look and virtual mouse."
                } else {
                    "Standard touch pipeline active."
                }
                .into();
            }
            Some(Action::ToggleFastChunkUpload) => {
                self.catalog.config.fast_chunk_upload = !self.catalog.config.fast_chunk_upload;
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.catalog.status = if self.catalog.config.fast_chunk_upload {
                    "Fast Chunk Mesh Upload Boost active."
                } else {
                    "Standard chunk mesh upload active."
                }
                .into();
            }
            // Controls & Control Editor actions
            Some(Action::SelectControlMode(style)) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let mut touch = self.touch_settings();
                touch.switch_control_system(&game_home, style);
                self.invalidate_settings_cache();
                self.catalog.status = format!(
                    "Control Mode set to {} (Active preset: '{}').",
                    style.label(),
                    touch.preset_name
                );
            }
            Some(Action::ActivateStudioPreset(style, idx)) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let mut touch = self.touch_settings();
                let presets = horizon_client::touch::Settings::list_presets(&game_home, style);
                if let Some(meta) = presets.get(idx as usize) {
                    touch.select_preset(&game_home, style, &meta.id);
                    self.invalidate_settings_cache();
                    self.catalog.status = format!(
                        "Activated {} preset '{}'.",
                        style.label(),
                        meta.name
                    );
                }
            }
            Some(Action::DeleteStudioPreset(style, idx)) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let mut touch = self.touch_settings();
                let presets = horizon_client::touch::Settings::list_presets(&game_home, style);
                if let Some(meta) = presets.get(idx as usize) {
                    match touch.delete_preset(&game_home, style, &meta.id) {
                        Ok(()) => {
                            self.invalidate_settings_cache();
                            self.catalog.status = format!(
                                "Deleted {} preset '{}'.",
                                style.label(),
                                meta.name
                            );
                        }
                        Err(e) => {
                            self.catalog.status = format!("Could not delete preset: {e}");
                        }
                    }
                }
            }
            Some(Action::OpenControlEditor) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let mut tc = horizon_client::touch::TouchControls::default();
                tc.settings = horizon_client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                tc.open_editor();
                self.control_editor = Some(tc);
            }
            Some(Action::CloseControlEditor) => {
                if let Some(mut tc) = self.control_editor.take() {
                    let game_home = self.catalog.config.game_home(&self.home);
                    if !tc.settings.is_default_preset() {
                        let _ = tc.settings.save_replace_preset(&game_home);
                    } else {
                        let _ = tc.settings.save_to(&game_home.join("horizon-touch.json"));
                    }
                    self.catalog.status = format!(
                        "Saved {} preset '{}'.",
                        tc.settings.control_style.label(),
                        tc.settings.preset_name
                    );
                }
            }
            Some(Action::ControlProfileChooser) => {
                self.open_chooser(chooser::Kind::ControlProfile);
            }
            Some(Action::ChooseControlProfile(idx)) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let mut touch = self.touch_settings();
                let style = touch.control_style;
                let presets = horizon_client::touch::Settings::list_presets(&game_home, style);
                if let Some(meta) = presets.get(idx as usize) {
                    touch.select_preset(&game_home, style, &meta.id);
                    self.invalidate_settings_cache();
                    self.catalog.status = format!(
                        "Selected {} preset '{}' ({}).",
                        style.label(),
                        meta.name,
                        meta.description
                    );
                }
                self.chooser = None;
            }
            Some(Action::CopyActivePreset) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let touch = horizon_client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                self.catalog.config.preset_edit_mode = "copy".into();
                self.catalog.config.custom_profile_name = format!("{} Copy", touch.preset_name);
                self.catalog.config.custom_profile_desc = touch.preset_description.clone();
                self.catalog.editing = Some("profile_name");
                crate::platform::show(&self.catalog.config.custom_profile_name);
                self.catalog.status = format!(
                    "Step 1/2: Enter new {} preset name and press Enter.",
                    touch.control_style.label()
                );
            }
            Some(Action::EditActivePresetMeta) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let touch = horizon_client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                if touch.is_default_preset() {
                    self.catalog.status = format!(
                        "{} Default preset is protected and cannot be renamed or overwritten. Use 'Copy Preset' to create an editable copy.",
                        touch.control_style.label()
                    );
                } else {
                    self.catalog.config.preset_edit_mode = "edit".into();
                    self.catalog.config.custom_profile_name = touch.preset_name.clone();
                    self.catalog.config.custom_profile_desc = touch.preset_description.clone();
                    self.catalog.editing = Some("profile_name");
                    crate::platform::show(&self.catalog.config.custom_profile_name);
                    self.catalog.status = format!(
                        "Step 1/2: Edit {} preset name and press Enter.",
                        touch.control_style.label()
                    );
                }
            }
            Some(Action::SaveControlProfileAsNew) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let touch = horizon_client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                self.catalog.config.preset_edit_mode = "copy".into();
                self.catalog.config.custom_profile_name = format!("{} Copy", touch.preset_name);
                self.catalog.config.custom_profile_desc = touch.preset_description.clone();
                self.catalog.editing = Some("profile_name");
                crate::platform::show(&self.catalog.config.custom_profile_name);
                self.catalog.status = format!(
                    "Step 1/2: Enter new {} preset name and press Enter.",
                    touch.control_style.label()
                );
            }
            Some(Action::ConfirmReplaceDuplicatePreset) => {
                if let Some((_, name, desc)) = self.catalog.duplicate_preset_confirm.take() {
                    let game_home = self.catalog.config.game_home(&self.home);
                    let mut touch = self.touch_settings();
                    if let Ok(meta) = touch.save_or_replace_preset_by_name(&game_home, &name, &desc)
                    {
                        self.invalidate_settings_cache();
                        self.catalog.status = format!(
                            "Replaced {} preset '{}' (controls/{}/{}.json).",
                            meta.system.label(),
                            meta.name,
                            meta.system.storage_subdir(),
                            meta.id
                        );
                    }
                }
            }
            Some(Action::CancelReplaceDuplicatePreset) => {
                self.catalog.duplicate_preset_confirm = None;
                self.catalog.status = "Cancelled replacing existing control preset.".into();
            }
            Some(Action::ExportControlProfile) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let touch = horizon_client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                let clean = horizon_client::touch::Settings::sanitize_profile_name(&touch.preset_id);
                let suggested_name = format!("horizon-controls-{clean}.json");
                if let Ok(saved_path) = touch.export_profile(&self.home, &game_home, &touch.preset_id) {
                    self.catalog.fm_clipboard = Some((vec![saved_path], false));
                }
                match serde_json::to_vec_pretty(&touch) {
                    Ok(bytes) => {
                        match crate::documents::begin_control_export(
                            game_home.clone(),
                            suggested_name.clone(),
                            bytes,
                        ) {
                            Ok(()) => {
                                self.catalog.status = format!(
                                    "Select where to save '{}' (also saved in controls/{}/ and copied to clipboard).",
                                    suggested_name,
                                    touch.control_style.storage_subdir()
                                );
                            }
                            Err(_) => {
                                self.catalog.status = format!(
                                    "Saved '{}' in controls/{}/{}.json and copied to File Manager clipboard.",
                                    suggested_name,
                                    touch.control_style.storage_subdir(),
                                    touch.preset_id
                                );
                            }
                        }
                    }
                    Err(e) => self.catalog.status = e.to_string(),
                }
            }
            Some(Action::ImportControlProfile) => {
                let game_home = self.catalog.config.game_home(&self.home);
                horizon_client::touch::Settings::ensure_system_storage(
                    &game_home,
                    horizon_client::touch::ControlStyle::Mcpe,
                );
                horizon_client::touch::Settings::ensure_system_storage(
                    &game_home,
                    horizon_client::touch::ControlStyle::GoyControl,
                );
                match crate::documents::begin_control_import(game_home) {
                    Ok(()) => {
                        self.catalog.status =
                            "Pick a control .json file. Java layouts are saved separately but cannot be used yet."
                                .into();
                    }
                    Err(err) => {
                        self.catalog.status = err;
                    }
                }
            }
            Some(Action::OpenExperimentalZalithStudio) => {
                let game_home = self.catalog.config.game_home(&self.home);
                let dir = game_home.join("controls/java/zalith");
                let latest = std::fs::read_dir(dir).ok().into_iter().flatten()
                    .filter_map(std::result::Result::ok)
                    .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file())
                        && entry.path().extension().is_some_and(|ext| ext == "json"))
                    .max_by_key(|entry| (entry.metadata().ok().and_then(|m| m.modified().ok()), entry.path()))
                    .map(|entry| entry.path());
                self.catalog.status = match latest {
                    Some(path) if crate::native_ime::open_zalith_studio(&path) =>
                        "Opening experimental Zalith Studio. Saved layouts are not usable in gameplay yet.".into(),
                    Some(_) => "Could not open the experimental Zalith Studio.".into(),
                    None => "Import a Zalith JSON layout first.".into(),
                };
            }
            Some(Action::MouseSensDelta(delta)) => {
                self.modify_game_settings(|s| {
                    s.sensitivity = (s.sensitivity + delta).clamp(0.05, 1.0);
                });
            }
            Some(Action::TouchSensDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.sensitivity = (t.sensitivity + delta).clamp(0.10, 3.0);
                });
            }
            Some(Action::VirtualMouseSpeedDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_sensitivity =
                        (t.virtual_mouse_sensitivity + delta).clamp(0.25, 3.0);
                });
            }
            Some(Action::ButtonScaleDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.button_scale = (t.button_scale + delta).clamp(0.60, 1.60);
                });
            }
            Some(Action::ToggleControlScheme) => {
                self.modify_touch_settings(|t| {
                    t.mode = match t.mode {
                        horizon_client::touch::Mode::Crosshair => horizon_client::touch::Mode::Tap,
                        horizon_client::touch::Mode::Tap => horizon_client::touch::Mode::Dpad,
                        horizon_client::touch::Mode::Dpad => horizon_client::touch::Mode::Crosshair,
                    };
                });
            }
            Some(Action::ToggleSplitControls) => {
                self.modify_touch_settings(|t| t.toggle_split_touch());
            }
            Some(Action::ToggleSprintLatch) => {
                self.modify_touch_settings(|t| t.sprint_toggle = !t.sprint_toggle);
            }
            Some(Action::ToggleLeftHanded) => {
                self.modify_touch_settings(|t| t.left_handed = !t.left_handed);
            }
            Some(Action::ToggleInvertY) => {
                let mut next = false;
                self.modify_game_settings(|s| {
                    s.invert_y = !s.invert_y;
                    next = s.invert_y;
                });
                self.modify_touch_settings(|t| t.invert_y = next);
            }
            Some(Action::ToggleGyro) => {
                self.modify_touch_settings(|t| t.gyroscope = !t.gyroscope);
            }
            Some(Action::GyroSensDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.gyro_sensitivity = (t.gyro_sensitivity + delta).clamp(0.10, 3.0);
                });
            }
            Some(Action::ToggleVirtualMouseEnabled) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_enabled = !t.virtual_mouse_enabled;
                });
            }
            Some(Action::ToggleOverlayButton) => {
                self.modify_touch_settings(|t| {
                    t.overlay_hidden = !t.overlay_hidden;
                    t.overlay_hide_in_menus = false;
                    t.overlay_show_in_gameplay = false;
                    if !t.overlay_hidden {
                        if t.overlay_opacity < 0.35 || !t.overlay_opacity.is_finite() {
                            t.overlay_opacity = 1.0;
                        }
                        if !t.floating_menu_pos[0].is_finite()
                            || !t.floating_menu_pos[1].is_finite()
                            || t.floating_menu_pos[0] < 0.0
                            || t.floating_menu_pos[0] > 0.95
                            || t.floating_menu_pos[1] < 0.0
                            || t.floating_menu_pos[1] > 0.95
                        {
                            t.floating_menu_pos = [0.02, 0.03];
                        }
                    }
                });
            }
            Some(Action::PointerSizeDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_pointer_scale =
                        (t.virtual_mouse_pointer_scale + delta).clamp(0.50, 2.00);
                });
            }
            Some(Action::PointerOpacityDelta(delta)) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_opacity =
                        (t.virtual_mouse_opacity + delta).clamp(0.15, 1.00);
                });
            }
            Some(Action::SelectCursorIcon(icon)) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_cursor = icon;
                });
            }
            Some(Action::ResetMouseCustomization) => {
                self.modify_touch_settings(|t| {
                    t.virtual_mouse_cursor = horizon_client::touch::CursorIcon::Default;
                    t.virtual_mouse_pointer_scale = 1.0;
                    t.virtual_mouse_opacity = 1.0;
                });
            }
            Some(Action::CycleJoystickZone) => {
                self.modify_touch_settings(|t| {
                    t.joystick_style.move_area = t.joystick_style.move_area.next();
                });
            }
            Some(Action::ToggleTouchVibrate) => {
                self.modify_touch_settings(|t| t.vibrate = !t.vibrate);
            }
            Some(Action::ToggleAutoJump) => {
                self.modify_game_settings(|s| s.auto_jump = !s.auto_jump);
            }
            Some(Action::ToggleInventoryControls) => {
                self.modify_touch_settings(|t| t.inventory_controls = !t.inventory_controls);
            }
            Some(Action::Immersive) => {
                self.catalog.config.screen.immersive ^= true;
                self.mark_config_dirty();
                self.configure_screen();
            }
            Some(Action::Cutout) => {
                self.catalog.config.screen.avoid_cutout ^= true;
                self.mark_config_dirty();
                self.configure_screen();
            }
            Some(Action::KeepScreenOn) => {
                self.catalog.config.screen.keep_screen_on ^= true;
                self.mark_config_dirty();
                self.configure_screen();
                self.catalog.status = if self.catalog.config.screen.keep_screen_on {
                    "Keep screen on enabled: display stays awake."
                } else {
                    "Keep screen on disabled."
                }
                .into();
            }
            Some(Action::Aspect) => self.open_chooser(chooser::Kind::Aspect),
            Some(Action::ChooseAspect(aspect)) => {
                self.catalog.config.screen.aspect = aspect;
                self.mark_config_dirty();
                self.configure_screen();
                self.chooser = None;
            }
            Some(Action::CacheBudget) => self.open_chooser(chooser::Kind::CacheBudget),
            Some(Action::ChooseCacheBudget(mib)) => {
                self.catalog.config.cache_budget_mib = mib.min(1024);
                self.mark_config_dirty();
                self.chooser = None;
                self.catalog.status = "Disposable cache budget saved. Applies on next Play; not a total RAM or VRAM limit.".into();
            }
            Some(Action::ToggleBundled(id)) => {
                self.toggle_bundled_mod(id)?;
            }
            Some(Action::GameFiles) => {
                self.catalog.status = if crate::platform::open_documents(crate::document_store::ROOT) {
                    "Game files opened. Worlds, mods, packs, shaders, screenshots and reports are available here."
                } else { "Open system Files > Vortex+." }.into();
            }
            Some(Action::ScreenshotFiles) => {
                let id = crate::document_store::folder_id(self.catalog.config.profile, "screenshots");
                self.catalog.status = if crate::platform::open_documents(&id) {
                    "Screenshots directory opened in Android Files."
                } else { "Open system Files > Vortex+ > Screenshots." }.into();
            }
            Some(Action::WorldFiles) => {
                let id = crate::document_store::folder_id(self.catalog.config.profile, "worlds");
                self.catalog.status = if crate::platform::open_documents(&id) {
                    "Copy a complete world folder to back up or import. Finish copying before Play; never replace an existing world silently."
                } else { "Open system Files > Vortex+ > Worlds. Copy complete world folders while the game is closed." }.into();
            }
            Some(Action::WorkerLimit) => self.open_chooser(chooser::Kind::WorkerLimit),
            Some(Action::ChooseWorkerLimit(limit)) => {
                self.catalog.config.worker_limit = limit.min(64);
                self.mark_config_dirty();
                self.chooser = None;
                self.catalog.status = "Chunk worker ceiling saved. Applies on the next Play; other engine threads are unchanged.".into();
            }
            Some(Action::DisplayHz) => self.open_chooser(chooser::Kind::DisplayHz),
            Some(Action::ChooseDisplayHz(hz)) => {
                self.catalog.config.device.display_hz = hz;
                self.catalog.config.device.sanitize();
                self.mark_config_dirty();
                crate::device_runtime::configure(self.catalog.config.device);
                self.chooser = None;
            }
            Some(Action::PerformanceHints) => {
                self.catalog.config.device.performance_hints ^= true;
                self.catalog.status="ADPF gives Android CPU frame-work hints on supported devices. It does not cap FPS or guarantee a speedup.".into();
                self.mark_config_dirty();
                crate::device_runtime::configure(self.catalog.config.device);
            }
            Some(Action::GpuProfile) => {
                self.catalog.config.device.gpu_profile ^= true;
                self.catalog.status="Detailed GPU profiling records diagnostics and has overhead. Reports remain on this device.".into();
                self.mark_config_dirty();
                crate::device_runtime::configure(self.catalog.config.device);
            }

            Some(Action::ShaderSource(origin)) => {
                self.catalog.config.shader_source = origin;
                self.mark_config_dirty();
                self.catalog.offset = 0;
                self.catalog.scroll = 0.0;
                self.catalog.browse(&self.home);
            }
            Some(Action::ModSource(origin)) => {
                self.catalog.config.mod_source = origin;
                self.mark_config_dirty();
                self.catalog.offset = 0;
                self.catalog.scroll = 0.0;
                self.catalog.browse(&self.home);
            }
            Some(Action::SetCompilerMode(mode)) => {
                self.catalog.compiler_mode = mode;
                self.anim.trigger_page_transition();
            }
            Some(Action::CompilerRunQuery) => {
                crate::platform::hide();
                self.catalog.run_compiler_from_query(&self.home);
            }
            Some(Action::CompilerPortLocal(idx)) => {
                self.catalog.run_compiler_on_local(&self.home, idx);
            }
            Some(Action::OpenFolder(kind)) => {
                crate::platform::hide();
                let rel_dir = match kind {
                    horizon_client::content_files::Kind::Mods => "horizon-mods",
                    horizon_client::content_files::Kind::Packs => "resourcepacks",
                    horizon_client::content_files::Kind::Shaders => "shaderpacks",
                };
                self.catalog.page = crate::catalog::Page::Installed;
                self.catalog.installed_sub_tab = crate::catalog::InstalledSubTab::FileManager;
                self.catalog.fm_navigate(&self.home, rel_dir.to_owned());
                self.anim.trigger_page_transition();
                self.catalog.status = format!("Opened '{rel_dir}' in Profile File Manager.");
            }
            Some(Action::Import(kind)) => {
                crate::platform::hide();
                let home = self.catalog.config.game_home(&self.home);
                if let Err(e) = crate::documents::begin(kind, home) {
                    self.catalog.status = e;
                }
            }
            Some(Action::ToggleSection(i)) => {
                self.catalog.sections[i] = !self.catalog.sections[i];
                self.catalog.scroll = 0.0;
            }
            Some(Action::ToggleLocal(i)) => self.catalog.toggle_local(&self.home, i),
            Some(Action::DeleteLocal(i)) => {
                self.catalog.pending_delete = self.catalog.local.get(i).cloned();
                if let Some(item) = &self.catalog.pending_delete {
                    self.chooser = Some(super::chooser::Chooser::confirm_delete(item.file.clone()));
                }
            }
            Some(Action::ConfirmDeleteLocal) => {
                self.catalog.remove_local(&self.home);
                self.chooser = None;
            }
            Some(Action::Repository) => {
                self.catalog.status = if crate::platform::open_repository() {
                    "Repository opened in browser."
                } else {
                    "No browser available to open the repository."
                }
                .into();
            }
            Some(Action::Discord) => {
                self.catalog.status = if crate::platform::open_url("https://discord.gg/z42KVFr3f")
                {
                    "Discord opened in browser."
                } else {
                    "No browser available to open Discord."
                }
                .into();
            }
            Some(Action::Account) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.login.refresh_status();
                self.login.visible = true;
                self.login.offline = false;
                self.login.ely = false;
                if self.login.signed_in {
                    // Already signed in: open the selector, with the current
                    // Microsoft/Ely.by account called out, instead of asking
                    // the player to choose a provider again.
                    self.login.providers = false;
                    self.login.choosing = true;
                    self.login.account_offset = 0;
                } else {
                    self.login.providers = true;
                    self.login.choosing = false;
                }
            }
            Some(Action::AddAccount) => {
                self.login.choosing = false;
                self.login.providers = true;
                self.login.offline = false;
                self.login.ely = false;
                self.login.visible = true;
            }
            Some(Action::OfflineAccount | Action::MicrosoftAccount) => {
                self.login.providers = false;
                self.login.offline = matches!(action, Some(Action::OfflineAccount));
                self.login.ely = false;
                self.login.choosing = false;
                self.login.visible = true;
            }
            Some(Action::SavedAccounts) => {
                self.login.providers = false;
                self.login.refresh_status();
                self.login.choosing = true;
                self.login.ely = false;
            }
            Some(Action::SavedPage(next)) => {
                if next && self.login.account_offset + 3 < self.login.saved_accounts.len() {
                    self.login.account_offset += 3;
                } else if !next {
                    self.login.account_offset = self.login.account_offset.saturating_sub(3);
                }
            }
            Some(Action::SelectAccount(index)) => {
                let mut accounts = crate::account::Accounts::load();
                if let Some(account) = self.login.saved_accounts.get(index)
                    && accounts.accounts.iter().any(|a| a.key() == account.key())
                {
                    accounts.selected = Some(account.key());
                    accounts.save()?;
                }
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                self.login.refresh_status();
                self.refresh_wardrobe_account();
            }
            Some(Action::SelectOffline) => {
                self.catalog.config.save(&self.home)?;
                self.catalog.editing = None;
                crate::platform::hide();
                self.login.hide();
                let mut accounts = crate::account::Accounts::load();
                accounts.selected = None;
                accounts.save()?;
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                self.login.choosing = false;
                self.login.refresh_status();
                self.refresh_wardrobe_account();
            }
            Some(Action::ElySignIn) => {
                self.login.providers = false;
                self.login.close();
                self.login.ely = true;
                self.login.visible = true;
            }
            Some(Action::SubmitEly) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                if !self.login.pending() {
                    self.login.start_ely();
                }
            }
            Some(Action::CloseLogin) => {
                self.login.hide();
                crate::platform::hide();
                self.catalog.editing = None;
                self.refresh_wardrobe_account();
            }
            Some(Action::DeviceSignIn) => {
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                self.login
                    .start_device(&self.catalog.config.microsoft_client_id);
            }
            Some(Action::CopyLoginCode) => self.login.copy_code(),
            Some(Action::CancelLogin) => {
                self.login.close();
                self.login.visible = true;
            }
            Some(Action::ReviewApp) => self.login.review_app(),
            Some(Action::SignIn) => {
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                self.login.start(&self.catalog.config.microsoft_client_id);
            }
            Some(Action::SignOut) => {
                self.session_ready = false;
                self.prepared_session = None;
                self.session_worker = None;
                self.login.sign_out();
                self.refresh_wardrobe_account();
            }
            Some(Action::LoginLink) => self.login.open_link(),
            Some(Action::Page(page)) => {
                if page == Page::Skins {
                    self.wardrobe.open(
                        &self.catalog.config.name,
                        &self.catalog.config.microsoft_client_id,
                    );
                }
                self.catalog.editing = None;
                self.catalog.project_modal = None;
                self.catalog.modal_worker = None;
                if crate::platform::active() {
                    crate::platform::hide();
                }
                if page == Page::Settings && self.catalog.page == Page::Settings {
                    self.catalog.settings_category = SettingsCategory::Overview;
                }
                self.catalog.page = page;
                self.catalog.scroll = 0.0;
                self.error = None;
                self.catalog.offset = 0;
                if page == Page::Worlds {
                    if self.catalog.world_discover_results.is_empty()
                        && !self.catalog.world_discover_busy
                    {
                        self.catalog.search_discover_worlds();
                    }
                } else if page == Page::Inventory {
                    self.catalog.refresh_worlds(&self.home);
                    self.catalog.refresh_screenshots(&self.home);
                } else if page == Page::Replays {
                    self.catalog.refresh_replays(&self.home);
                }
                self.catalog.browse(&self.home);
                self.sync_discord_presence();
            }
            Some(Action::SetInventorySubTab(tab)) => {
                self.catalog.inventory_sub_tab = tab;
                self.catalog.scroll = 0.0;
                self.catalog.world_inspection = None;
                self.catalog.world_delete_confirm = None;
                self.catalog.server_delete_confirm = None;
                self.catalog.screenshot_delete_confirm = None;
                if tab == crate::catalog::InventorySubTab::World {
                    self.catalog.refresh_worlds(&self.home);
                } else if tab == crate::catalog::InventorySubTab::Screenshot {
                    self.catalog.refresh_screenshots(&self.home);
                }
            }
            Some(Action::RefreshScreenshots) => {
                self.catalog.refresh_screenshots(&self.home);
                self.catalog.status = format!(
                    "Found {} screenshot(s).",
                    self.catalog.screenshots.len()
                );
            }
            Some(Action::ExportScreenshot(idx)) => {
                self.catalog.export_screenshot(idx);
            }
            Some(Action::DeleteScreenshot(idx)) => {
                if self.catalog.screenshot_delete_confirm == Some(idx) {
                    self.catalog.delete_screenshot(&self.home, idx);
                } else {
                    self.catalog.screenshot_delete_confirm = Some(idx);
                    self.catalog.status = "Tap Delete again to remove this screenshot.".into();
                }
            }
            Some(Action::OpenScreenshotsFolder) => {
                let doc = crate::document_store::folder_id(
                    self.catalog.config.profile,
                    "screenshots",
                );
                if !crate::platform::open_documents(&doc) {
                    self.catalog.page = Page::Installed;
                    self.catalog.installed_sub_tab =
                        crate::catalog::InstalledSubTab::FileManager;
                    self.catalog.fm_navigate(&self.home, "screenshots".into());
                }
            }
            Some(Action::RefreshWorlds) => {
                self.catalog.refresh_worlds(&self.home);
                self.catalog.status = format!(
                    "Found {} world(s) and {} server(s).",
                    self.catalog.worlds.len(),
                    self.catalog.servers.len()
                );
            }
            Some(Action::PlayWorld(idx)) => {
                if let Some(w) = self.catalog.worlds.get(idx) {
                    self.pending_world = Some(w.folder.clone());
                    self.action(events)?;
                }
            }
            Some(Action::ContinueLastWorld) => {
                // The world written most recently is the one the player left last (its
                // `level.dat` is the newest in `saves`). Playing it goes through the same Play
                // path as the Worlds page, so the session, the renderer and the launcher's own
                // licence to launch are all unchanged.
                if let Some((name, folder)) = self.newest_world_name() {
                    self.pending_world = Some(folder);
                    self.catalog.status = format!("Continuing {name}…");
                    self.action(events)?;
                } else {
                    self.catalog.page = Page::Worlds;
                    self.catalog.refresh_worlds(&self.home);
                    self.catalog.status =
                        "No world to continue yet: create or import one from Worlds.".into();
                    self.anim.trigger_page_transition();
                }
            }
            Some(Action::InspectWorld(idx)) => {
                self.catalog.scroll = 0.0;
                self.catalog.inspect_world(&self.home, idx);
            }
            Some(Action::CloseWorldInspection) => {
                self.catalog.world_inspection = None;
                self.catalog.scroll = 0.0;
            }
            Some(Action::DeleteWorld(idx)) => {
                if self.catalog.world_delete_confirm == Some(idx) {
                    self.catalog.delete_world(&self.home, idx);
                    self.catalog.world_delete_confirm = None;
                } else {
                    self.catalog.world_delete_confirm = Some(idx);
                    self.catalog.status = "Tap Delete again to permanently remove this world.".into();
                }
            }
            Some(Action::ImportWorldZip) => {
                crate::platform::hide();
                let saves = self.catalog.config.game_home(&self.home).join("saves");
                let _ = std::fs::create_dir_all(&saves);
                if let Err(e) = crate::documents::begin_into_dir(saves) {
                    self.catalog.status = e;
                }
            }
            Some(Action::ImportWorldFolder) => {
                crate::platform::hide();
                let saves = self.catalog.config.game_home(&self.home).join("saves");
                let _ = std::fs::create_dir_all(&saves);
                if let Err(e) = crate::documents::begin_folder_into_dir(saves) {
                    self.catalog.status = e;
                }
            }
            Some(Action::JoinServer(idx)) => {
                if let Some(srv) = self.catalog.servers.get(idx) {
                    self.pending_server = Some(srv.ip.clone());
                    self.action(events)?;
                }
            }
            Some(Action::DeleteServer(idx)) => {
                if self.catalog.server_delete_confirm == Some(idx) {
                    self.catalog.delete_server(&self.home, idx);
                } else {
                    self.catalog.server_delete_confirm = Some(idx);
                    self.catalog.status = "Tap Delete again to remove this server.".into();
                }
            }
            Some(Action::AddServer) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.add_server(&self.home);
            }
            Some(Action::SearchDiscoverWorlds) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.search_discover_worlds();
            }
            Some(Action::InstallDiscoverWorld(idx)) => {
                if !self.catalog.world_discover_busy {
                    self.catalog.install_discover_world(&self.home, idx);
                }
            }
            Some(Action::Play) => self.action(events)?,
            Some(Action::SetReplaysSubTab(tab)) => {
                self.catalog.replays_sub_tab = tab;
                self.catalog.scroll = 0.0;
                self.catalog.replay_delete_confirm = None;
                self.catalog.rendered_replay_delete_confirm = None;
                self.catalog.refresh_replays(&self.home);
            }
            Some(Action::RefreshReplays) => {
                self.catalog.refresh_replays(&self.home);
                self.catalog.status = format!(
                    "Found {} raw replay(s) and {} rendered MP4(s).",
                    self.catalog.replays.len(),
                    self.catalog.rendered_replays.len()
                );
            }
            Some(Action::OpenRawReplaysFolder) => {
                let doc = crate::document_store::folder_id(
                    self.catalog.config.profile,
                    "raw_replays",
                );
                if !crate::platform::open_documents(&doc) {
                    self.catalog.page = Page::Installed;
                    self.catalog.installed_sub_tab =
                        crate::catalog::InstalledSubTab::FileManager;
                    self.catalog.fm_navigate(&self.home, "replays/raw".into());
                }
            }
            Some(Action::OpenRenderedReplaysFolder) => {
                let doc = crate::document_store::folder_id(
                    self.catalog.config.profile,
                    "rendered_replays",
                );
                if !crate::platform::open_documents(&doc) {
                    self.catalog.page = Page::Installed;
                    self.catalog.installed_sub_tab =
                        crate::catalog::InstalledSubTab::FileManager;
                    self.catalog
                        .fm_navigate(&self.home, "replays/rendered".into());
                }
            }
            Some(Action::PlayRenderedReplay(idx)) => {
                if let Some(item) = self.catalog.rendered_replays.get(idx) {
                    let profile = self.catalog.config.profile;
                    let note = crate::screen_record::play_rendered_replay(profile, &item.file_name);
                    if !note.is_empty() {
                        self.catalog.status = note;
                    }
                }
            }
            Some(Action::DeleteRenderedReplay(idx)) => {
                if self.catalog.rendered_replay_delete_confirm == Some(idx) {
                    if let Some(item) = self.catalog.rendered_replays.get(idx) {
                        let name = item.display_name.clone();
                        match horizon_client::replay::delete_rendered_replay(&item.path) {
                            Ok(()) => {
                                self.catalog.refresh_replays(&self.home);
                                self.catalog.status = format!("Deleted rendered replay: {name}");
                            }
                            Err(err) => {
                                self.error = Some(format!("Delete failed: {err}"));
                            }
                        }
                    }
                    self.catalog.rendered_replay_delete_confirm = None;
                } else {
                    self.catalog.rendered_replay_delete_confirm = Some(idx);
                    self.catalog.status =
                        "Tap Delete again to confirm removing this rendered MP4.".into();
                }
            }
            Some(Action::PlayReplay(idx)) => {
                if let Some(item) = self.catalog.replays.get(idx) {
                    self.pending_replay = Some(item.path.clone());
                    self.action(events)?;
                }
            }
            Some(Action::DeleteReplay(idx)) => {
                if self.catalog.replay_delete_confirm == Some(idx) {
                    if let Some(item) = self.catalog.replays.get(idx) {
                        let name = item.display_name.clone();
                        match horizon_client::replay::delete_replay(&item.path) {
                            Ok(()) => {
                                self.catalog.refresh_replays(&self.home);
                                self.catalog.status = format!("Deleted replay: {name}");
                            }
                            Err(err) => {
                                self.error = Some(format!("Delete failed: {err}"));
                            }
                        }
                    }
                    self.catalog.replay_delete_confirm = None;
                } else {
                    self.catalog.replay_delete_confirm = Some(idx);
                    self.catalog.status = "Tap Delete again to confirm removing this .mcpr file.".into();
                }
            }
            Some(Action::ReplayToggleAutoSp) => {
                let game_home = self.catalog.config.game_home(&self.home);
                horizon_client::replay::update_settings(&game_home, |s| {
                    s.auto_record_sp = !s.auto_record_sp
                });
            }
            Some(Action::ReplayToggleAutoMp) => {
                let game_home = self.catalog.config.game_home(&self.home);
                horizon_client::replay::update_settings(&game_home, |s| {
                    s.auto_record_mp = !s.auto_record_mp
                });
            }
            Some(Action::ReplayToggleRecordSelf) => {
                let game_home = self.catalog.config.game_home(&self.home);
                horizon_client::replay::update_settings(&game_home, |s| {
                    s.record_self = !s.record_self
                });
            }
            Some(Action::WardrobeKind(cape)) => {
                self.wardrobe.set_tab(cape);
                self.catalog.scroll = 0.0;
            }
            Some(Action::WardrobeSelect(index)) => self
                .wardrobe
                .select_and_sync(index, &self.catalog.config.microsoft_client_id),
            Some(Action::WardrobeImport) => self.wardrobe.import(),
            Some(Action::WardrobeCloud) => self
                .wardrobe
                .cloud(&self.catalog.config.microsoft_client_id, None),
            Some(Action::WardrobeUpload) => self.wardrobe.cloud(
                &self.catalog.config.microsoft_client_id,
                Some(wardrobe::CloudAction::Upload),
            ),
            Some(Action::WardrobeActivateCape(index)) => self.wardrobe.cloud(
                &self.catalog.config.microsoft_client_id,
                Some(wardrobe::CloudAction::Cape(index)),
            ),
            Some(Action::WardrobeUseCloud) => self.wardrobe.use_cloud(),
            Some(Action::WardrobeModel) => self
                .wardrobe
                .model_and_sync(&self.catalog.config.microsoft_client_id),
            Some(Action::WardrobeRotate(direction)) => {
                self.wardrobe.camera.rotate(-direction as f32 * 25.0, 0.0);
                self.wardrobe.preview();
            }
            Some(Action::WardrobeZoom(inward)) => {
                self.wardrobe
                    .camera
                    .zoom(if inward { 1.15 } else { 1.0 / 1.15 });
                self.wardrobe.preview();
            }
            Some(Action::WardrobeHideCape) => self
                .wardrobe
                .hide_cape_and_sync(&self.catalog.config.microsoft_client_id),
            Some(Action::Search) => {
                crate::platform::hide();
                self.catalog.offset = 0;
                self.catalog.scroll = 0.0;
                self.catalog.search(&self.home);
            }
            Some(Action::FinishNameEdit) => {
                if self.catalog.editing == Some("name") {
                    self.refresh_wardrobe_account();
                }
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.config.touch_name_changed();
                self.catalog.config.save(&self.home)?;
            }
            Some(Action::Field(name)) => {
                if let Some(value) = self.login.field(name) {
                    self.catalog.editing = Some(name);
                    if name == "ely_password" || name == "ely_otp" {
                        crate::platform::show_secret(value);
                    } else {
                        crate::platform::show(value);
                    }
                    return Ok(());
                }
                if name == "render_scale" {
                    self.catalog.render_scale_text =
                        self.catalog.config.render_scale.percent().to_string();
                    self.chooser = None;
                }
                self.catalog.editing = Some(name);
                let initial = match name {
                    "name" => &self.catalog.config.name,
                    "profile_name" => &self.catalog.config.custom_profile_name,
                    "profile_desc" => &self.catalog.config.custom_profile_desc,
                    "server" => &self.catalog.config.server,
                    "render_scale" => &self.catalog.render_scale_text,
                    "client_id" => &self.catalog.config.microsoft_client_id,
                    "theme_bg" => &self.catalog.config.theme.custom_bg_hex,
                    "theme_surface" => &self.catalog.config.theme.custom_surface_hex,
                    "theme_accent" => &self.catalog.config.theme.custom_accent_hex,
                    "theme_grad_start" => &self.catalog.config.theme.gradient_start_hex,
                    "theme_grad_mid" => &self.catalog.config.theme.gradient_mid_hex,
                    "theme_grad_end" => &self.catalog.config.theme.gradient_end_hex,
                    "installed_search" => &self.catalog.installed_query,
                    "compiler_query" => &self.catalog.compiler_query,
                    "fm_rename" | "fm_new_folder" => &self.catalog.fm_input_text,
                    "add_server_name" => &self.catalog.add_server_name,
                    "add_server_ip" => &self.catalog.add_server_ip,
                    "world_search_query" => &self.catalog.world_search_query,
                    "music_query" => &self.catalog.music_query,
                    "skin_online_search" => &self.catalog.skin_online_query,
                    "exclusives_pw" => &self.skin_online.password_input,
                    "music_new_playlist" => &self.catalog.music_new_playlist_name,
                    _ => &self.catalog.query,
                };
                crate::platform::show(initial);
            }
            Some(Action::Install(i)) => {
                // A fresh install replaces the last one's card; the page then shows this job.
                self.catalog.install_receipt = None;
                self.anim.progress_smooth = 0.0;
                self.catalog.install(&self.home, i);
            }
            Some(Action::Next) => {
                let is_horizon_paged = self.catalog.page == Page::Mods
                    || (self.catalog.page == Page::Shaders
                        && self.catalog.config.shader_source
                            == crate::shader_catalog::Origin::Horizon);
                if is_horizon_paged {
                    let bundled_count = if self.catalog.page == Page::Mods {
                        let query = self.catalog.query.trim().to_lowercase();
                        horizon_client::mod_list::ANDROID_BUNDLED
                            .iter()
                            .filter(|(id, title, _)| {
                                query.is_empty()
                                    || id.contains(&query)
                                    || title.to_lowercase().contains(&query)
                            })
                            .count()
                    } else {
                        0
                    };
                    let cat_count = self
                        .catalog
                        .results
                        .iter()
                        .filter(|p| {
                            !(self.catalog.page == Page::Mods
                                && p.source == crate::browser::SourceId::Horizon
                                && horizon_client::mod_list::ANDROID_BUNDLED
                                    .iter()
                                    .any(|(id, _, _)| *id == p.id))
                        })
                        .count();
                    let total = bundled_count + cat_count;
                    if self.catalog.offset + crate::catalog::CATALOG_PAGE_SIZE < total {
                        self.catalog.offset += crate::catalog::CATALOG_PAGE_SIZE;
                        self.catalog.scroll = 0.0;
                        self.catalog.fetch_icons(&self.home);
                    }
                } else if self.catalog.results.len() >= crate::catalog::CATALOG_PAGE_SIZE {
                    self.catalog.offset += crate::catalog::CATALOG_PAGE_SIZE;
                    self.catalog.scroll = 0.0;
                    self.catalog.search(&self.home);
                }
            }
            Some(Action::Previous) => {
                if self.catalog.offset >= crate::catalog::CATALOG_PAGE_SIZE {
                    self.catalog.offset -= crate::catalog::CATALOG_PAGE_SIZE;
                    self.catalog.scroll = 0.0;
                    let is_horizon_paged = self.catalog.page == Page::Mods
                        || (self.catalog.page == Page::Shaders
                            && self.catalog.config.shader_source
                                == crate::shader_catalog::Origin::Horizon);
                    if !is_horizon_paged {
                        self.catalog.search(&self.home);
                    } else {
                        self.catalog.fetch_icons(&self.home);
                    }
                }
            }
            Some(Action::EquipWallpaper(i)) => {
                if self.wallpaper_downloaded.get(i).copied().unwrap_or(false)
                    || crate::wallpapers::is_downloaded(&self.home, i)
                {
                    if i < self.wallpaper_downloaded.len() {
                        self.wallpaper_downloaded[i] = true;
                    }
                    self.equip_wallpaper(i)?;
                } else {
                    if i < self.wallpaper_downloaded.len() {
                        self.wallpaper_downloaded[i] = false;
                    }
                    if self.wallpaper_worker.is_none() {
                        self.begin_wallpaper_download(i);
                    } else if self.wallpaper_downloading != Some(i) {
                        self.wallpaper_queued_download = Some(i);
                        self.wallpaper_status = format!(
                            "Queued {} after current download...",
                            crate::wallpapers::WALLPAPERS[i].name
                        );
                    }
                }
            }
            Some(Action::ClearWallpaper) => {
                crate::native_ime::wallpaper_stop();
                self.catalog.config.custom_wallpaper_path = None;
                self.catalog.config.custom_wallpaper_is_video = false;
                self.custom_photo_rgba = None;
                self.custom_photo_loaded_path = None;
                self.custom_photo_dirty = false;
                self.custom_poster = None;
                self.custom_poster_dirty = false;
                self.bg_poster = None;
                self.bg_poster_dirty = true;
                self.bg_poster_requested = None;
                self.bg_poster_worker = None;
                self.catalog.config.wallpaper_index = None;
                self.catalog.config.use_wallpaper_background = true;
                self.catalog.config.save(&self.home)?;
                self.wallpaper_has_frame = false;
                self.wallpaper_queued_download = None;
                if let Some((base, accent)) =
                    self.wallpaper_preview_palettes[crate::wallpapers::DEFAULT_INDEX]
                {
                    self.wallpaper_color = Some(base);
                    self.wallpaper_accent = Some(accent);
                } else {
                    self.wallpaper_color = None;
                    self.wallpaper_accent = None;
                }
                self.wallpaper_status = "Vortex Valley selected".into();
                self.start_wallpaper();
            }
            Some(Action::UploadCustomWallpaper) => {
                let dir = self.home.join("custom-wallpapers");
                let _ = std::fs::create_dir_all(&dir);
                self.custom_wallpaper_known.clear();
                if let Ok(entries) = std::fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            self.custom_wallpaper_known.insert(p);
                        }
                    }
                }
                match crate::documents::begin_into_dir(dir) {
                    Ok(()) => {
                        self.awaiting_custom_wallpaper = true;
                        self.wallpaper_status = "Choose a photo or video in Android Files...".into();
                    }
                    Err(e) => {
                        self.awaiting_custom_wallpaper = false;
                        self.wallpaper_status = e;
                    }
                }
            }
            Some(Action::UiOpacityDelta(delta)) => {
                let cur = self.catalog.config.theme.ui_opacity.clamp(0.10, 1.0);
                let next = (cur + f32::from(delta) * 0.05).clamp(0.10, 1.0);
                let rounded = (next * 100.0).round() / 100.0;
                self.catalog.config.theme.ui_opacity = rounded;
                self.catalog.config.theme.sanitize();
                let resolved = self.catalog.config.theme.resolve();
                horizon_client::ui_theme::set_active_theme(resolved);
                self.mark_config_dirty();
            }
            Some(Action::OpenWallpapers) => {
                self.wallpapers_open = true;
                self.refresh_wallpaper_downloads();
                self.ensure_wallpaper_previews();
            }
            Some(Action::CloseWallpapers) => {
                self.wallpapers_open = false;
            }
            Some(Action::ToggleHideUi) => {
                self.hide_ui = !self.hide_ui;
            }
            Some(Action::DownloadWallpaper(i)) => {
                if i < crate::wallpapers::WALLPAPERS.len() {
                    if crate::wallpapers::is_downloaded(&self.home, i) {
                        self.wallpaper_downloaded[i] = true;
                        self.equip_wallpaper(i)?;
                    } else if self.wallpaper_worker.is_none() {
                        self.begin_wallpaper_download(i);
                    } else if self.wallpaper_downloading != Some(i) {
                        self.wallpaper_queued_download = Some(i);
                        self.wallpaper_status = format!(
                            "Queued {} after current download...",
                            crate::wallpapers::WALLPAPERS[i].name
                        );
                    }
                }
            }
            Some(Action::SceneGyro(direction)) => {
                self.catalog.config.scene_gyro_sensitivity =
                    (self.catalog.config.scene_gyro_sensitivity as i32 + i32::from(direction) * 25).clamp(0, 300) as u32;
                self.mark_config_dirty();
            }
            Some(Action::Profile) => self.open_chooser(chooser::Kind::Profile),
            Some(Action::Renderer) => self.open_chooser(chooser::Kind::Renderer),
            Some(Action::RenderScale) => self.open_chooser(chooser::Kind::RenderScale),
            Some(Action::ChooseRenderScale(scale)) => {
                let pct = scale.percent();
                self.catalog.config.render_scale = scale;
                self.mark_config_dirty();
                self.chooser = None;
                self.modify_game_settings(|s| {
                    s.horizon.resolution_scale = pct;
                });
                self.modify_touch_settings(|ts| {
                    ts.resolution_scale_percent = pct;
                });
            }
            Some(Action::Orientation) => self.open_chooser(chooser::Kind::Orientation),
            Some(Action::InputHost) => self.open_chooser(chooser::Kind::InputHost),
            Some(Action::ChooseInputHost(mode)) => {
                self.catalog.config.input_host = mode;
                self.mark_config_dirty();
                self.chooser = None;
                crate::configure_input_mode(mode);
            }
            Some(Action::ChooseOrientation(mode)) => {
                self.catalog.config.orientation = mode;
                self.mark_config_dirty();
                self.chooser = None;
                crate::platform::set_orientation(mode);
            }
            Some(Action::ChooseRenderer(mode)) => {
                self.catalog.config.renderer = mode;
                self.mark_config_dirty();
                self.chooser = None;
            }
            Some(Action::ChooseProfile(profile)) => {
                std::fs::create_dir_all(if profile == 0 {
                    self.home.clone()
                } else {
                    self.home
                        .join("profiles")
                        .join(format!("profile-{profile}"))
                })?;
                self.flush_pending_saves(true);
                self.catalog.config.profile = profile;
                self.catalog.config.save(&self.home)?;
                self.invalidate_settings_cache();
                self.catalog.refresh(&self.home);
                self.discord_presence_enabled = self.game_settings().extras.discord_presence;
                self.sync_discord_presence();
                self.chooser = None;
            }
            Some(Action::ChooserHighlight(_)) | Some(Action::ChooserConfirm) => {}
            Some(Action::Dismiss) => {
                self.exit_confirmation = false;
                self.chooser = None;
                if self.session_worker.is_none() {
                    self.session_ready = false;
                    self.prepared_session = None;
                }
            }
            Some(Action::Logs) => {
                self.catalog.status = crate::diagnostics::summary(&self.home);
                if let Ok(error) = std::fs::read_to_string(self.home.join("android-error.txt")) {
                    self.catalog.status = format!(
                        "Last handled error: {}. {}",
                        crate::diagnostics::redact(&error),
                        self.catalog.status
                    );
                }
                self.diagnostics_modal_open = true;
            }
            Some(Action::CloseDiagnosticsSummary) => {
                self.diagnostics_modal_open = false;
            }
            Some(Action::OpenReportsFolder) => {
                self.diagnostics_modal_open = false;
                self.catalog.status = if crate::platform::open_documents("reports") {
                    "Opened Reports folder in system Files.".into()
                } else {
                    "Reports are saved under Vortex+ > Reports.".into()
                };
            }
            Some(Action::ToggleClickSound) => {
                self.catalog.config.click_sound = !self.catalog.config.click_sound;
                self.mark_config_dirty();
                self.catalog.status = if self.catalog.config.click_sound {
                    "Click sound on: buttons make the bubble again."
                } else {
                    "Click sound off: the launcher stays silent."
                }
                .into();
                // Play it once when turning it on, so the choice is audible immediately.
                if self.catalog.config.click_sound
                    && let Some(audio) = self.audio.as_mut()
                {
                    audio.play_launcher_click();
                }
            }
            Some(Action::ToggleWinterEvent) => {
                self.catalog.config.winter_event = !self.catalog.config.winter_event;
                if self.catalog.config.winter_event {
                    self.anim.snow = Some(horizon_client::launcher_fx::Snow::new(
                        self.anim.scene_size[0].max(320.0),
                        self.anim.scene_size[1].max(480.0),
                        SNOW_SEED,
                    ));
                }
                // Off leaves the field where it is, so turning it back on resumes the same fall.
                self.mark_config_dirty();
                self.catalog.status = if self.catalog.config.winter_event {
                    "❄ Winter Event on: snow over the launcher."
                } else {
                    "❄ Winter Event off: the launcher is back to normal."
                }
                .into();
            }
            Some(Action::ToggleAutoPerf) => {
                self.catalog.config.launcher_auto_perf = !self.catalog.config.launcher_auto_perf;
                // Turning Auto off hands every choice back to the player at once: the tier it had
                // settled on stops pacing the launcher in the same frame.
                if !self.catalog.config.launcher_auto_perf {
                    self.anim.tier = horizon_client::launcher_profile::AutoTier::Full;
                }
                self.mark_config_dirty();
                self.catalog.status = if self.catalog.config.launcher_auto_perf {
                    "Auto performance on: the launcher paces itself to this phone.".into()
                } else {
                    "Auto performance off: the launcher no longer steps anything down.".into()
                };
            }
            Some(Action::PerfResetFrames) => {
                // The readout is a measurement, not a setting: this only empties its window.
                self.anim.frame_window.clear();
                self.anim.tier_samples = 0;
                self.anim.tier = horizon_client::launcher_profile::AutoTier::Full;
                self.catalog.status = "Launcher frame meter reset.".into();
            }
            Some(Action::ToggleLauncherAnimations) => {
                self.catalog.config.disable_launcher_animations =
                    !self.catalog.config.disable_launcher_animations;
                horizon_client::ui_theme::motion::set_launcher_animations_disabled(
                    self.catalog.config.disable_launcher_animations,
                );
                self.mark_config_dirty();
                self.catalog.status = if self.catalog.config.disable_launcher_animations {
                    "Launcher animations disabled (instant page & modal transitions)."
                } else {
                    "Launcher animations enabled."
                }
                .into();
            }
            Some(Action::ToggleGameAnimations) => {
                let next = !self.catalog.config.disable_game_animations;
                self.catalog.config.disable_game_animations = next;
                horizon_client::ui_theme::motion::set_game_animations_disabled(next);
                self.mark_config_dirty();
                self.apply_experimental_in_memory();
                self.modify_touch_settings(|t| t.disable_game_animations = next);
                self.catalog.status = if next {
                    "In-game animations disabled (static textures, instant FOV/menus, no view bobbing)."
                } else {
                    "In-game animations enabled."
                }
                .into();
            }
            Some(Action::ToggleGestureControls) => {
                let next = !self.catalog.config.gesture_controls;
                self.catalog.config.gesture_controls = next;
                self.mark_config_dirty();
                self.modify_touch_settings(|t| t.gesture_controls = next);
                self.catalog.status = if next {
                    "Gesture Control is on: no on-screen buttons. Drag to look, drag the left half to walk, tap the world to interact and hold to mine."
                } else {
                    "Gesture Control is off: the touch controls are shown again."
                }
                .into();
            }
            Some(Action::ToggleShaderCompatibility) => {
                let next = !self.catalog.config.shader_compatibility;
                self.catalog.config.shader_compatibility = next;
                horizon_client::android_runtime::configure_shader_compat(next);
                self.mark_config_dirty();
                self.catalog.status = if next {
                    "Mobile Shader Compatibility is on: shader packs use the safe built-in mobile shader."
                } else {
                    "Mobile Shader Compatibility is off: shader packs build their own GPU programs. A pack that cannot compile may close the game."
                }
                .into();
            }
            Some(Action::ToggleDiscordPresence) => {
                let mut next = false;
                self.modify_game_settings(|s| {
                    s.extras.discord_presence = !s.extras.discord_presence;
                    next = s.extras.discord_presence;
                });
                self.discord_presence_enabled = next;
                if next {
                    crate::discord_presence_android::install(false);
                    horizon_client::discord_presence::start(true, false);
                    self.sync_discord_presence();
                    self.catalog.status =
                        "Discord Rich Presence enabled (shows live status & server on Discord)."
                            .into();
                } else {
                    horizon_client::discord_presence::set(
                        horizon_client::discord_presence::Status::Off,
                    );
                    horizon_client::discord_presence::stop();
                    self.catalog.status = "Discord Rich Presence disabled.".into();
                }
            }
            Some(Action::ExportDiagnostics) if self.diagnostic_export.is_none() => {
                let home = self.home.clone();
                let (sender, receiver) = mpsc::channel();
                self.diagnostic_export = Some(receiver);
                self.catalog.status =
                    "Preparing local diagnostic ZIP. No upload; review before sharing.".into();
                std::thread::spawn(move || {
                    let result = crate::diagnostics::export(&home).map(|p| {
                        p.file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    });
                    let _ = sender.send(result);
                });
            }
            Some(Action::ExportDiagnostics) => {}
            Some(Action::RecordPerformance) => {
                self.catalog.config.record_performance = !self.catalog.config.record_performance;
                if !self.catalog.config.record_performance {
                    crate::performance::stop();
                }
                self.mark_config_dirty();
                self.catalog.status = if self.catalog.config.record_performance {
                    "Recording starts on Play. Detailed timings add overhead. Return here to save the report."
                } else { "Performance recording off." }.into();
            }
            Some(Action::ExportPerformance) => {
                self.catalog.status = match crate::performance::export(&self.home) {
                    Ok(()) => "Reports opened in Files. Copy or share a report from there.".into(),
                    Err(e) => e,
                };
            }
            Some(Action::SelectThemePreset(preset)) => {
                self.catalog.config.theme.apply_preset(preset);
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                self.catalog.status = format!("Applied '{}' theme.", preset.label());
            }
            Some(Action::SetThemeAppearance(appearance)) => {
                self.catalog.config.theme.appearance = appearance;
                if self.catalog.config.theme.preset
                    == horizon_client::ui_theme::ThemePreset::DaylightFrost
                    && appearance == horizon_client::ui_theme::ThemeAppearance::Dark
                {
                    self.catalog.config.theme.preset =
                        horizon_client::ui_theme::ThemePreset::VortexNight;
                }
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                self.catalog.status = format!("Switched to {}.", appearance.label());
            }
            Some(Action::SetThemeBackgroundMode(mode)) => {
                let was_custom = !self.catalog.config.use_wallpaper_background
                    && self.catalog.config.theme.background_mode
                        == horizon_client::ui_theme::BackgroundMode::Custom;
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.background_mode = mode;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                self.catalog.status = format!("Background style set to {}.", mode.label());
                // Custom GIF: pick a file the first time, or when Custom is tapped again.
                if mode == horizon_client::ui_theme::BackgroundMode::Custom
                    && (was_custom
                        || !(horizon_client::ui_theme::custom_background_loaded()
                            || custom_background_file_exists(&self.home)))
                {
                    match crate::documents::begin_into_dir(self.home.join("backgrounds")) {
                        Ok(()) => {
                            self.catalog.status =
                                "Choose a GIF for your custom background (photos are ignored)."
                                    .into();
                        }
                        Err(error) => self.catalog.status = error,
                    }
                }
            }
            Some(Action::SetGradientDirection(dir)) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.gradient_direction = dir;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Gradient;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                self.catalog.status = format!("Gradient direction set to {}.", dir.label());
            }
            Some(Action::ToggleGradientThreeStops) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.use_three_stops =
                    !self.catalog.config.theme.use_three_stops;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Gradient;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::StepGradientMidPos(dir)) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                let cur = self.catalog.config.theme.gradient_mid_pos;
                let next = if dir >= 0 {
                    if cur < 0.35 {
                        0.50
                    } else if cur < 0.65 {
                        0.75
                    } else {
                        0.25
                    }
                } else if cur > 0.65 {
                    0.50
                } else {
                    0.25
                };
                self.catalog.config.theme.gradient_mid_pos = next;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Gradient;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::SelectAccentSwatch(rgb)) => {
                self.catalog.config.theme.custom_accent_hex =
                    horizon_client::ui_theme::format_hex_color(rgb);
                self.catalog.config.theme.preset = horizon_client::ui_theme::ThemePreset::Custom;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::SelectBgSwatch(rgb)) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.custom_bg_hex =
                    horizon_client::ui_theme::format_hex_color(rgb);
                self.catalog.config.theme.preset = horizon_client::ui_theme::ThemePreset::Custom;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Solid;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::SelectGradStartSwatch(rgb)) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.gradient_start_hex =
                    horizon_client::ui_theme::format_hex_color(rgb);
                self.catalog.config.theme.preset = horizon_client::ui_theme::ThemePreset::Custom;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Gradient;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::SelectGradEndSwatch(rgb)) => {
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                self.catalog.config.theme.gradient_end_hex =
                    horizon_client::ui_theme::format_hex_color(rgb);
                self.catalog.config.theme.preset = horizon_client::ui_theme::ThemePreset::Custom;
                self.catalog.config.theme.background_mode =
                    horizon_client::ui_theme::BackgroundMode::Gradient;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
            }
            Some(Action::ToggleWallpaperBackground) => {
                self.catalog.config.use_wallpaper_background =
                    !self.catalog.config.use_wallpaper_background;
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                if self.catalog.config.use_wallpaper_background {
                    self.start_wallpaper();
                    self.catalog.status = "Live wallpaper background enabled.".into();
                } else {
                    crate::native_ime::wallpaper_stop();
                    self.wallpaper_has_frame = false;
                    self.catalog.status = format!(
                        "Using {} theme background.",
                        self.catalog.config.theme.background_mode.label()
                    );
                }
            }
            Some(Action::ResetTheme) => {
                self.catalog.config.theme =
                    horizon_client::ui_theme::LauncherThemeConfig::default();
                self.catalog.config.use_wallpaper_background = true;
                self.start_wallpaper();
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.catalog.config.save(&self.home)?;
                self.catalog.status = "Theme reset to classic adaptive glass over live wallpaper.".into();
            }
            Some(Action::SkipIntro) => {
                self.anim.intro_done = true;
            }
            Some(Action::SetInstalledSubTab(tab)) => {
                self.catalog.installed_sub_tab = tab;
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.scroll = 0.0;
                if tab == crate::catalog::InstalledSubTab::FileManager {
                    self.catalog.refresh_fm(&self.home);
                }
                self.anim.trigger_page_transition();
            }
            Some(Action::SetInstalledFilter(filter)) => {
                self.catalog.installed_filter = filter;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
            }
            Some(Action::CycleInstalledSort) => {
                self.catalog.installed_sort = self.catalog.installed_sort.next();
                self.catalog.sort_local_items();
                self.catalog.scroll = 0.0;
            }
            Some(Action::ExportLocal(idx)) => {
                if let Some(item) = self.catalog.local.get(idx).cloned() {
                    let game_home = self.catalog.config.game_home(&self.home);
                    crate::document_store::sync_mods_folder(&game_home);
                    let path = if let Some(bid) = item.file.strip_prefix("builtin:") {
                        game_home.join("horizon-mods").join(format!("{bid}.mod.json"))
                    } else {
                        let direct = game_home.join(&item.file);
                        if direct.exists() {
                            direct
                        } else {
                            game_home.join(item.kind.folder()).join(&item.file)
                        }
                    };
                    if path.is_dir() {
                        match crate::documents::export_folder_prepared(
                            &self.home,
                            self.catalog.config.profile,
                            &path,
                        ) {
                            Ok((zip_path, _, msg)) => {
                                self.catalog.fm_clipboard = Some((vec![zip_path], false));
                                self.catalog.status = msg;
                            }
                            Err(e) => self.catalog.status = e,
                        }
                    } else {
                        self.catalog.fm_clipboard = Some((vec![path.clone()], false));
                        self.catalog.status = match crate::documents::export_file(
                            &self.home,
                            self.catalog.config.profile,
                            &path,
                        ) {
                            Ok(msg) => msg,
                            Err(e) => e,
                        };
                    }
                }
            }
            Some(Action::FmNavigateRoot(rel)) => {
                self.catalog.fm_navigate(&self.home, (*rel).to_owned());
                self.anim.trigger_page_transition();
            }
            Some(Action::FmBreadcrumb(depth)) => {
                if depth == 0 {
                    self.catalog.fm_navigate(&self.home, String::new());
                } else {
                    let target = self
                        .catalog
                        .fm_current_dir
                        .split('/')
                        .filter(|s| !s.is_empty())
                        .take(depth)
                        .collect::<Vec<_>>()
                        .join("/");
                    self.catalog.fm_navigate(&self.home, target);
                }
            }
            Some(Action::FmBack) => {
                let _ = self.catalog.fm_back(&self.home);
            }
            Some(Action::FmForward) => {
                let _ = self.catalog.fm_forward(&self.home);
            }
            Some(Action::FmUp) => {
                self.catalog.fm_up(&self.home);
            }
            Some(Action::FmOpenEntry(idx)) => {
                if let Some(entry) = self.catalog.fm_entries.get(idx).cloned() {
                    if entry.is_dir {
                        self.catalog.fm_navigate(&self.home, entry.rel_path);
                    } else {
                        let game_home = self.catalog.config.game_home(&self.home);
                        match crate::document_store::fm_details(
                            &self.home,
                            &game_home,
                            &entry.rel_path,
                        ) {
                            Ok(details) => {
                                self.catalog.fm_modal =
                                    Some(crate::catalog::FmModal::Details(details));
                            }
                            Err(e) => self.catalog.status = e,
                        }
                    }
                }
            }
            Some(Action::FmToggleSelect(idx)) => {
                if let Some(entry) = self.catalog.fm_entries.get(idx) {
                    let rel = entry.rel_path.clone();
                    if !self.catalog.fm_selected.remove(&rel) {
                        self.catalog.fm_selected.insert(rel);
                    }
                }
            }
            Some(Action::FmSelectAll) => {
                for entry in &self.catalog.fm_entries {
                    self.catalog.fm_selected.insert(entry.rel_path.clone());
                }
            }
            Some(Action::FmClearSelection) => {
                self.catalog.fm_selected.clear();
            }
            Some(Action::FmCopy) => {
                self.catalog.fm_copy_or_cut(&self.home, false);
            }
            Some(Action::FmCut) => {
                self.catalog.fm_copy_or_cut(&self.home, true);
            }
            Some(Action::FmPaste) => {
                self.catalog.fm_paste_here(&self.home);
            }
            Some(Action::FmImportHere) => {
                let game_home = self.catalog.config.game_home(&self.home);
                match crate::document_store::resolve_fm_path(
                    &self.home,
                    &game_home,
                    &self.catalog.fm_current_dir,
                ) {
                    Ok(target_dir) => {
                        if let Err(e) = crate::documents::begin_into_dir(target_dir) {
                            self.catalog.status = e;
                        }
                    }
                    Err(e) => self.catalog.status = e,
                }
            }
            Some(Action::FmImportFolderHere) => {
                let game_home = self.catalog.config.game_home(&self.home);
                match crate::document_store::resolve_fm_path(
                    &self.home,
                    &game_home,
                    &self.catalog.fm_current_dir,
                ) {
                    Ok(target_dir) => {
                        if let Err(e) = crate::documents::begin_folder_into_dir(target_dir) {
                            self.catalog.status = e;
                        }
                    }
                    Err(e) => self.catalog.status = e,
                }
            }
            Some(Action::FmOpenNewFolder) => {
                self.catalog.fm_input_text = "New Folder".into();
                self.catalog.fm_modal = Some(crate::catalog::FmModal::NewFolder);
                self.catalog.editing = Some("fm_new_folder");
                crate::platform::show(&self.catalog.fm_input_text);
            }
            Some(Action::FmSubmitNewFolder) => {
                self.catalog.fm_submit_new_folder(&self.home);
            }
            Some(Action::FmOpenRename(idx)) => {
                if let Some(entry) = self.catalog.fm_entries.get(idx).cloned() {
                    if crate::document_store::is_protected_root_folder(&entry.rel_path) {
                        self.catalog.status =
                            "Built-in profile root folders cannot be renamed.".into();
                    } else {
                        self.catalog.fm_input_text = entry.name;
                        self.catalog.fm_modal = Some(crate::catalog::FmModal::Rename {
                            target_rel: entry.rel_path,
                        });
                        self.catalog.editing = Some("fm_rename");
                        crate::platform::show(&self.catalog.fm_input_text);
                    }
                }
            }
            Some(Action::FmOpenRenameSelected) => {
                if let Some(rel) = self.catalog.fm_selected.iter().next().cloned() {
                    if crate::document_store::is_protected_root_folder(&rel) {
                        self.catalog.status =
                            "Built-in profile root folders cannot be renamed.".into();
                    } else {
                        let cur_name = rel.rsplit_once('/').map_or(rel.as_str(), |(_, n)| n);
                        self.catalog.fm_input_text = cur_name.to_owned();
                        self.catalog.fm_modal =
                            Some(crate::catalog::FmModal::Rename { target_rel: rel });
                        self.catalog.editing = Some("fm_rename");
                        crate::platform::show(&self.catalog.fm_input_text);
                    }
                } else {
                    self.catalog.status = "Select a single file or folder to rename.".into();
                }
            }
            Some(Action::FmSubmitRename) => {
                self.catalog.fm_submit_rename(&self.home);
            }
            Some(Action::FmRequestDeleteSingle(idx)) => {
                if let Some(entry) = self.catalog.fm_entries.get(idx).cloned() {
                    if crate::document_store::is_protected_root_folder(&entry.rel_path) {
                        self.catalog.status =
                            "Built-in profile root folders cannot be deleted.".into();
                    } else {
                        self.catalog.fm_modal = Some(crate::catalog::FmModal::ConfirmDelete {
                            paths: vec![entry.rel_path],
                        });
                    }
                }
            }
            Some(Action::FmRequestDeleteSelected) => {
                if self.catalog.fm_selected.is_empty() {
                    self.catalog.status = "Select one or more items to delete.".into();
                } else {
                    let paths: Vec<String> = self
                        .catalog
                        .fm_selected
                        .iter()
                        .filter(|p| !crate::document_store::is_protected_root_folder(p))
                        .cloned()
                        .collect();
                    if paths.is_empty() {
                        self.catalog.status =
                            "Built-in profile root folders cannot be deleted.".into();
                    } else {
                        self.catalog.fm_modal =
                            Some(crate::catalog::FmModal::ConfirmDelete { paths });
                    }
                }
            }
            Some(Action::FmConfirmDelete) => {
                self.catalog.fm_confirm_delete(&self.home);
            }
            Some(Action::FmOpenDetails(idx)) => {
                if let Some(entry) = self.catalog.fm_entries.get(idx).cloned() {
                    let game_home = self.catalog.config.game_home(&self.home);
                    match crate::document_store::fm_details(&self.home, &game_home, &entry.rel_path)
                    {
                        Ok(details) => {
                            self.catalog.fm_modal = Some(crate::catalog::FmModal::Details(details));
                        }
                        Err(e) => self.catalog.status = e,
                    }
                }
            }
            Some(Action::FmExportSingle(idx)) => {
                self.catalog.fm_modal = None;
                if let Some(entry) = self.catalog.fm_entries.get(idx).cloned() {
                    let game_home = self.catalog.config.game_home(&self.home);
                    match crate::document_store::resolve_fm_path(
                        &self.home,
                        &game_home,
                        &entry.rel_path,
                    ) {
                        Ok(path) => {
                            if path.is_dir() {
                                match crate::documents::export_folder_prepared(
                                    &self.home,
                                    self.catalog.config.profile,
                                    &path,
                                ) {
                                    Ok((zip_path, _, msg)) => {
                                        self.catalog.fm_clipboard = Some((vec![zip_path], false));
                                        self.catalog.status = msg;
                                    }
                                    Err(e) => self.catalog.status = e,
                                }
                            } else {
                                self.catalog.fm_clipboard = Some((vec![path.clone()], false));
                                self.catalog.status = match crate::documents::export_file(
                                    &self.home,
                                    self.catalog.config.profile,
                                    &path,
                                ) {
                                    Ok(msg) => msg,
                                    Err(e) => e,
                                };
                            }
                        }
                        Err(e) => self.catalog.status = e,
                    }
                }
            }
            Some(Action::FmExportSelected) => {
                let target_rel = self.catalog.fm_selected.iter().next().cloned().or_else(|| {
                    (!self.catalog.fm_current_dir.is_empty())
                        .then(|| self.catalog.fm_current_dir.clone())
                });
                if let Some(rel) = target_rel {
                    let game_home = self.catalog.config.game_home(&self.home);
                    match crate::document_store::resolve_fm_path(&self.home, &game_home, &rel) {
                        Ok(path) => {
                            if path.is_dir() {
                                match crate::documents::export_folder_prepared(
                                    &self.home,
                                    self.catalog.config.profile,
                                    &path,
                                ) {
                                    Ok((zip_path, _, msg)) => {
                                        self.catalog.fm_clipboard = Some((vec![zip_path], false));
                                        self.catalog.status = msg;
                                    }
                                    Err(e) => self.catalog.status = e,
                                }
                            } else {
                                self.catalog.fm_clipboard = Some((vec![path.clone()], false));
                                self.catalog.status = match crate::documents::export_file(
                                    &self.home,
                                    self.catalog.config.profile,
                                    &path,
                                ) {
                                    Ok(msg) => msg,
                                    Err(e) => e,
                                };
                            }
                        }
                        Err(e) => self.catalog.status = e,
                    }
                } else {
                    self.catalog.status = "Select a file or folder (or tap Export on any row) to export.".into();
                }
            }
            Some(Action::OpenUpdateScreen) => {
                self.catalog.update_ui_open = true;
                self.catalog.update_anim_time = 0.0;
            }
            Some(Action::CloseUpdateScreen) => {
                self.catalog.update_ui_open = false;
                crate::updater::dismiss();
            }
            Some(Action::TriggerUpdateInstall) => {
                let status = crate::updater::get_status();
                match status {
                    crate::updater::UpdateStatus::Available(info) => {
                        crate::updater::download_and_install_in_background(info, self.home.clone());
                    }
                    crate::updater::UpdateStatus::Downloaded { path, .. } => {
                        crate::updater::trigger_install(&path);
                    }
                    crate::updater::UpdateStatus::Error(_) => {
                        if let Some(apk) = crate::updater::last_downloaded_path() {
                            crate::updater::trigger_install(&apk);
                        } else if let Some(info) = self
                            .catalog
                            .update_info
                            .clone()
                            .or_else(crate::updater::last_release_info)
                        {
                            crate::updater::download_and_install_in_background(
                                info,
                                self.home.clone(),
                            );
                        } else {
                            crate::updater::check_manual_in_background();
                        }
                    }
                    _ => {
                        if let Some(info) = self
                            .catalog
                            .update_info
                            .clone()
                            .or_else(crate::updater::last_release_info)
                        {
                            crate::updater::download_and_install_in_background(
                                info,
                                self.home.clone(),
                            );
                        }
                    }
                }
                if !matches!(crate::updater::get_status(), crate::updater::UpdateStatus::Error(_)) {
                    self.catalog.update_ui_open = false;
                    self.catalog.status = "Opened official update download in your browser.".into();
                }
            }
            Some(Action::CheckForUpdates) => {
                self.catalog.status = "Checking for updates...".into();
                crate::updater::check_manual_in_background();
            }
            Some(Action::ClientsFilter(only)) => {
                self.catalog.clients_filter = only;
                self.catalog.scroll = 0.0;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Some(Action::OpenClients) => {
                self.catalog.clients_return_page = self.catalog.page;
                self.catalog.page = Page::Clients;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
            }
            Some(Action::OpenClient(i)) => {
                // The card's own page, opened straight away (the sheet has the build links).
                let Some(client) = crate::vortex_launcher_kit::clients::ALL.get(i as usize) else {
                    return Ok(());
                };
                self.catalog.status = if crate::platform::open_url(client.url) {
                    format!("Opening {} — the project's own page.", client.name)
                } else {
                    format!("No browser available to open {} at {}.", client.name, client.url)
                }
                .into();
            }
            Some(Action::OpenClientBuild(i)) => {
                if crate::vortex_launcher_kit::clients::ALL.get(i as usize).is_some() {
                    self.catalog.client_build = Some(i as usize);
                }
            }
            Some(Action::OpenClientLink(i, link)) => {
                let Some(client) = crate::vortex_launcher_kit::clients::ALL.get(i as usize) else {
                    return Ok(());
                };
                let Some(build) = crate::updater::client_builds(client.name) else {
                    return Ok(());
                };
                let Some((label, url)) = build.links.get(link as usize).copied() else {
                    return Ok(());
                };
                self.catalog.status = if crate::updater::open_client_build(&build.name, url) {
                    format!("{} — {} opened in your browser.", client.name, label)
                } else {
                    format!("Could not open {url}. {label} is on {}.", build.page)
                }
                .into();
                self.catalog.client_build = None;
            }
            Some(Action::CloseClientBuild) => self.catalog.client_build = None,
            Some(Action::DownloadClient(i)) => {
                let Some(client) = crate::vortex_launcher_kit::clients::ALL.get(i as usize) else {
                    return Ok(());
                };
                self.catalog.status = download_client(client).into();
            }
            Some(Action::InstallClientApk(client)) => {
                // Only the APK this card downloaded: never another client's build.
                let name = crate::vortex_launcher_kit::clients::ALL
                    .get(client as usize)
                    .map(|client| client.name)
                    .unwrap_or_default();
                let ready = crate::updater::client_apk_ready()
                    .filter(|(owner, _)| owner == name)
                    .map(|(_, path)| path);
                self.catalog.status = match ready.as_ref() {
                    Some(apk) if crate::updater::install_client_apk(apk) => {
                        format!("Android's installer is open: confirm to install {name}.")
                    }
                    Some(_) => "Could not open the installer. The APK is in the launcher's files.".to_owned(),
                    None => format!("{name} is not downloaded yet."),
                }
                .into();
            }
            Some(Action::OpenThemeShelf) => {
                if self.catalog.page != Page::ThemeShelf {
                    self.catalog.theme_shelf_return_page = self.catalog.page;
                }
                self.catalog.page = Page::ThemeShelf;
                self.catalog.scroll = 0.0;
                self.catalog.editing = None;
                crate::platform::hide();
            }
            Some(Action::ThemeShelfPick(preset)) => {
                // The same path the Settings theme row takes: one preset, applied everywhere.
                self.catalog.config.theme.apply_preset(preset);
                self.catalog.config.use_wallpaper_background = false;
                crate::native_ime::wallpaper_stop();
                self.wallpaper_has_frame = false;
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.anim.trigger_theme_pulse();
                self.mark_config_dirty();
                self.catalog.status = format!("Applied '{}' theme.", preset.label());
            }
            Some(Action::FmCloseModal) => {
                self.catalog.fm_modal = None;
                self.catalog.editing = None;
                crate::platform::hide();
            }
            Some(Action::OpenMusic) => {
                if self.catalog.page != Page::Music {
                    self.catalog.music_return_page = self.catalog.page;
                }
                self.catalog.page = Page::Music;
                self.catalog.scroll = 0.0;
                self.catalog.editing = None;
                crate::platform::hide();
                self.sync_discord_presence();
                if !self.catalog.music_fetched_initial {
                    self.catalog.search_music(&self.home);
                }
                // The cards rise in again each time the page opens: the animation says "this is
                // the music page", so it has to play on arrival, not once per app launch.
                self.anim.music_age = 0.0;
                self.anim.trigger_page_transition();
            }
            Some(Action::CloseMusic) => {
                self.catalog.music_save_modal = None;
                self.catalog.music_sort_modal = false;
                self.catalog.music_downloads_modal = false;
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.page = self.catalog.music_return_page;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
                self.sync_discord_presence();
            }
            Some(Action::OpenSkinOnline) => {
                self.login.hide();
                if self.catalog.page != Page::SkinOnline {
                    self.catalog.skin_online_return_page = self.catalog.page;
                }
                self.catalog.page = Page::SkinOnline;
                self.catalog.scroll = 0.0;
                self.catalog.editing = None;
                crate::platform::hide();
                self.refresh_wardrobe_account();
                self.skin_online.open_initial();
                self.sync_discord_presence();
            }
            Some(Action::CloseSkinOnline) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.page = self.catalog.skin_online_return_page;
                self.catalog.scroll = 0.0;
                self.anim.trigger_page_transition();
                self.sync_discord_presence();
            }
            Some(Action::SkinOnlineTab(capes)) => {
                let tab = if capes {
                    super::skin_online::Tab::Capes
                } else {
                    super::skin_online::Tab::Skins
                };
                self.skin_online.set_tab(tab, &self.catalog.skin_online_query);
                if capes && (self.wardrobe.camera.yaw < 70.0 || self.wardrobe.camera.yaw > 290.0) {
                    self.wardrobe.camera.yaw = 155.0;
                    self.wardrobe.camera.pitch = -6.0;
                    self.wardrobe.preview();
                } else if !capes && self.wardrobe.camera.yaw >= 90.0 && self.wardrobe.camera.yaw <= 270.0 {
                    self.wardrobe.camera.yaw = 335.0;
                    self.wardrobe.camera.pitch = -8.0;
                    self.wardrobe.preview();
                }
            }
            Some(Action::SkinOnlineSkinCategory(cat)) => {
                self.skin_online.skin_cat = cat;
                self.skin_online.page = 1;
                self.skin_online.scroll = 0.0;
                self.skin_online.fetch_current(self.catalog.skin_online_query.clone());
            }
            Some(Action::SkinOnlineCapeFilter(filter)) => {
                self.skin_online.cape_filter = filter;
                self.skin_online.scroll = 0.0;
            }
            Some(Action::SkinOnlineCapeSource(source)) => {
                self.skin_online.cape_source = source;
                self.skin_online.scroll = 0.0;
            }
            Some(Action::SkinOnlineSearch) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.skin_online.search(self.catalog.skin_online_query.clone());
            }
            Some(Action::SkinOnlineRefresh) => {
                self.skin_online.fetch_current(self.catalog.skin_online_query.clone());
            }
            Some(Action::SkinOnlinePage(delta)) => {
                self.skin_online.next_page(delta, &self.catalog.skin_online_query);
            }
            Some(Action::SkinOnlineShowcase(index)) => {
                // Look, do not wear: the model turns this skin until another is chosen.
                self.skin_online.showcase = index;
            }
            Some(Action::SkinOnlineEquip(index)) => {
                let client_id = self.catalog.config.microsoft_client_id.clone();
                self.skin_online.equip_item(index, &mut self.wardrobe, &client_id);
            }
            Some(Action::SkinOnlineToggleWavey) => {
                self.wardrobe.toggle_wavey_capes();
            }
            Some(Action::SkinOnlineCycleFps) => {
                self.wardrobe.cycle_cape_fps();
            }
            Some(Action::SkinOnlineExclusivesOpen) => {
                self.catalog.editing = None;
                crate::platform::hide();
                if self.skin_online.open_exclusives() {
                    if self.wardrobe.camera.yaw < 70.0 || self.wardrobe.camera.yaw > 290.0 {
                        self.wardrobe.camera.yaw = 155.0;
                        self.wardrobe.camera.pitch = -6.0;
                        self.wardrobe.preview();
                    }
                }
            }
            Some(Action::SkinOnlineExclusivesUnlockPrompt(idx)) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.skin_online.open_cape_password_prompt(idx);
            }
            Some(Action::SkinOnlineExclusivesSubmitPassword) => {
                self.catalog.editing = None;
                crate::platform::hide();
                if self.skin_online.submit_password()
                    && self.skin_online.tab == super::skin_online::Tab::Exclusives
                    && (self.wardrobe.camera.yaw < 70.0 || self.wardrobe.camera.yaw > 290.0)
                {
                    self.wardrobe.camera.yaw = 155.0;
                    self.wardrobe.camera.pitch = -6.0;
                    self.wardrobe.preview();
                }
            }
            Some(Action::SkinOnlineExclusivesCancelPassword) => {
                self.catalog.editing = None;
                crate::platform::hide();
                self.skin_online.cancel_password_modal();
            }
            Some(Action::SkinOnlineExclusivesToggleShowPassword) => {
                self.skin_online.password_show = !self.skin_online.password_show;
            }
            Some(Action::MusicTab(playlists_tab)) => {
                self.catalog.music_tab_playlists = playlists_tab;
                self.catalog.scroll = 0.0;
                if playlists_tab {
                    horizon_client::internet_music::invalidate_offline_cache();
                    self.catalog.fetch_music_icons(&self.home);
                }
            }
            Some(Action::MusicSearch) => {
                self.catalog.music_tab_playlists = false;
                self.catalog.music_page = 0;
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.search_music(&self.home);
            }
            Some(Action::MusicQuickQuery(q)) => {
                self.catalog.music_query = q.to_owned();
                self.catalog.music_tab_playlists = false;
                self.catalog.music_page = 0;
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.search_music(&self.home);
            }
            Some(Action::MusicSelectGenre(chip)) => {
                if chip.eq_ignore_ascii_case("Trending") {
                    self.catalog.music_genre = None;
                } else if self
                    .catalog
                    .music_genre
                    .as_deref()
                    .is_some_and(|g| g.eq_ignore_ascii_case(chip))
                {
                    self.catalog.music_genre = None;
                } else {
                    self.catalog.music_genre = Some(chip.to_owned());
                }
                self.catalog.music_tab_playlists = false;
                self.catalog.music_page = 0;
                self.catalog.editing = None;
                crate::platform::hide();
                self.catalog.search_music(&self.home);
            }
            Some(Action::MusicOpenSort) => {
                self.catalog.music_sort_modal = true;
                self.catalog.music_downloads_modal = false;
                self.catalog.music_save_modal = None;
                self.catalog.editing = None;
                crate::platform::hide();
            }
            Some(Action::MusicCloseSort) => {
                self.catalog.music_sort_modal = false;
            }
            Some(Action::MusicSetSort(sort)) => {
                self.catalog.music_sort = sort;
                self.catalog.music_sort_modal = false;
                self.catalog.music_page = 0;
                self.catalog.search_music(&self.home);
            }
            Some(Action::MusicPrevPage) => {
                if self.catalog.music_page > 0 {
                    self.catalog.music_page -= 1;
                    self.catalog.search_music(&self.home);
                }
            }
            Some(Action::MusicNextPage) => {
                if self.catalog.music_has_next {
                    self.catalog.music_page += 1;
                    self.catalog.search_music(&self.home);
                }
            }
            Some(Action::MusicDownloadResult(idx)) => {
                if let Some(track) = self.catalog.music_results.get(idx).cloned() {
                    if horizon_client::internet_music::is_track_downloaded(&track) {
                        self.catalog.music_status =
                            format!("Already downloaded \"{}\"", track.title);
                    } else {
                        self.catalog.music_status =
                            format!("Downloading \"{}\"...", track.title);
                        horizon_client::internet_music::start_download_track(track);
                    }
                }
            }
            Some(Action::MusicToggleFavorite(idx)) => {
                // One tap on the heart: in if it is out, out if it is in. Favorites is the one
                // playlist every library already has, so the track is added there and the
                // catalogue's own list is refreshed, no separate list kept anywhere.
                if let Some(track) = self.catalog.music_results.get(idx).cloned() {
                    let favorites = "Favorites";
                    let already = horizon_client::internet_music::playlists()
                        .into_iter()
                        .find(|p| p.name.eq_ignore_ascii_case(favorites))
                        .is_some_and(|p| p.tracks.iter().any(|t| t.id == track.id));
                    if already {
                        horizon_client::internet_music::remove_track_from_playlist(
                            favorites, &track.id,
                        );
                        self.catalog.music_status = format!("Removed \"{}\" from Favorites", track.title);
                    } else {
                        match horizon_client::internet_music::add_track_to_playlist(favorites, track.clone()) {
                            Ok(_) => {
                                self.catalog.music_status =
                                    format!("Added \"{}\" to Favorites", track.title)
                            }
                            Err(error) => self.catalog.music_status = error,
                        }
                    }
                }
            }
            Some(Action::MusicOpenDownloads) => {
                self.catalog.music_downloads_modal = true;
                self.catalog.music_sort_modal = false;
                self.catalog.music_save_modal = None;
                self.catalog.editing = None;
                crate::platform::hide();
            }
            Some(Action::MusicCloseDownloads) => {
                self.catalog.music_downloads_modal = false;
            }
            Some(Action::MusicClearFinishedDownloads) => {
                horizon_client::internet_music::dismiss_finished_downloads();
            }
            Some(Action::MusicPlayResult(idx)) => {
                if !self.catalog.music_results.is_empty() && idx < self.catalog.music_results.len() {
                    horizon_client::internet_music::play_queue(
                        &self.catalog.music_results,
                        idx,
                        "",
                    );
                    self.sync_discord_presence();
                }
            }
            Some(Action::MusicSelectPlaylist(idx)) => {
                let pls = horizon_client::internet_music::playlists();
                if let Some(pl) = pls.get(idx) {
                    self.catalog.music_selected_playlist = Some(pl.name.clone());
                    self.catalog.scroll = 0.0;
                }
            }
            Some(Action::MusicPlayPlaylistTrack(idx)) => {
                let pls = horizon_client::internet_music::playlists();
                let selected = self
                    .catalog
                    .music_selected_playlist
                    .clone()
                    .filter(|n| pls.iter().any(|p| p.name == *n))
                    .or_else(|| pls.first().map(|p| p.name.clone()))
                    .unwrap_or_else(|| "Favorites".to_owned());
                horizon_client::internet_music::play_playlist(&selected, idx);
                self.sync_discord_presence();
            }
            Some(Action::MusicPlaySelectedPlaylist) => {
                let pls = horizon_client::internet_music::playlists();
                let selected = self
                    .catalog
                    .music_selected_playlist
                    .clone()
                    .filter(|n| pls.iter().any(|p| p.name == *n))
                    .or_else(|| pls.first().map(|p| p.name.clone()))
                    .unwrap_or_else(|| "Favorites".to_owned());
                if !horizon_client::internet_music::play_playlist(&selected, 0) {
                    self.catalog.music_status = format!("Playlist \"{selected}\" has no tracks yet.");
                }
                self.sync_discord_presence();
            }
            Some(Action::MusicDeleteSelectedPlaylist) => {
                let pls = horizon_client::internet_music::playlists();
                let selected = self
                    .catalog
                    .music_selected_playlist
                    .clone()
                    .filter(|n| pls.iter().any(|p| p.name == *n))
                    .or_else(|| pls.first().map(|p| p.name.clone()))
                    .unwrap_or_else(|| "Favorites".to_owned());
                horizon_client::internet_music::delete_playlist(&selected);
                self.catalog.music_selected_playlist = None;
                self.catalog.music_status = format!("Deleted playlist \"{selected}\"");
            }
            Some(Action::MusicRemoveTrackFromPlaylist(idx)) => {
                let pls = horizon_client::internet_music::playlists();
                let selected = self
                    .catalog
                    .music_selected_playlist
                    .clone()
                    .filter(|n| pls.iter().any(|p| p.name == *n))
                    .or_else(|| pls.first().map(|p| p.name.clone()))
                    .unwrap_or_else(|| "Favorites".to_owned());
                if let Some(pl) = pls.iter().find(|p| p.name == selected)
                    && let Some(track) = pl.tracks.get(idx)
                {
                    horizon_client::internet_music::remove_track_from_playlist(&selected, &track.id);
                }
            }
            Some(Action::MusicOpenSaveResult(idx)) => {
                if let Some(track) = self.catalog.music_results.get(idx).cloned() {
                    self.catalog.music_save_modal = Some(track);
                }
            }
            Some(Action::MusicOpenSavePlaylistTrack(idx)) => {
                let pls = horizon_client::internet_music::playlists();
                let selected = self
                    .catalog
                    .music_selected_playlist
                    .clone()
                    .filter(|n| pls.iter().any(|p| p.name == *n))
                    .or_else(|| pls.first().map(|p| p.name.clone()))
                    .unwrap_or_else(|| "Favorites".to_owned());
                if let Some(pl) = pls.iter().find(|p| p.name == selected)
                    && let Some(track) = pl.tracks.get(idx).cloned()
                {
                    self.catalog.music_save_modal = Some(track);
                }
            }
            Some(Action::MusicCloseSave) => {
                self.catalog.music_save_modal = None;
                self.catalog.editing = None;
                crate::platform::hide();
            }
            Some(Action::MusicAddToPlaylist(idx)) => {
                let pls = horizon_client::internet_music::playlists();
                if let Some(pl) = pls.get(idx)
                    && let Some(track) = self.catalog.music_save_modal.take()
                {
                    match horizon_client::internet_music::add_track_to_playlist(&pl.name, track) {
                        Ok(true) => {
                            self.catalog.music_status = format!("Added song to \"{}\"", pl.name);
                        }
                        Ok(false) => {
                            self.catalog.music_status =
                                format!("Already in \"{}\"", pl.name);
                        }
                        Err(e) => self.catalog.music_status = e,
                    }
                    self.catalog.editing = None;
                    crate::platform::hide();
                }
            }
            Some(Action::MusicCreatePlaylist) => {
                let name = self.catalog.music_new_playlist_name.trim().to_owned();
                match horizon_client::internet_music::create_playlist(&name) {
                    Ok(created) => {
                        self.catalog.music_selected_playlist = Some(created.clone());
                        self.catalog.music_new_playlist_name.clear();
                        self.catalog.music_status = format!("Created playlist \"{created}\"");
                        self.catalog.editing = None;
                        crate::platform::hide();
                    }
                    Err(e) => self.catalog.music_status = e,
                }
            }
            Some(Action::MusicCreateAndAdd) => {
                let name = self.catalog.music_new_playlist_name.trim().to_owned();
                match horizon_client::internet_music::create_playlist(&name) {
                    Ok(created) => {
                        if let Some(track) = self.catalog.music_save_modal.take() {
                            let _ = horizon_client::internet_music::add_track_to_playlist(
                                &created, track,
                            );
                            self.catalog.music_status =
                                format!("Created \"{created}\" and saved song");
                        }
                        self.catalog.music_selected_playlist = Some(created);
                        self.catalog.music_new_playlist_name.clear();
                        self.catalog.editing = None;
                        crate::platform::hide();
                    }
                    Err(e) => self.catalog.music_status = e,
                }
            }
            Some(Action::MusicTogglePause) => {
                horizon_client::internet_music::toggle_pause();
                self.sync_discord_presence();
            }
            Some(Action::MusicNext) => {
                horizon_client::internet_music::next_track();
                self.sync_discord_presence();
            }
            Some(Action::MusicPrev) => {
                horizon_client::internet_music::prev_track();
                self.sync_discord_presence();
            }
            Some(Action::MusicSeekBy(delta)) => {
                horizon_client::internet_music::seek_by_ms(delta);
            }
            Some(Action::MusicSeekFrac(frac)) => {
                let snap = horizon_client::internet_music::snapshot();
                if snap.duration_ms > 0 {
                    let target = ((snap.duration_ms as f32) * frac.clamp(0.0, 1.0)) as u64;
                    horizon_client::internet_music::seek_to_ms(target);
                }
            }
            Some(Action::MusicToggleMute) => {
                horizon_client::internet_music::toggle_mute();
            }
            Some(Action::MusicStepVolume(delta)) => {
                let cur = horizon_client::internet_music::volume();
                horizon_client::internet_music::set_volume(cur + delta);
            }
            Some(Action::MusicToggleDisableVanilla) => {
                horizon_client::internet_music::toggle_vanilla_music_disabled();
            }
            None => {}
        }
        Ok(())
    }

    fn toggle_bundled_mod(&mut self, id: &'static str) -> Result<()> {
        let game = self.catalog.config.game_home(&self.home);
        let mut list = horizon_client::mod_list::ModList::load(&game);
        let enabled = list.enabled.contains(id) && !list.disabled.contains(id);
        if enabled {
            list.enabled.remove(id);
            list.disabled.insert(id.into());
        } else {
            list.disabled.remove(id);
            list.enabled.insert(id.into());
        }
        std::fs::create_dir_all(&game)?;
        std::fs::write(game.join(horizon_client::mod_list::FILE), list.serialize())?;
        self.catalog.refresh(&self.home);
        self.catalog.status = format!(
            "Bundled {id} {}. Applies on Play; settings are in Options > Mods.",
            if enabled {
                "disabled"
            } else {
                "installed & enabled"
            }
        );
        Ok(())
    }

    fn modify_game_settings(&mut self, f: impl FnOnce(&mut horizon_client::settings::Settings)) {
        let mut s = self.game_settings();
        f(&mut s);
        let path = self.catalog.config.game_home(&self.home).join("options.txt");
        self.cached_game_settings = Some((path, s));
        self.pending_game_settings_save = true;
    }

    fn modify_touch_settings(&mut self, f: impl FnOnce(&mut horizon_client::touch::Settings)) {
        let mut t = self.touch_settings();
        f(&mut t);
        let path = self
            .catalog
            .config
            .game_home(&self.home)
            .join("horizon-touch.json");
        self.mouse_touch = t.clone();
        self.cached_touch_settings = Some((path, t));
        self.pending_touch_settings_save = true;
    }

    fn apply_experimental_in_memory(&mut self) {
        let cfg = self.catalog.config.clone();
        horizon_client::ui_theme::motion::set_game_animations_disabled(
            cfg.disable_game_animations,
        );
        self.modify_game_settings(|settings| {
            if cfg.disable_game_animations {
                settings.horizon.animated_textures = false;
                settings.chunk_fade = 0.0;
                settings.view_bobbing = false;
                settings.menu_blur = 0;
            } else if !cfg.super_perf_mode {
                settings.horizon.animated_textures = true;
                settings.chunk_fade = 1.0;
                settings.view_bobbing = true;
            }
            if cfg.super_perf_mode {
                settings.render_distance = settings.render_distance.min(8);
                settings.simulation_distance = settings.simulation_distance.min(6);
                settings.menu_blur = 0;
                settings.clouds = "false".into();
                settings.particles = 2;
                settings.entity_shadows = false;
                settings.cutout_leaves = false;
                settings.smooth_lighting = false;
                settings.graphics_preset = "fast".into();
                settings.horizon.upload_budget_kib = 1536;
            }
            settings.horizon.battery = cfg.battery_perf_mode;
            if cfg.battery_perf_mode {
                settings.render_distance = settings.render_distance.min(8);
                settings.simulation_distance = settings.simulation_distance.min(5);
                settings.max_fps = 60;
                settings.vsync = true;
                settings.menu_blur = 0;
                settings.horizon.present_mode = horizon_client::graphics::PresentMode::Fifo;
            } else if cfg.max_fps_mode || cfg.super_perf_mode {
                settings.max_fps = 260;
                settings.vsync = false;
                settings.horizon.present_mode = horizon_client::graphics::PresentMode::Immediate;
                settings.inactivity_fps_limit = "minimized".into();
            } else if !settings.vsync || settings.max_fps >= 260 {
                settings.horizon.present_mode = horizon_client::graphics::PresentMode::Immediate;
                settings.inactivity_fps_limit = "minimized".into();
            }
            if cfg.fast_chunk_upload {
                settings.horizon.upload_budget_kib = settings.horizon.upload_budget_kib.max(4096);
            } else if !cfg.super_perf_mode {
                settings.horizon.upload_budget_kib = 2048;
            }
            settings.horizon.cave_culling = true;
            settings.horizon.entity_culling = true;
            if !(cfg.render_scale.percent() == 100 && settings.horizon.resolution_scale > 100) {
                settings.horizon.resolution_scale = cfg.render_scale.percent().clamp(25, 100);
            }
            match cfg.renderer {
                crate::catalog::RendererMode::OpenGl => {
                    settings.horizon.api = horizon_client::graphics::GraphicsApi::OpenGl;
                    settings.file.set(
                        "preferredGraphicsBackend",
                        horizon_client::options_file::V::Str("opengl".into()),
                    );
                }
                crate::catalog::RendererMode::Vulkan
                | crate::catalog::RendererMode::VulkanCompatibility => {
                    settings.horizon.api = horizon_client::graphics::GraphicsApi::Vulkan;
                    settings.file.set(
                        "preferredGraphicsBackend",
                        horizon_client::options_file::V::Str("vulkan".into()),
                    );
                }
            }
        });
        self.modify_touch_settings(|touch_cfg| {
            touch_cfg.disable_game_animations = cfg.disable_game_animations;
            touch_cfg.resolution_scale_percent = cfg.render_scale.percent().clamp(25, 100);
            touch_cfg.zero_latency_touch = cfg.zero_latency_touch;
        });
    }

    fn apply_slider_fraction(&mut self, action: Action, frac: f32) {
        let t = frac.clamp(0.0, 1.0);
        match action {
            Action::RenderScaleDelta(_) => {
                let next_pct = (25.0 + t * 75.0).round() as u32;
                let scale = crate::display::RenderScale::new(next_pct);
                self.catalog.config.render_scale = scale;
                self.mark_config_dirty();
                self.modify_game_settings(|s| {
                    s.horizon.resolution_scale = next_pct;
                });
                self.modify_touch_settings(|ts| {
                    ts.resolution_scale_percent = next_pct;
                });
            }
            Action::RenderDistDelta(_) => {
                let rd = (2.0 + t * 30.0).round() as i32;
                self.modify_game_settings(|s| s.render_distance = rd.clamp(2, 32));
            }
            Action::SimDistDelta(_) => {
                let sd = (5.0 + t * 27.0).round() as i32;
                self.modify_game_settings(|s| s.simulation_distance = sd.clamp(5, 32));
            }
            Action::FovDelta(_) => {
                let fov = (30.0 + t * 80.0).round();
                self.modify_game_settings(|s| s.fov = fov.clamp(30.0, 110.0));
            }
            Action::TouchSensDelta(_) => {
                let v = ((0.10 + t * 2.90) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.sensitivity = v.clamp(0.10, 3.0));
            }
            Action::MouseSensDelta(_) => {
                let v = ((0.05 + t * 0.95) * 100.0).round() / 100.0;
                self.modify_game_settings(|s| s.sensitivity = v.clamp(0.05, 1.0));
            }
            Action::ButtonScaleDelta(_) => {
                let v = ((0.60 + t * 1.00) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.button_scale = v.clamp(0.60, 1.60));
            }
            Action::PointerSizeDelta(_) => {
                let v = ((0.50 + t * 1.50) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| {
                    ts.virtual_mouse_pointer_scale = v.clamp(0.50, 2.0)
                });
            }
            Action::PointerOpacityDelta(_) => {
                let v = ((0.15 + t * 0.85) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| {
                    ts.virtual_mouse_opacity = v.clamp(0.15, 1.0)
                });
            }
            Action::GyroSensDelta(_) => {
                let v = ((0.10 + t * 2.90) * 100.0).round() / 100.0;
                self.modify_touch_settings(|ts| ts.gyro_sensitivity = v.clamp(0.10, 3.0));
            }
            Action::UiOpacityDelta(_) => {
                let v = ((0.10 + t * 0.90) * 100.0).round() / 100.0;
                self.catalog.config.theme.ui_opacity = v.clamp(0.10, 1.0);
                self.catalog.config.theme.sanitize();
                horizon_client::ui_theme::set_active_theme(self.catalog.config.theme.resolve());
                self.mark_config_dirty();
            }
            _ => {}
        }
    }

    pub(super) fn ui_density(&self) -> f32 {
        let (Some(r), Some(gui)) = (&self.renderer, &self.gui) else {
            return 1.0;
        };
        let mut batch = HudBatch::new([r.config.width, r.config.height]);
        Ui::mobile(&gui.atlas, &mut batch, (0.0, 0.0)).density
    }

    pub(super) fn touch_event(&mut self, events: &ActiveEventLoop, t: Touch) -> Result<()> {
        let point = [t.location.x as f32 / self.ui_density(), t.location.y as f32 / self.ui_density()];
        if self.tutorial.active && !self.tutorial.closing {
            self.focus = None;
            self.pending_focus = None;
            self.cursor = (t.location.x, t.location.y);
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            match t.phase {
                TouchPhase::Started => {
                    self.drag = Some(super::gesture::Drag::new(t.location.x, t.location.y));
                }
                TouchPhase::Ended => {
                    let _ = self.drag.take();
                    self.handle_tutorial_tap(point[0], point[1]);
                }
                TouchPhase::Cancelled => {
                    self.drag = None;
                }
                TouchPhase::Moved => {}
            }
            return Ok(());
        }
        let on_control = t.phase == winit::event::TouchPhase::Started && self.targets.iter().any(|(r, _)|
            point[0] >= r[0] && point[0] < r[0] + r[2] && point[1] >= r[1] && point[1] < r[1] + r[3]);
        if !on_control && !self.login.visible
            && self.control_editor.is_none()
            && self.chooser.is_none()
            && self.catalog.project_modal.is_none()
            && self.catalog.fm_modal.is_none()
            && !self.exit_confirmation
            && self.wardrobe.gesture(&t, self.ui_density())
        {
            if !matches!(t.phase, winit::event::TouchPhase::Moved)
                && let Some(window) = &self.window
            {
                window.request_redraw();
            }
            return Ok(());
        }
        self.focus = None;
        self.pending_focus = None;
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        self.cursor = (t.location.x, t.location.y);

        // Route all touches in the MCPE + GoyControl Editor through touch_hud_editor
        // and persist changes directly to the active profile's game_home.
        if self.control_editor.is_some() {
            let (rw, rh) = self.renderer.as_ref().map_or((1920, 1080), |r| {
                (r.config.width.max(1), r.config.height.max(1))
            });
            let game_home = self.catalog.config.game_home(&self.home);
            let prev_cwd = std::env::current_dir().ok();
            let _ = std::env::set_current_dir(&game_home);
            if let (Some(tc), Some(gui)) = (&mut self.control_editor, &self.gui) {
                tc.viewport(rw, rh);
                let mut b = HudBatch::new([rw, rh]);
                let norm = [
                    (t.location.x as f32 / rw as f32).clamp(0.0, 1.0),
                    (t.location.y as f32 / rh as f32).clamp(0.0, 1.0),
                ];
                let ended = matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled);
                let closed = horizon_client::touch_ui::touch_hud_editor(
                    tc,
                    &mut b,
                    &gui.atlas,
                    t.id,
                    norm,
                    t.phase == TouchPhase::Started,
                    ended,
                );
                if let Some(ed) = &mut tc.editor
                    && std::mem::take(&mut ed.keyboard_request)
                {
                    let text = if ed.picker_step != horizon_client::touch::PickerStep::None
                        || ed.key_picker
                    {
                        String::new()
                    } else if ed.editing_button_label {
                        ed.button_label_input.clone()
                    } else if ed.editing_save_desc {
                        ed.save_desc_input.clone()
                    } else {
                        ed.save_name_input.clone()
                    };
                    crate::platform::show(&text);
                }
                if ended {
                    tc.settings.save_async();
                }
                if closed || tc.editor.is_none() {
                    let _ = tc.settings.save_to(&game_home.join("horizon-touch.json"));
                    self.catalog.status = format!(
                        "Saved {} preset '{}' (controls/{}/{}.json).",
                        tc.settings.control_style.label(),
                        tc.settings.preset_name,
                        tc.settings.control_style.storage_subdir(),
                        tc.settings.preset_id
                    );
                    self.control_editor = None;
                    self.invalidate_settings_cache();
                }
            }
            if let Some(prev) = prev_cwd {
                let _ = std::env::set_current_dir(prev);
            }
            return Ok(());
        }

        let density = self.ui_density();
        let px = t.location.x as f32 / density;
        let py = t.location.y as f32 / density;
        match t.phase {
            TouchPhase::Started => {
                let hit_slider = SLIDER_TRACK_TARGETS.with(|list| {
                    list.borrow()
                        .iter()
                        .rev()
                        .find(|([x, y, w, h], _, _, _)| {
                            (*x..*x + *w).contains(&px) && (*y..*y + *h).contains(&py)
                        })
                        .map(|(_, action, bar_x, bar_w)| (*action, *bar_x, *bar_w))
                });
                if let Some((action, bar_x, bar_w)) = hit_slider {
                    ACTIVE_SLIDER_DRAG.with(|c| c.set(Some((action, bar_x, bar_w))));
                    self.drag = None;
                    let frac = ((px - bar_x) / bar_w.max(1.0)).clamp(0.0, 1.0);
                    self.apply_slider_fraction(action, frac);
                } else {
                    ACTIVE_SLIDER_DRAG.with(|c| c.set(None));
                    self.drag = Some(super::gesture::Drag::new(t.location.x, t.location.y));
                }
            }
            TouchPhase::Moved => {
                if let Some((action, bar_x, bar_w)) = ACTIVE_SLIDER_DRAG.with(|c| c.get()) {
                    let frac = ((px - bar_x) / bar_w.max(1.0)).clamp(0.0, 1.0);
                    self.apply_slider_fraction(action, frac);
                } else {
                    let density_f64 = density as f64;
                    if let Some(drag) = &mut self.drag {
                        let delta = drag.update(t.location.x, t.location.y, density_f64);
                        if drag.moved {
                            if let Some(chooser) = &mut self.chooser {
                                chooser.scroll = (chooser.scroll + delta).max(0.0);
                            } else if self.wallpapers_open {
                                if self.list_view.is_some_and(|view| {
                                    let oy = drag.origin_y() / density_f64;
                                    oy >= view[0] as f64 && oy <= view[1] as f64
                                }) {
                                    self.wallpaper_scroll = (self.wallpaper_scroll + delta).max(0.0);
                                }
                            } else if let Some(modal) = &mut self.catalog.project_modal {
                                modal.scroll = (modal.scroll + delta).max(0.0);
                            } else if self.catalog.page == Page::SkinOnline {
                                self.skin_online.scroll = (self.skin_online.scroll + delta).max(0.0);
                            } else if self
                                .list_view
                                .is_some_and(|view| drag.origin_y() / density_f64 >= view[0] as f64)
                            {
                                self.catalog.scroll = (self.catalog.scroll + delta).max(0.0);
                            }
                        }
                    }
                }
            }
            TouchPhase::Ended => {
                if ACTIVE_SLIDER_DRAG.with(|c| c.take()).is_some() {
                    self.drag = None;
                } else if self.drag.take().is_some_and(|drag| !drag.moved) {
                    self.activate(events)?;
                }
            }
            TouchPhase::Cancelled => {
                ACTIVE_SLIDER_DRAG.with(|c| c.set(None));
                self.drag = None;
            }
        }
        Ok(())
    }
    pub(super) fn type_key(&mut self, key: KeyEvent) {
        if key.physical_key == PhysicalKey::Code(KeyCode::Escape)
            || key.logical_key
                == winit::keyboard::Key::Named(winit::keyboard::NamedKey::BrowserBack)
        {
            if !key.repeat {
                self.request_back();
            }
            return;
        }
        let editor_mode = self
            .control_editor
            .as_ref()
            .and_then(|tc| tc.editor.as_ref())
            .map(|ed| {
                (
                    ed.save_dialog_open || ed.editing_button_label,
                    ed.picker_step != horizon_client::touch::PickerStep::None || ed.key_picker,
                )
            });
        let (editor_typing, editor_picking) = editor_mode.unwrap_or((false, false));
        if self.catalog.editing.is_none() && !editor_typing && !editor_picking {
            return;
        }
        let out = if editor_picking {
            match key.physical_key {
                PhysicalKey::Code(code) => Some(Output::Key(code)),
                _ => key.text.map(|s| Output::Text(s.into())),
            }
        } else {
            match key.physical_key {
                PhysicalKey::Code(KeyCode::Backspace) => Some(Output::Backspace),
                PhysicalKey::Code(KeyCode::Enter) => {
                    crate::platform::hide();
                    Some(Output::Enter)
                }
                _ => key.text.map(|s| Output::Text(s.into())),
            }
        };
        if let Some(out) = out {
            self.edit_text(out);
        }
    }

    pub(super) fn dismiss_dashboard_tutorial(&mut self) {
        if !self.tutorial.active {
            return;
        }
        self.tutorial.closing = true;
        self.tutorial.last_tick = std::time::Instant::now();
        crate::catalog::mark_dashboard_tutorial_done(&self.home, &mut self.catalog.config);
        if self.catalog.page != Page::Play {
            self.catalog.page = Page::Play;
            self.catalog.scroll = 0.0;
            self.catalog.editing = None;
            self.anim.trigger_page_transition();
        }
    }

    fn tutorial_apply_step_page(&mut self, step: usize) {
        let target_page = match step {
            4 => Page::Worlds,
            5 => Page::Mods,
            6 => Page::Packs,
            7 => Page::ControlsStudio,
            8 => Page::Shaders,
            9 => Page::Installed,
            10 => Page::Replays,
            11 => Page::Skins,
            12 => Page::Settings,
            _ => Page::Play,
        };
        if target_page == Page::Settings {
            self.catalog.settings_category = SettingsCategory::Overview;
        }
        if self.catalog.page != target_page {
            self.catalog.page = target_page;
            self.catalog.scroll = 0.0;
            self.catalog.editing = None;
            self.anim.trigger_page_transition();
            self.sync_discord_presence();
        }
    }

    pub(super) fn handle_tutorial_tap(&mut self, px: f32, py: f32) {
        if !self.tutorial.active || self.tutorial.closing {
            return;
        }
        let [sx, sy, sw, sh] = self.tutorial.skip_rect;
        let pad = 10.0_f32;
        if px >= sx - pad && px <= sx + sw + pad && py >= sy - pad && py <= sy + sh + pad {
            self.dismiss_dashboard_tutorial();
            return;
        }
        if self.tutorial.step + 1 >= DashboardTutorial::STEP_COUNT {
            self.dismiss_dashboard_tutorial();
            return;
        }
        self.tutorial.step += 1;
        self.tutorial.card_t = 0.0;
        self.tutorial.card_vel = 0.0;
        self.tutorial.last_tick = std::time::Instant::now();
        self.tutorial_apply_step_page(self.tutorial.step);
    }

    fn tutorial_step_spec(
        step: usize,
        w: f32,
        full_h: f32,
        h: f32,
    ) -> (Icon, &'static str, &'static str, [f32; 4]) {
        let nav_w = (w - 24.0).min(760.0);
        let nav_x = (w - nav_w) * 0.5;
        let nav_y = full_h - 49.0;
        let nav_h = 42.0;
        let nav_step = nav_w / 10.0;
        let content_x = (w * 0.25).max(176.0);
        let content_w = (w - content_x - 22.0).max(160.0);
        let content_rect = [
            content_x - 12.0,
            54.0,
            content_w + 22.0,
            (h - 58.0).max(100.0),
        ];
        let play_w = (w * 0.34).clamp(210.0, 310.0);
        let play_rect = [(w - play_w) * 0.5, h - 46.0, play_w, 40.0];
        let top_compact = w < 596.0;
        let utility_rect = if top_compact {
            let rx2 = (w - 12.0 - 72.0 - 6.0 - 72.0 - 6.0 - 62.0).max(74.0);
            [rx2 - 4.0, 8.0, (w - 8.0 - rx2 + 4.0).max(120.0), 42.0]
        } else {
            [w - 384.0, 8.0, 376.0, 42.0]
        };

        match step {
            0 => (
                Icon::HorizonLogo,
                "Welcome to Vortex+",
                "Here is a quick interactive tour of every tab and option on your dashboard. Tap anywhere to continue, or tap Skip anytime.",
                [8.0, 4.0, 206.0, 48.0],
            ),
            1 => (
                Icon::Skins,
                "Account & Skin Online",
                "Tap your avatar badge to sign in with Microsoft or Offline mode, and tap Skin Online to browse community skins and capes in 3D.",
                [8.0, 50.0, 224.0, 44.0],
            ),
            2 => (
                Icon::Music,
                "Musics, Inventory & Wallpapers",
                "Stream built-in music playlists, open your Worlds/Servers/Screenshots Inventory, or equip 4K video and custom photo backgrounds.",
                utility_rect,
            ),
            3 => (
                Icon::Play,
                "Play & Quick Controls",
                "Spin your 3D character on the left, adjust Touch layout, Profile, Renderer, Gyroscope, or Keep screen on, then tap Play to launch.",
                [8.0, h - 86.0, w - 16.0, 82.0],
            ),
            4 => (
                Icon::Folder,
                "Worlds & Multiplayer Servers",
                "Jump straight into singleplayer worlds, join featured servers, or save your favorite multiplayer server addresses.",
                content_rect,
            ),
            5 => (
                Icon::Mods,
                "Mods Browser",
                "Search, preview, and install Horizon & Modrinth mods directly in the launcher with automatic version compatibility.",
                content_rect,
            ),
            6 => (
                Icon::Packs,
                "Resource Packs",
                "Discover texture packs, UI overhauls, and audio packs — inspect galleries and install in one tap.",
                content_rect,
            ),
            7 => (
                Icon::Gamepad,
                "Controls Studio",
                "Switch between MCPE and GoyControl layouts, customize touch HUD buttons, and tune virtual mouse or gyro aiming.",
                content_rect,
            ),
            8 => (
                Icon::Shaders,
                "Shaders",
                "Browse and install shader packs tailored for Android Vulkan and OpenGL ES rendering pipelines.",
                content_rect,
            ),
            9 => (
                Icon::Installed,
                "Installed & File Manager",
                "Toggle installed mods, packs, shaders, and bundled Vortex+ extras, or manage files directly in the built-in File Manager.",
                content_rect,
            ),
            10 => (
                Icon::Play,
                "Replays & Video Export",
                "Rewatch recorded gameplay in free-cam and render smooth MP4 clips directly on your device.",
                content_rect,
            ),
            11 => (
                Icon::Skins,
                "Skins & Capes Wardrobe",
                "Import local skin files, equip capes, toggle slim or classic arms, and inspect your 3D character from every angle.",
                content_rect,
            ),
            12 => (
                Icon::Settings,
                "Settings & Optimization",
                "Fine-tune Video resolution & Max FPS, Theme presets, Launcher animations, Diagnostics logs, and Experimental performance boosts.",
                content_rect,
            ),
            13 => (
                Icon::HorizonLogo,
                "Floating Navigation Dock",
                "All 10 dashboard tabs live in this responsive bottom dock — switch between Play, Mods, Controls, Replays, and Settings in one tap.",
                [nav_x - 4.0, nav_y - 3.0, nav_w + 8.0, nav_h + 6.0],
            ),
            _ => {
                let _ = nav_step;
                (
                    Icon::Check,
                    "You Are Ready to Play!",
                    "That covers every tab and option on your Vortex+ dashboard. Tap anywhere to close this guide and jump into Minecraft 26.3.",
                    [
                        play_rect[0] - 6.0,
                        play_rect[1] - 6.0,
                        play_rect[2] + 12.0,
                        play_rect[3] + 12.0,
                    ],
                )
            }
        }
    }

    fn draw_dashboard_tutorial(
        &mut self,
        ui: &mut Ui,
        w: f32,
        full_h: f32,
        h: f32,
        reveal: f32,
    ) {
        if self.catalog.page == Page::Music || self.catalog.page == Page::SkinOnline {
            return;
        }
        if !self.tutorial.started
            && !crate::catalog::is_dashboard_tutorial_done(&self.home, &self.catalog.config)
            && self.anim.intro_done
            && reveal >= 0.98
            && !self.login.visible
            && self.chooser.is_none()
            && !self.exit_confirmation
            && !self.wallpapers_open
            && !self.diagnostics_modal_open
            && self.worker.is_none()
            && self.road_game.is_none()
            && self.catalog.project_modal.is_none()
            && self.catalog.fm_modal.is_none()
            && self.control_editor.is_none()
        {
            let (_, _, _, initial_spot) = Self::tutorial_step_spec(0, w, full_h, h);
            self.tutorial.start(initial_spot);
        }
        if !self.tutorial.active {
            return;
        }
        let (icon, title, body, target_spot) =
            Self::tutorial_step_spec(self.tutorial.step, w, full_h, h);
        self.tutorial.step_motion(target_spot);
        if !self.tutorial.active {
            return;
        }
        if !self.tutorial.closing {
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
        }

        let alpha = self.tutorial.alpha.clamp(0.0, 1.0);
        let sx = self.tutorial.spot_rect[0].clamp(4.0, (w - 24.0).max(4.0));
        let sy = self.tutorial.spot_rect[1].clamp(4.0, (full_h - 24.0).max(4.0));
        let sw = self.tutorial.spot_rect[2].clamp(20.0, (w - sx - 4.0).max(20.0));
        let sh = self.tutorial.spot_rect[3].clamp(20.0, (full_h - sy - 4.0).max(20.0));
        let right = sx + sw;
        let bottom = sy + sh;

        // 4-quad scrim framing the spotlighted dashboard element cleanly.
        let scrim = horizon_client::hud::rgba(6, 8, 16, (176.0 * alpha).round() as u8);
        if sy > 0.0 {
            ui.fill(0.0, 0.0, w, sy, scrim);
        }
        if bottom < full_h {
            ui.fill(0.0, bottom, w, (full_h - bottom).max(0.0), scrim);
        }
        if sx > 0.0 {
            ui.fill(0.0, sy, sx, sh, scrim);
        }
        if right < w {
            ui.fill(right, sy, (w - right).max(0.0), sh, scrim);
        }

        // Animated pulsing spotlight halo around the active feature/tab.
        let pulse = 0.5 + 0.5 * (self.tutorial.pulse_t * 3.4).sin();
        let outer_pad = 3.0 + pulse * 4.5;
        let accent = my3_accent();
        ui.stroke_rounded(
            (sx - outer_pad).max(1.0),
            (sy - outer_pad).max(1.0),
            (sw + outer_pad * 2.0).min(w - 2.0),
            (sh + outer_pad * 2.0).min(full_h - 2.0),
            18.0,
            1.6,
            color::with_alpha(accent, (0.28 + 0.34 * (1.0 - pulse)) * alpha),
        );
        ui.stroke_rounded(
            sx,
            sy,
            sw,
            sh,
            14.0,
            2.2,
            color::with_alpha(accent, 0.92 * alpha),
        );

        // Smooth spring-animated floating tooltip card.
        let card_ease = horizon_client::ui_theme::motion::spring_expressive_spatial(self.tutorial.card_t);
        let card_w = (w - 28.0).clamp(250.0, 416.0);
        let body_lines = wrap_text_lines(ui, Face::Regular, 11.5, body, card_w - 36.0);
        let body_h = (body_lines.len().max(1) as f32) * 16.0;
        let card_h = (118.0 + body_h).min(full_h - 24.0);

        let room_above = sy - 16.0;
        let room_below = full_h - bottom - 16.0;
        let base_y = if sy > full_h * 0.48 && room_above >= card_h {
            (sy - card_h - 14.0).max(12.0)
        } else if room_below >= card_h {
            (bottom + 14.0).min(full_h - card_h - 12.0)
        } else if room_above >= card_h {
            (sy - card_h - 14.0).max(12.0)
        } else {
            (full_h - card_h - 60.0).max(12.0)
        };
        let cx_ideal = sx + sw * 0.5 - card_w * 0.5;
        let card_x = cx_ideal.clamp(14.0, (w - card_w - 14.0).max(14.0));
        let lift_y = (1.0 - card_ease) * 16.0 + (1.0 - alpha) * 10.0;
        let card_y = (base_y + lift_y).clamp(10.0, (full_h - card_h - 10.0).max(10.0));

        let card_bg = color::with_alpha(my3_surface(), 0.97 * alpha);
        let card_border = color::with_alpha(accent, 0.55 * alpha);
        let text_col = color::with_alpha(my3_text(), alpha);
        let muted_col = color::with_alpha(my3_muted(), alpha);

        // Soft shadow + card body + top accent bar.
        ui.rounded(
            card_x + 2.0,
            card_y + 6.0,
            card_w,
            card_h,
            20.0,
            horizon_client::hud::rgba(0, 0, 0, (110.0 * alpha).round() as u8),
        );
        ui.rounded(card_x, card_y, card_w, card_h, 20.0, card_bg);
        ui.stroke_rounded(card_x, card_y, card_w, card_h, 20.0, 1.4, card_border);

        // Header row: icon badge + step pill + Skip button.
        let badge_r = [card_x + 16.0, card_y + 14.0, 32.0, 32.0];
        ui.rounded(
            badge_r[0],
            badge_r[1],
            badge_r[2],
            badge_r[3],
            11.0,
            color::with_alpha(accent, 0.18 * alpha),
        );
        ui.stroke_rounded(
            badge_r[0],
            badge_r[1],
            badge_r[2],
            badge_r[3],
            11.0,
            1.1,
            color::with_alpha(accent, 0.65 * alpha),
        );
        ui.icon(icon, badge_r[0] + 7.5, badge_r[1] + 7.5, 17.0, color::with_alpha(accent, alpha));

        let step_lbl = format!("TOUR  •  {} / {}", self.tutorial.step + 1, DashboardTutorial::STEP_COUNT);
        ui.text(Face::SemiBold, 10.5, card_x + 58.0, card_y + 22.0, color::with_alpha(accent, alpha), &step_lbl);

        let skip_w = 72.0_f32;
        let skip_h = 28.0_f32;
        let skip_rect = [card_x + card_w - skip_w - 14.0, card_y + 16.0, skip_w, skip_h];
        self.tutorial.skip_rect = skip_rect;
        ui.rounded(
            skip_rect[0],
            skip_rect[1],
            skip_rect[2],
            skip_rect[3],
            14.0,
            color::with_alpha(my3_surface_high(), 0.92 * alpha),
        );
        ui.stroke_rounded(
            skip_rect[0],
            skip_rect[1],
            skip_rect[2],
            skip_rect[3],
            14.0,
            1.0,
            color::with_alpha(my3_border(), 0.85 * alpha),
        );
        ui.centered_fit(Face::SemiBold, 11.0, skip_rect, text_col, "Skip");

        // Title + wrapped description.
        let fitted_title = ui.fit_text(Face::SemiBold, 15.5, title, card_w - 36.0);
        ui.text(Face::SemiBold, 15.5, card_x + 18.0, card_y + 54.0, text_col, &fitted_title);
        for (idx, line) in body_lines.iter().enumerate() {
            ui.text(
                Face::Regular,
                11.5,
                card_x + 18.0,
                card_y + 78.0 + idx as f32 * 16.0,
                muted_col,
                line,
            );
        }

        // Animated progress dots + pulsing tap-anywhere footer.
        let footer_y = card_y + card_h - 32.0;
        let total = DashboardTutorial::STEP_COUNT;
        let mut dot_x = card_x + 18.0;
        for i in 0..total {
            let active = i == self.tutorial.step;
            let passed = i < self.tutorial.step;
            let dw = if active { 14.0 + 4.0 * card_ease } else { 5.0 };
            let col = if active {
                color::with_alpha(accent, alpha)
            } else if passed {
                color::with_alpha(accent, 0.45 * alpha)
            } else {
                color::with_alpha(my3_border(), 0.65 * alpha)
            };
            ui.rounded(dot_x, footer_y + 8.0, dw, 5.0, 2.5, col);
            dot_x += dw + 4.0;
        }

        let is_last = self.tutorial.step + 1 >= total;
        let hint = if is_last {
            "Tap anywhere to finish"
        } else {
            "Tap anywhere for next"
        };
        let hint_alpha = (0.68 + 0.32 * pulse) * alpha;
        let hint_col = color::with_alpha(accent, hint_alpha);
        let hint_w = ui.measure(Face::SemiBold, 11.0, hint);
        let hint_x = (card_x + card_w - 34.0 - hint_w).max(dot_x + 6.0);
        ui.text(Face::SemiBold, 11.0, hint_x, footer_y + 3.0, hint_col, hint);
        ui.icon(
            if is_last { Icon::Check } else { Icon::ArrowRight },
            card_x + card_w - 28.0,
            footer_y + 4.0,
            13.0,
            hint_col,
        );
    }
}

fn format_downloads(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn wrap_text_lines(ui: &Ui, face: Face, size: f32, text: &str, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if lines.last().is_some_and(|l: &String| !l.is_empty()) {
                lines.push(String::new());
            }
            continue;
        }
        let mut current = String::new();
        for word in trimmed.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_owned()
            } else {
                format!("{current} {word}")
            };
            if ui.measure(face, size, &candidate) <= max_w || current.is_empty() {
                current = candidate;
            } else {
                lines.push(current);
                current = word.to_owned();
            }
            if lines.len() >= 16 {
                break;
            }
        }
        if !current.is_empty() && lines.len() < 16 {
            lines.push(current);
        }
        if lines.len() >= 16 {
            break;
        }
    }
    if lines.is_empty() {
        lines.push("No additional description available.".into());
    }
    lines
}

/// Whether any `.gif` has already been imported for the Custom background.
fn custom_background_file_exists(home: &std::path::Path) -> bool {
    std::fs::read_dir(home.join("backgrounds"))
        .map(|entries| {
            entries.flatten().any(|entry| {
                entry
                    .path()
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("gif"))
            })
        })
        .unwrap_or(false)
}

/// While the Custom background is selected, watches `<home>/backgrounds` (every ~1.5 s) for
/// the newest `.gif` and decodes it on a worker thread. Photos and videos are ignored.
fn custom_background_poll(home: &std::path::Path, first_frame: bool) {
    use std::sync::Mutex;
    use std::time::{Duration, Instant, SystemTime};
    static STARTED: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    static LAST_CHECK: Mutex<Option<Instant>> = Mutex::new(None);
    static LOADED: Mutex<Option<(std::path::PathBuf, SystemTime)>> = Mutex::new(None);
    static LOADING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !horizon_client::ui_theme::active_theme().is_custom || LOADING.load(Ordering::Relaxed) {
        return;
    }
    // A GIF costs a full decode on a worker plus the upload; on a cold start that is work the
    // player has not asked to see yet. Held until the launcher has drawn for a moment, so the
    // first frames belong to the page.
    let started = *STARTED.get_or_init(Instant::now);
    if first_frame && started.elapsed() < Duration::from_secs(2) {
        return;
    }
    {
        let mut last = LAST_CHECK.lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < Duration::from_millis(1500)) {
            return;
        }
        *last = Some(Instant::now());
    }
    let mut newest: Option<(std::path::PathBuf, SystemTime)> = None;
    if let Ok(entries) = std::fs::read_dir(home.join("backgrounds")) {
        for entry in entries.flatten() {
            let path = entry.path();
            let is_gif = path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("gif"));
            if !is_gif {
                continue;
            }
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            if newest.as_ref().is_none_or(|(_, t)| modified > *t) {
                newest = Some((path, modified));
            }
        }
    }
    let Some(key) = newest else {
        return;
    };
    if LOADED.lock().unwrap_or_else(|e| e.into_inner()).as_ref() == Some(&key) {
        return;
    }
    LOADING.store(true, Ordering::Relaxed);
    std::thread::spawn(move || {
        let (path, _) = &key;
        match decode_custom_gif(path) {
            Ok(background) => {
                horizon_client::ui_theme::set_custom_background(Some(background));
                // Keep only the newest GIF on disk.
                if let Some(dir) = path.parent()
                    && let Ok(entries) = std::fs::read_dir(dir)
                {
                    for entry in entries.flatten() {
                        let other = entry.path();
                        let is_gif = other
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("gif"));
                        if is_gif && other != *path {
                            let _ = std::fs::remove_file(other);
                        }
                    }
                }
            }
            Err(error) => log::warn!("Custom background: {error}"),
        }
        *LOADED.lock().unwrap_or_else(|e| e.into_inner()) = Some(key);
        LOADING.store(false, Ordering::Relaxed);
    });
}

/// Decodes a GIF into at most 150 frames of an 80x45 colour grid (centre-cropped to 16:9,
/// colours reduced to 12 bits so neighbouring cells merge into long runs).
fn decode_custom_gif(
    path: &std::path::Path,
) -> std::result::Result<horizon_client::ui_theme::CustomBackground, String> {
    use image::{AnimationDecoder, imageops};
    const COLS: u32 = 80;
    const ROWS: u32 = 45;
    const MAX_FRAMES: usize = 150;
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > 40 * 1024 * 1024 {
        return Err("GIF is larger than 40 MB".into());
    }
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let decoder = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file))
        .map_err(|e| e.to_string())?;
    let mut frames: Vec<Vec<u32>> = Vec::new();
    let mut delays_ms: Vec<u32> = Vec::new();
    for frame in decoder.into_frames().take(MAX_FRAMES) {
        let frame = frame.map_err(|e| e.to_string())?;
        let (numer, denom) = frame.delay().numer_denom_ms();
        let delay = (numer / denom.max(1)).clamp(20, 1000);
        let buffer = frame.into_buffer();
        let (sw, sh) = buffer.dimensions();
        if sw == 0 || sh == 0 {
            continue;
        }
        let (cw, ch) = if sw * ROWS > sh * COLS {
            ((sh * COLS / ROWS).max(1), sh)
        } else {
            (sw, (sw * ROWS / COLS).max(1))
        };
        let cropped =
            imageops::crop_imm(&buffer, (sw - cw) / 2, (sh - ch) / 2, cw, ch).to_image();
        let small = imageops::resize(&cropped, COLS, ROWS, imageops::FilterType::Triangle);
        let mut cells = Vec::with_capacity((COLS * ROWS) as usize);
        for pixel in small.pixels() {
            let [r, g, b, a] = pixel.0;
            if a < 128 {
                cells.push(0);
                continue;
            }
            let q = |v: u8| ((v >> 4) as u32) * 17;
            cells.push((q(r) << 16) | (q(g) << 8) | q(b));
        }
        frames.push(cells);
        delays_ms.push(delay);
    }
    if frames.is_empty() {
        return Err("GIF has no frames".into());
    }
    Ok(horizon_client::ui_theme::CustomBackground {
        cols: COLS,
        rows: ROWS,
        frames,
        delays_ms,
    })
}

// ---------------------------------------------------------------------------------------------
// Vortex pages: the theme shelf and the new music stage
//
// One impl block for the two, so the new pages are all in one place to read and neither had to be
// threaded through the 13 000 lines above.
// ---------------------------------------------------------------------------------------------

impl Launcher {
    /// The clients page: the in-game clients a player asks for by name, each with the project's
    /// own page one tap away. Nothing here is bundled — the page says what each client is, which
    /// game release it targets today, and opens that project's page, which is always the current
    /// build. Vortex+ Extras is listed too, because it is the one that needs no install.
    fn draw_clients_page(&mut self, ui: &mut Ui, content_x: f32, content_w: f32, h: f32) {
        use crate::vortex_launcher_kit::clients;
        ui.icon(Icon::ArrowLeft, content_x, 15.0, 18.0, my3_text());
        ui.text(Face::Medium, 13.5, content_x + 24.0, 15.0, my3_text(), "Back");
        self.targets.push((
            [content_x, 8.0, 76.0, 30.0],
            Action::Page(self.catalog.clients_return_page),
        ));
        ui.text(Face::SemiBold, 20.0, content_x + 92.0, 12.0, my3_text(), "Clients");
        let subtitle = format!(
            "Built for Minecraft {}  •  {} of {} run on a phone",
            clients::TARGET,
            clients::on_android_count(),
            clients::ALL.len()
        );
        ui.text(Face::Regular, 10.5, content_x, 62.0, my3_muted(), &subtitle);

        // The filter: every client, only the ones Android can run, or only the desktop ones.
        // The phone is the default, because this page is on a phone.
        let filters = [
            (None, format!("All {}", clients::count(None))),
            (Some(true), format!("Android {}", clients::count(Some(true)))),
            (Some(false), format!("Desktop {}", clients::count(Some(false)))),
        ];
        let chip_h = 28.0;
        let mut chip_x = content_x;
        for (only, label) in filters {
            let chip_w = (ui.measure(Face::SemiBold, 11.0, &label) + 26.0).clamp(64.0, 150.0);
            let rect = [chip_x, 80.0, chip_w, chip_h];
            let active = self.catalog.clients_filter == only;
            ui.rounded(rect[0], rect[1], rect[2], rect[3], 14.0,
                if active { my3_accent() } else { my3_card_bg() });
            ui.border(rect[0], rect[1], rect[2], rect[3], 14.0,
                if active { my3_accent() } else { my3_card_border() });
            ui.centered_fit(Face::SemiBold, 11.0, rect,
                if active { my3_on_accent() } else { my3_muted() }, &label);
            self.targets.push((rect, Action::ClientsFilter(only)));
            chip_x += chip_w + 8.0;
        }
        ui.text(
            Face::Regular,
            10.0,
            content_x,
            112.0,
            color::with_alpha(my3_muted(), 0.85),
            "Vortex+ does not bundle them: each card opens that project's own page.",
        );

        // One card per client, top to bottom, in the page's column. The list scrolls with the
        // launcher's own drag path, like every other list here. A filtered list is drawn in its
        // own compact order; the tap still names the entry's place in the whole catalogue.
        let top = 130.0;
        let card_h = 84.0;
        let gap = 10.0;
        let view_top = top;
        let view_bottom = (h - 12.0).max(view_top + card_h);
        let shown: Vec<(usize, clients::Client)> = clients::rows_where(self.catalog.clients_filter).collect();
        let visible = ((view_bottom - view_top + gap) / (card_h + gap)).floor().max(1.0) as usize;
        let max_scroll = (shown.len().saturating_sub(visible)) as f32 * (card_h + gap);
        let scroll = self.catalog.scroll.clamp(0.0, max_scroll);
        ui.set_clip(Some([content_x, view_top, content_w, view_bottom - view_top]));
        for (row, (index, client)) in shown.into_iter().enumerate() {
            let y = top + row as f32 * (card_h + gap) - scroll;
            if y + card_h < view_top - 1.0 || y > view_bottom + 1.0 {
                continue;
            }
            let card = [content_x, y, content_w, card_h];
            ui.rounded(card[0], card[1], card[2], card[3], 16.0, my3_card_bg());
            ui.border(card[0], card[1], card[2], card[3], 16.0, my3_card_border());
            // The badge: the client's initial in the accent, so the list reads at a glance.
            ui.rounded(content_x + 14.0, y + 16.0, 36.0, 36.0, 11.0, my3_accent_soft());
            let initial = client.name.chars().next().unwrap_or('C').to_string();
            ui.text_centered(Face::SemiBold, 16.0, content_x + 32.0, y + 24.0, my3_accent(), &initial);
            let text_x = content_x + 62.0;
            let text_w = (content_w - 62.0 - 60.0).max(80.0);
            let title = ui.fit_text(Face::SemiBold, 13.5, client.name, text_w);
            ui.text(Face::SemiBold, 13.5, text_x, y + 12.0, my3_text(), &title);
            let by = ui.fit_text(Face::Regular, 10.0, &format!("{} • {}", client.author, client.kind), text_w);
            ui.text(Face::Regular, 10.0, text_x, y + 30.0, my3_muted(), &by);
            let note = ui.fit_text(Face::Regular, 10.5, client.note, text_w);
            ui.text(Face::Regular, 10.5, text_x, y + 46.0, color::with_alpha(my3_text(), 0.86), &note);
            // What a player needs to know before tapping: targeted version, and Android.
            let tags = if client.android {
                format!("MC {} • Android", client.targets)
            } else {
                format!("MC {} • Desktop", client.targets)
            };
            ui.text(Face::Regular, 9.0, text_x, y + 64.0, color::with_alpha(my3_muted(), 0.9), &tags);
            // The card's own button: download the client from inside the launcher, or — while it
            // is running — the percentage it has reached. A desktop-only client has no APK of
            // its own and says so instead of pretending.
            let button = [content_x + content_w - 64.0, y + 30.0, 50.0, 24.0];
            let running = horizon_client::client_catalog::clients::client_transfer_state();
            let downloading = running.0 > 0 && running.1 > 0;
            let label = if !client.android {
                "Info".to_owned()
            } else if downloading {
                format!("{:.0}%", (running.0 as f32 / running.1 as f32 * 100.0).clamp(0.0, 100.0))
            } else {
                "Download".to_owned()
            };
            ui.rounded(button[0], button[1], button[2], button[3], 12.0,
                if client.android { my3_accent() } else { my3_surface() });
            ui.text_centered(Face::Medium, 8.6, button[0] + 25.0, button[1] + 7.0,
                if client.android { my3_on_accent() } else { my3_muted() }, &label);
            self.targets.push((button, Action::OpenClientBuild(index as u8)));
            self.targets.push((card, Action::OpenClientBuild(index as u8)));
            self.list_targets.push((card, Action::OpenClientBuild(index as u8)));
        }
        ui.set_clip(None);
        self.list_view = Some([view_top, view_bottom, max_scroll]);
        self.draw_client_build_sheet(ui, content_x, content_w, h);
    }

    /// The sheet behind a card's "Get": the builds the project publishes for a phone, each one
    /// a link to the project's own page, the store listing or its release page. The sheet never
    /// downloads or installs anything itself; the browser does, from the project.
    fn draw_client_build_sheet(&mut self, ui: &mut Ui, content_x: f32, content_w: f32, h: f32) {
        use crate::vortex_launcher_kit::clients;
        let Some(index) = self.catalog.client_build else {
            return;
        };
        let Some(client) = clients::ALL.get(index) else {
            return;
        };
        let build = crate::updater::client_builds(client.name);
        let client_name = client.name;
        // A scrim over the page and the sheet centred on it, sized to the links it has.
        ui.fill(0.0, 0.0, ui.w, ui.h, color::with_alpha(0x000000, 0.55));
        // The sheet is only as tall as what it has to show: a Download/Install row for an
        // Android client, one row per link, and either way the Close button under them.
        let sheet_h = match (&build, client.android) {
            (Some(build), true) => 112.0 + 52.0 + build.links.len() as f32 * 40.0,
            (Some(build), false) => 112.0 + build.links.len() as f32 * 40.0,
            (None, _) => 192.0,
        }
        .min(h - 40.0);
        let sheet_w = content_w.min(420.0);
        let sx = content_x + (content_w - sheet_w) * 0.5;
        let sy = (h - sheet_h) * 0.5;
        ui.rounded(sx, sy, sheet_w, sheet_h, 20.0, my3_card_bg());
        ui.border(sx, sy, sheet_w, sheet_h, 20.0, my3_card_border());
        self.targets.push(([0.0, 0.0, ui.w, sy], Action::CloseClientBuild));
        self.targets.push(([0.0, sy + sheet_h, ui.w, ui.h], Action::CloseClientBuild));

        let title = ui.fit_text(Face::SemiBold, 15.0, client.name, sheet_w - 40.0);
        ui.text(Face::SemiBold, 15.0, sx + 20.0, sy + 16.0, my3_text(), &title);
        let sub = match &build {
            Some(build) => format!(
                "For this phone: {}  •  Android {}+  •  MC {}",
                build.abi, build.min_android, client.targets
            ),
            None => format!("Desktop only — built for Minecraft {}", client.targets),
        };
        ui.text(Face::Regular, 10.5, sx + 20.0, sy + 38.0, my3_muted(),
            &ui.fit_text(Face::Regular, 10.5, &sub, sheet_w - 40.0));
        ui.text(Face::Regular, 10.0, sx + 20.0, sy + 56.0,
            color::with_alpha(my3_muted(), 0.85),
            &ui.fit_text(Face::Regular, 10.0,
                "Every byte comes from the project's own release page: Vortex+ never repacks a client.",
                sheet_w - 40.0));

        // Download starts the APK transfer inside the launcher; once it is here the same row
        // becomes Install, which hands it to Android's installer. A desktop-only client gets no
        // such row: its own page is the only honest place to send a phone.
        let ready = crate::updater::client_apk_ready()
            .filter(|(owner, _)| owner == client_name)
            .map(|(_, path)| path);
        match &build {
            Some(build) if client.android => {
                let state = horizon_client::client_catalog::clients::client_transfer_state();
                let busy = state.0 > 0 && state.1 > 0;
                let primary = [sx + 16.0, sy + 78.0, sheet_w - 32.0, 40.0];
                let (label, note) = if let Some(apk) = ready.as_ref() {
                    (format!("Install {client_name}"), format!("Downloaded: {}", apk.file_name().unwrap_or_default().to_string_lossy()))
                } else if busy {
                    (format!("Downloading… {:.0}%", (state.0 as f32 / state.1 as f32 * 100.0).clamp(0.0, 100.0)), format!("{:.1} of {:.1} MB", state.0 as f32 / 1_048_576.0, state.1 as f32 / 1_048_576.0))
                } else if horizon_client::client_catalog::clients::apk_source(client_name).is_some() {
                    (
                        format!("Download {client_name}"),
                        "The APK for this phone, from the project's own release".to_owned(),
                    )
                } else {
                    // No APK on GitHub: its own site or the Play Store has the build.
                    (
                        format!("Open {client_name}'s page"),
                        "This one installs from its own site or the Play Store".to_owned(),
                    )
                };
                ui.rounded(primary[0], primary[1], primary[2], primary[3], 12.0,
                    if ready.is_some() { my3_accent() } else { my3_surface() });
                ui.border(primary[0], primary[1], primary[2], primary[3], 12.0, my3_accent());
                ui.text(Face::SemiBold, 11.5, primary[0] + 12.0, primary[1] + 8.0, my3_text(),
                    &ui.fit_text(Face::SemiBold, 11.5, &label, primary[2] - 24.0));
                ui.text(Face::Regular, 9.5, primary[0] + 12.0, primary[1] + 25.0,
                    color::with_alpha(my3_muted(), 0.9),
                    &ui.fit_text(Face::Regular, 9.5, &note, primary[2] - 24.0));
                if ready.is_some() {
                    self.targets.push((primary, Action::InstallClientApk(index as u8)));
                    self.list_targets.push((primary, Action::InstallClientApk(index as u8)));
                } else if busy {
                    // While it runs the row is a progress bar, not a button that restarts it.
                    let progress = (state.0 as f32 / state.1 as f32).clamp(0.0, 1.0);
                    ui.rounded(primary[0] + 1.0, primary[1] + 38.0 - 4.0,
                        (primary[2] - 2.0) * progress, 3.0, 1.5, my3_accent());
                } else {
                    self.targets.push((primary, Action::DownloadClient(index as u8)));
                    self.list_targets.push((primary, Action::DownloadClient(index as u8)));
                }
                // The project's own page stays one tap away, under the primary row.
                for (link, (label, url)) in build.links.iter().enumerate() {
                    let row = [sx + 16.0, sy + 124.0 + link as f32 * 40.0, sheet_w - 32.0, 34.0];
                    ui.rounded(row[0], row[1], row[2], row[3], 10.0, my3_surface());
                    ui.text(Face::Medium, 10.5, row[0] + 12.0, row[1] + 9.0, my3_muted(),
                        &ui.fit_text(Face::Medium, 10.5, label, row[2] - 40.0));
                    ui.icon(Icon::ArrowRight, row[0] + row[2] - 24.0, row[1] + 10.0, 13.0, my3_accent());
                    self.targets.push((row, Action::OpenClientLink(index as u8, link as u8)));
                    self.list_targets.push((row, Action::OpenClientLink(index as u8, link as u8)));
                }
            }
            _ => {
                // Desktop-only: nothing to download on a phone, only the project's own links.
                for (link, (label, url)) in build.iter().flat_map(|b| b.links.iter()).enumerate() {
                    let row = [sx + 16.0, sy + 78.0 + link as f32 * 40.0, sheet_w - 32.0, 34.0];
                    ui.rounded(row[0], row[1], row[2], row[3], 10.0, my3_surface());
                    ui.text(Face::Medium, 10.5, row[0] + 12.0, row[1] + 9.0, my3_muted(),
                        &ui.fit_text(Face::Medium, 10.5, label, row[2] - 40.0));
                    ui.icon(Icon::ArrowRight, row[0] + row[2] - 24.0, row[1] + 10.0, 13.0, my3_accent());
                    self.targets.push((row, Action::OpenClientLink(index as u8, link as u8)));
                    self.list_targets.push((row, Action::OpenClientLink(index as u8, link as u8)));
                }
            }
            None => {
                let note = "No Android build: use the card's page for the desktop launcher.";
                ui.text(Face::Regular, 10.5, sx + 20.0, sy + 82.0, my3_muted(),
                    &ui.fit_text(Face::Regular, 10.5, note, sheet_w - 40.0));
                let row = [sx + 16.0, sy + 106.0, sheet_w - 32.0, 38.0];
                ui.rounded(row[0], row[1], row[2], row[3], 12.0, my3_surface());
                ui.text(Face::Medium, 11.5, row[0] + 12.0, row[1] + 11.0, my3_text(),
                    "Open the project's page");
                self.targets.push((row, Action::OpenClient(index as u8)));
                self.list_targets.push((row, Action::OpenClient(index as u8)));
            }
        }
        let close = [sx + sheet_w - 84.0, sy + sheet_h - 44.0, 68.0, 30.0];
        if build.is_some() {
            ui.rounded(close[0], close[1], close[2], close[3], 12.0, my3_surface());
            ui.centered_fit(Face::Medium, 11.0, close, my3_muted(), "Close");
            self.targets.push((close, Action::CloseClientBuild));
        }
    }

    /// The theme shelf: every preset as a live swatch, one tap to apply.
    fn draw_theme_shelf(&mut self, ui: &mut Ui, content_x: f32, content_w: f32, h: f32) {
        // Back to whichever page opened the shelf (Settings, usually).
        ui.icon(Icon::ArrowLeft, content_x, 15.0, 18.0, my3_text());
        ui.text(Face::Medium, 13.5, content_x + 24.0, 15.0, my3_text(), "Back");
        self.targets.push((
            [content_x, 8.0, 76.0, 30.0],
            Action::Page(self.catalog.theme_shelf_return_page),
        ));
        ui.text(Face::SemiBold, 20.0, content_x + 92.0, 12.0, my3_text(), "Themes");
        ui.text(
            Face::Regular,
            10.5,
            content_x,
            72.0,
            my3_muted(),
            "Tap a card: the whole launcher takes its colours at once.",
        );
        let columns = if content_w >= 420.0 { 3 } else { 2 };
        let card_h = 72.0;
        let shelf_top = 92.0;
        let rects = crate::vortex_launcher_kit::theme_gallery::layout(
            content_x,
            shelf_top,
            content_w,
            columns,
            card_h,
            10.0,
        );
        let active = self.catalog.config.theme.preset;
        for ([x, y, w, ch], preset) in &rects {
            let swatch = crate::vortex_launcher_kit::theme_gallery::Swatch::of(*preset);
            // The card is the swatch: its own background, a strip of its surface and its accent,
            // so a player sees the theme rather than reading its name.
            ui.rounded(*x, *y, *w, *ch, 14.0, swatch.bg);
            ui.rounded(*x + 8.0, *y + 8.0, *w - 16.0, 22.0, 8.0, swatch.surface);
            ui.rounded(*x + 8.0, *y + 36.0, (*w * 0.42).max(24.0), 8.0, 4.0, swatch.accent);
            ui.border(
                *x,
                *y,
                *w,
                *ch,
                14.0,
                if *preset == active { swatch.accent } else { color::with_alpha(swatch.text, 0.16) },
            );
            let label = ui.fit_text(Face::Medium, 11.0, preset.label(), *w - 20.0);
            ui.text(Face::Medium, 11.0, *x + 10.0, *y + 48.0, swatch.text, &label);
            if *preset == active {
                ui.icon(Icon::Check, *x + *w - 22.0, *y + 10.0, 13.0, swatch.accent);
            }
            self.targets.push(([*x, *y, *w, *ch], Action::ThemeShelfPick(*preset)));
        }
        // Every card is laid out inside `content_w`, so none of them reaches the dock.
        let used = crate::vortex_launcher_kit::theme_gallery::height(columns, card_h, 10.0);
        let note_y = shelf_top + used + 14.0;
        if note_y + 30.0 < h {
            let note = if active == horizon_client::ui_theme::ThemePreset::Custom {
                "Custom is on: Settings › Theme sets its three colours."
            } else {
                "Solid, gradient and live backgrounds are in Settings › Theme."
            };
            ui.text(Face::Regular, 10.0, content_x, note_y, my3_muted(), note);
        }
    }

    /// The music page's three modals (sort, downloads, save-to-playlist). The old page drew them
    /// inline; the new stage is drawn first and these are laid over it, so they are asked for by
    /// name and never inherited by accident. Each clears `targets` when it opens, so the page's own
    /// controls cannot be pressed through it.
    fn draw_music_modals(&mut self, ui: &mut Ui, w: f32, full_h: f32, ime_top_dp: Option<f32>) {
        use horizon_client::internet_music::{self, format_bytes, format_duration, MusicSort};
        // Every value the modals read, because the old page's whole preamble lived in the stage
        // this was split out of.
        let playlists = internet_music::playlists();
        let downloads = internet_music::active_downloads();
        // Sort By Modal
        if self.catalog.music_sort_modal {
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            ui.rounded(0.0, 0.0, w, full_h, 0.0, horizon_client::hud::rgba(6, 5, 12, 195));
            let mw = (w - 36.0).clamp(280.0, 360.0);
            let mh = 278.0;
            let mx = (w - mw) * 0.5;
            let my = ((full_h - mh) * 0.5).max(12.0);
            ui.rounded(mx, my, mw, mh, 20.0, my3_surface());
            ui.border(mx, my, mw, mh, 20.0, my3_accent());
            ui.text(Face::SemiBold, 16.5, mx + 18.0, my + 16.0, my3_text(), "Sort Songs By");
            button(
                ui,
                &mut self.targets,
                [mx + mw - 86.0, my + 12.0, 70.0, 30.0],
                "Close",
                Action::MusicCloseSort,
                false,
            );
            for (si, sort_opt) in MusicSort::ALL.iter().enumerate() {
                let ry = my + 58.0 + si as f32 * 48.0;
                let selected = self.catalog.music_sort == *sort_opt;
                button(
                    ui,
                    &mut self.targets,
                    [mx + 18.0, ry, mw - 36.0, 40.0],
                    sort_opt.label(),
                    Action::MusicSetSort(*sort_opt),
                    selected,
                );
            }
        } else if self.catalog.music_downloads_modal {
            // Concurrent Song Downloads Progress Modal
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            ui.rounded(0.0, 0.0, w, full_h, 0.0, horizon_client::hud::rgba(6, 5, 12, 195));
            let mw = (w - 36.0).clamp(320.0, 480.0);
            let mh = (full_h - 36.0).clamp(240.0, 390.0);
            let mx = (w - mw) * 0.5;
            let my = ((full_h - mh) * 0.5).max(12.0);
            ui.rounded(mx, my, mw, mh, 20.0, my3_surface());
            ui.border(mx, my, mw, mh, 20.0, my3_accent());
            ui.text(
                Face::SemiBold,
                16.5,
                mx + 18.0,
                my + 16.0,
                my3_text(),
                "Song Downloads",
            );
            button(
                ui,
                &mut self.targets,
                [mx + mw - 86.0, my + 12.0, 70.0, 30.0],
                "Close",
                Action::MusicCloseDownloads,
                false,
            );
            if downloads.iter().any(|d| d.done) {
                button(
                    ui,
                    &mut self.targets,
                    [mx + mw - 196.0, my + 12.0, 102.0, 30.0],
                    "Clear Done",
                    Action::MusicClearFinishedDownloads,
                    false,
                );
            }
            if downloads.is_empty() {
                ui.text(
                    Face::Regular,
                    12.5,
                    mx + 18.0,
                    my + 68.0,
                    my3_muted(),
                    "No active or recent song downloads. Tap the Download icon on any song!",
                );
            } else {
                let mut dy = my + 56.0;
                for dl in downloads.iter().rev() {
                    if dy + 54.0 > my + mh - 14.0 {
                        break;
                    }
                    ui.rounded(mx + 16.0, dy, mw - 32.0, 48.0, 12.0, my3_card_bg());
                    ui.border(mx + 16.0, dy, mw - 32.0, 48.0, 12.0, my3_card_border());
                    let title_fit = ui.fit_text(Face::SemiBold, 12.5, &dl.title, mw - 160.0);
                    ui.text(Face::SemiBold, 12.5, mx + 26.0, dy + 6.0, my3_text(), &title_fit);
                    let status_txt = if let Some(err) = &dl.error {
                        format!("Failed: {err}")
                    } else if dl.done {
                        format!("Saved ({})", format_bytes(dl.downloaded_bytes))
                    } else if let Some(tot) = dl.total_bytes.filter(|t| *t > 0) {
                        format!(
                            "{} / {}",
                            format_bytes(dl.downloaded_bytes),
                            format_bytes(tot)
                        )
                    } else {
                        format!("{}...", format_bytes(dl.downloaded_bytes))
                    };
                    let st_fit = ui.fit_text(Face::Regular, 10.5, &status_txt, 140.0);
                    ui.text(
                        Face::Regular,
                        10.5,
                        mx + mw - 156.0,
                        dy + 7.0,
                        my3_muted(),
                        &st_fit,
                    );
                    let prog_w = mw - 52.0;
                    let frac = if dl.done && dl.error.is_none() {
                        1.0
                    } else if let Some(tot) = dl.total_bytes.filter(|t| *t > 0) {
                        (dl.downloaded_bytes as f32 / tot as f32).clamp(0.0, 1.0)
                    } else {
                        0.35
                    };
                    ui.rounded(mx + 26.0, dy + 31.0, prog_w, 6.0, 3.0, my3_surface());
                    ui.rounded(
                        mx + 26.0,
                        dy + 31.0,
                        (prog_w * frac).max(6.0),
                        6.0,
                        3.0,
                        my3_accent(),
                    );
                    dy += 54.0;
                }
            }
        } else if let Some(track) = self.catalog.music_save_modal.clone() {
            // Save-to-Playlist Modal Window (opened by tapping "+" beside a song's icon)
            self.targets.clear();
            self.list_targets.clear();
            self.list_view = None;
            ui.rounded(
                0.0,
                0.0,
                w,
                full_h,
                0.0,
                horizon_client::hud::rgba(6, 5, 12, 195),
            );
            let mw = (w - 36.0).clamp(320.0, 480.0);
            let mh = (full_h - 32.0).clamp(260.0, 390.0);
            let mx = (w - mw) * 0.5;
            let max_my = ime_top_dp.map_or(full_h - mh - 12.0, |t| (t - mh - 10.0).max(10.0));
            let my = ((full_h - mh) * 0.5).min(max_my).max(10.0);
            ui.rounded(mx, my, mw, mh, 20.0, my3_surface());
            ui.border(mx, my, mw, mh, 20.0, my3_accent());

            ui.text(
                Face::SemiBold,
                16.5,
                mx + 18.0,
                my + 16.0,
                my3_text(),
                "Save Song to Playlist",
            );
            button(
                ui,
                &mut self.targets,
                [mx + mw - 86.0, my + 12.0, 70.0, 30.0],
                "Close",
                Action::MusicCloseSave,
                false,
            );

            let t_fit = ui.fit_text(Face::Medium, 13.0, &track.title, mw - 36.0);
            let a_fit = ui.fit_text(
                Face::Regular,
                11.0,
                &format!("{} • {}", track.artist, format_duration(track.duration_secs)),
                mw - 36.0,
            );
            ui.text(Face::Medium, 13.0, mx + 18.0, my + 46.0, my3_accent(), &t_fit);
            ui.text(Face::Regular, 11.0, mx + 18.0, my + 64.0, my3_muted(), &a_fit);

            // User playlist choices (exclude virtual Downloaded / Exported Music's)
            let list_y = my + 90.0;
            let list_h = (mh - 196.0).max(76.0);
            let row_step = 42.0;
            let mut row_idx = 0usize;
            for (pi, pl) in playlists.iter().enumerate() {
                if internet_music::is_virtual_playlist(&pl.name) {
                    continue;
                }
                let ry = list_y + row_idx as f32 * row_step;
                if ry + 36.0 > list_y + list_h {
                    break;
                }
                row_idx += 1;
                let already = pl
                    .tracks
                    .iter()
                    .any(|t| t.id == track.id || t.stream_url == track.stream_url);
                let label = if already {
                    format!("{} ({}) • Saved", pl.name, pl.tracks.len())
                } else {
                    format!("{} ({})", pl.name, pl.tracks.len())
                };
                button(
                    ui,
                    &mut self.targets,
                    [mx + 18.0, ry, mw - 36.0, 36.0],
                    &label,
                    Action::MusicAddToPlaylist(pi),
                    already,
                );
            }

            // Create New Playlist + Add
            let create_label_y = my + mh - 94.0;
            ui.text(
                Face::Medium,
                12.0,
                mx + 18.0,
                create_label_y,
                my3_text(),
                "Or create a new playlist:",
            );
            let input_y = my + mh - 70.0;
            let btn_w = 122.0;
            let inp_w = (mw - 44.0 - btn_w).max(120.0);
            let new_pl_rect = ui.text_field(
                mx + 18.0,
                input_y,
                inp_w,
                36.0,
                "",
                &self.catalog.music_new_playlist_name,
                "Playlist name...",
                self.catalog.editing == Some("music_new_playlist"),
            );
            self.targets
                .push((new_pl_rect, Action::Field("music_new_playlist")));
            button(
                ui,
                &mut self.targets,
                [mx + 24.0 + inp_w, input_y, btn_w, 36.0],
                "Create & Save",
                Action::MusicCreateAndAdd,
                true,
            );
        }
    }

    /// The music page's new stage: a now-playing card over a shelf of the results, with one control
    /// bar. It reads the same catalogue fields the old page did and reports the same actions, so
    /// playback, downloads and playlists are unchanged.
    fn draw_music_stage(&mut self, ui: &mut Ui, w: f32, h: f32, ime_top_dp: Option<f32>) {
        use horizon_client::internet_music;
        if !self.catalog.music_fetched_initial
            && !self.catalog.music_searching
            && self.catalog.music_results.is_empty()
        {
            self.catalog.search_music(&self.home);
        }
        let snap = internet_music::snapshot();
        // The badge counts what is still coming down, not what has finished.
        let downloads = internet_music::active_downloads()
            .iter()
            .filter(|job| !job.done)
            .count();
        // Favorites is read once for the whole shelf: the heart is filled from it, and a tap
        // on one writes straight back through the same playlist.
        let favorites: Vec<String> = internet_music::playlists()
            .into_iter()
            .find(|p| p.name.eq_ignore_ascii_case("Favorites"))
            .map(|p| p.tracks.into_iter().map(|t| t.id).collect())
            .unwrap_or_default();
        let rows: Vec<crate::vortex_pages::music::Row> = self
            .catalog
            .music_results
            .iter()
            .map(|track| crate::vortex_pages::music::Row {
                id: track.id.clone(),
                title: track.title.clone(),
                artist: track.artist.clone(),
                duration_secs: track.duration_secs,
                // Saved means on disk, not merely previewed: the catalogue's icon cache holds
                // artwork for results that were never downloaded.
                downloaded: horizon_client::internet_music::is_track_downloaded(track),
                playing: snap.current_title == track.title && snap.current_artist == track.artist,
                favorite: favorites.iter().any(|id| id == &track.id),
            })
            .collect();
        // A paused page with nothing left to animate stops asking for frames: the stage's
        // breathing glow is the only thing left moving, and on a phone that asked Auto to
        // settle it holds still. The cards' entrance and a live track keep the fast pace.
        let settled = snap.has_track()
            && !snap.playing
            && self.anim.music_age > 1.4
            && matches!(
                self.anim.tier,
                horizon_client::launcher_profile::AutoTier::Steady
                    | horizon_client::launcher_profile::AutoTier::Still
            );
        self.anim.music_settled = settled;
        let view = crate::vortex_pages::music::View {
            rows: &rows,
            tab_discover: !self.catalog.music_tab_playlists,
            query: &self.catalog.music_query,
            status: &self.catalog.music_status,
            page: self.catalog.music_page,
            has_next: self.catalog.music_has_next,
            now_title: &snap.current_title,
            now_artist: &snap.current_artist,
            position_ms: snap.position_ms,
            duration_ms: snap.duration_ms,
            playing: snap.playing,
            muted: snap.muted,
            volume: snap.volume,
            buffering: snap.buffering,
            downloads,
            scroll: self.catalog.music_scroll,
            opened_for: self.anim.music_age,
            // A settled page holds its breath at the top of the curve instead of animating it.
            clock: if settled { 0.0 } else { self.anim.music_clock },
        };
        // The page is drawn only above the keyboard, so the Ask/Search field it opens stays
        // visible while it is typed into.
        let h = ime_top_dp.map_or(h, |top| h.min(top));
        let size = (w, h);
        let rows_len = rows.len();
        // The artwork the catalogue already decoded, keyed by track id.
        let icons = &self.catalog.music_icons;
        let mut art = |ui: &mut Ui, key: &str, x: f32, y: f32, side: f32| -> bool {
            match icons.get(key) {
                Some((iw, ih, rgba)) => ui.image(key, *iw, *ih, rgba, x, y, side, side),
                None => false,
            }
        };
        // The music page is full-bleed: it owns the whole screen and the dock is drawn over it.
        crate::vortex_pages::music::draw(ui, [0.0, 0.0], &view, size, &mut art);
        // The page module draws the controls; their rects are recorded here so the launcher's own
        // hit testing (and the keyboard focus) sees them exactly as drawn.
        for (rect, press) in crate::vortex_pages::music::controls(size) {
            if let Some(action) = music_press_action(press) {
                self.targets.push((rect, action));
            }
        }
        // The seek bar is positional: it is cut into segments, one target each, so a press
        // anywhere on it seeks to that point rather than only to the bar's left edge.
        for (rect, press) in crate::vortex_pages::music::seek_targets(size) {
            if let Some(action) = music_press_action(press) {
                self.targets.push((rect, action));
            }
        }
        // Only the cards on screen register, so a press can never hit a row that is scrolled away.
        for (rect, press) in
            crate::vortex_pages::music::row_targets(rows_len, size, self.catalog.music_scroll)
        {
            if let Some(action) = music_press_action(press) {
                self.targets.push((rect, action));
            }
        }
        // The shelf scrolls with the same drag and keyboard path as every other list.
        self.list_view = Some(crate::vortex_pages::music::scroll_view(rows_len, size));
    }
}

/// Turns the music page's own press into the launcher's action: the same one the old page used, so
/// the queue, the downloads and the playlists behave identically.
fn music_press_action(press: crate::vortex_pages::music::Press) -> Option<Action> {
    use crate::vortex_pages::music::Press;
    Some(match press {
        Press::Play(i) => Action::MusicPlayResult(i),
        Press::Download(i) => Action::MusicDownloadResult(i),
        Press::Save(i) => Action::MusicOpenSaveResult(i),
        Press::Prev => Action::MusicPrev,
        Press::Next => Action::MusicNext,
        Press::TogglePause => Action::MusicTogglePause,
        Press::Mute => Action::MusicToggleMute,
        Press::Volume(d) => Action::MusicStepVolume(d as f32 * 0.15),
        Press::Seek(frac) => Action::MusicSeekFrac(frac),
        Press::Search => Action::MusicSearch,
        Press::TypeQuery => Action::Field("music_query"),
        Press::TabDiscover => Action::MusicTab(false),
        Press::TabPlaylists => Action::MusicTab(true),
        Press::OpenDownloads => Action::MusicOpenDownloads,
        Press::Sort => Action::MusicOpenSort,
        Press::Favorite(i) => Action::MusicToggleFavorite(i),
        Press::Page(d) if d < 0 => Action::MusicPrevPage,
        Press::Page(_) => Action::MusicNextPage,
        Press::Close => Action::CloseMusic,
    })
}
