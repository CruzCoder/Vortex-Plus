#!/usr/bin/env python3
"""Build the GitHub Pages `_site` directory with all 3 direct Release APK downloads."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import urllib.request
import zipfile

DISALLOWED = re.compile(
    r"(debug|dev|pre[-_.]?release|alpha|beta|rc\d*|nightly|snapshot|canary|unsigned)",
    re.I,
)
TARGET_NAMES = {
    "arm64": "Vortex+For64Bit.apk",
    "armv7": "Vortex+For32Bit.apk",
    "universal": "Vortex+Universal.apk",
}


def api_get(url: str, token: str):
    req = urllib.request.Request(
        url,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "User-Agent": "VortexPlus-Pages-Sync",
        },
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def download_file(url: str, dest: Path, token: str) -> None:
    req = urllib.request.Request(
        url,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/octet-stream",
            "User-Agent": "VortexPlus-Pages-Sync",
        },
    )
    with urllib.request.urlopen(req, timeout=180) as resp, open(dest, "wb") as f:
        shutil.copyfileobj(resp, f)


def verify_apk(path: Path, asset: dict) -> str:
    """Reject incomplete downloads and API error bodies before publishing them."""
    if path.stat().st_size != asset.get("size") or not zipfile.is_zipfile(path):
        raise ValueError(f"Invalid or incomplete APK: {asset.get('name', path.name)}")
    with zipfile.ZipFile(path) as archive:
        if "AndroidManifest.xml" not in archive.namelist():
            raise ValueError(f"Missing Android manifest: {path.name}")
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    expected = asset.get("digest") or ""
    if expected.startswith("sha256:") and digest != expected[7:].lower():
        raise ValueError(f"Checksum mismatch: {path.name}")
    return digest


def match_abi(name: str):
    lower = name.lower()
    if not lower.endswith(".apk") or DISALLOWED.search(lower):
        return None
    # The names this site hands out, which need not spell an ABI ("Vortex+For64Bit.apk").
    for abi, filename in TARGET_NAMES.items():
        if lower == filename.lower():
            return abi
    if "universal" in lower:
        return "universal"
    if "arm64" in lower or "aarch64" in lower or "for64bit" in lower:
        return "arm64"
    if "armeabi-v7a" in lower or "armv7" in lower or "armeabi" in lower:
        return "armv7"
    return None


def populate_from_run(run_id: str, repo: str, out_dir: Path, manifest: dict, run_meta: dict) -> bool:
    with tempfile.TemporaryDirectory() as tmp:
        run_dir = Path(tmp) / str(run_id)
        res = subprocess.run(
            ["gh", "run", "download", str(run_id), "--repo", repo, "--dir", str(run_dir)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if res.returncode != 0:
            return False
        found_files = {}
        for build_json in run_dir.rglob("BUILD.json"):
            meta = json.loads(build_json.read_text(encoding="utf-8"))
            if meta.get("profile") != "release":
                return False
        for apk in run_dir.rglob("*.apk"):
            abi = match_abi(apk.name)
            if abi and abi not in found_files:
                found_files[abi] = apk
        if len(found_files) != 3:
            return False
        sha = run_meta.get("headSha") or os.environ.get("GITHUB_SHA", "")
        sha_short = sha[:7]
        manifest.update(
            {
                "status": "ready",
                "tag_name": "v1.1.2",
                "version": "1.1.2",
                "name": "Vortex+ 1.1.2",
                "published_at": run_meta.get("createdAt") or "",
                "commit": sha,
                "notes": (
                    f"Official Release v1.1.2 (commit {sha_short or 'latest'}). "
                    "Signed Release channel — no debug, no pre-release."
                ),
            }
        )
        for abi, apk in found_files.items():
            dest = out_dir / TARGET_NAMES[abi]
            shutil.copyfile(apk, dest)
            data = dest.read_bytes()
            manifest["assets"][abi] = {
                "filename": TARGET_NAMES[abi],
                "url": f"./downloads/{TARGET_NAMES[abi]}",
                "size_bytes": len(data),
                "size_mb": f"{len(data) / (1024 * 1024):.1f} MB",
                "sha256": hashlib.sha256(data).hexdigest(),
            }
        return True


def link_release(repo: str, tag: str, token: str) -> dict:
    """A manifest for a site whose buttons send players to an existing release.

    Nothing is downloaded and nothing is measured here: every size and digest is read from the
    release's own asset metadata, so a page built this way cannot advertise a file that is not
    attached. The download address is the release's public URL, which keeps working when the
    release is re-uploaded in place.
    """
    release = api_get(f"https://api.github.com/repos/{repo}/releases/tags/{tag}", token)
    names = {
        "arm64": "Vortex+For64Bit.apk",
        "armv7": "Vortex+For32Bit.apk",
        "universal": "Vortex+Universal.apk",
    }
    assets = {}
    for abi, filename in names.items():
        match = next((a for a in release.get("assets", []) if a.get("name") == filename), None)
        if match is None:
            raise SystemExit(f"{repo}@{tag} has no {filename}")
        size = int(match["size"])
        assets[abi] = {
            "filename": filename,
            "size_bytes": size,
            "size_mb": f"{size / 1048576:.1f} MB",
            "sha256": str(match.get("digest") or "").removeprefix("sha256:"),
            "url": match.get("browser_download_url")
            or f"https://github.com/{repo}/releases/download/{tag}/{filename.replace('+', '%2B')}",
        }
    version = tag.removeprefix("v")
    return {
        "status": "ready",
        "tag_name": tag,
        "version": version,
        "name": release.get("name") or f"Vortex+ {version}",
        "published_at": release.get("updated_at") or release.get("published_at") or "",
        "head_sha": release.get("target_commitish") or "",
        "notes": (release.get("body") or "").split("\n\n")[0],
        "assets": assets,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--run-id", help="Exact Vortex+ APK workflow run ID to bundle")
    parser.add_argument("--site", type=Path, default=Path("_site"))
    parser.add_argument(
        "--no-apk",
        action="store_true",
        help="assemble the site (page, gallery, fonts, media) without downloading the APKs",
    )
    parser.add_argument(
        "--link-release",
        metavar="REPO@TAG",
        help="assemble without downloading, and point the download buttons at an existing "
        "release's own assets (e.g. CruzCoder/Vortex-Plus@v1.2.0); sizes and SHA-256 come "
        "from the release metadata, so the page never states a number it did not read",
    )
    args = parser.parse_args()

    token = os.environ["GH_TOKEN"]
    site = args.site
    if site.exists():
        shutil.rmtree(site)
    downloads = site / "downloads"
    media = site / "assets" / "media"
    shutil.copytree(Path("website"), site)
    downloads.mkdir(parents=True, exist_ok=True)
    media.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(Path("packaging/android/media/intro.mp4"), media / "intro.mp4")
    # The page draws its screens with the gallery's own code (`design/night-screens/`), and its type
    # with the theme's own cuts, so both travel with the site.
    gallery = site / "gallery"
    gallery.mkdir(parents=True, exist_ok=True)
    for name in ("screens.js", "sky.js", "frame.js", "character.js", "mark.js", "icons.js", "wordmark.js", "block.js", "gallery.css"):
        shutil.copyfile(Path("design/night-screens") / name, gallery / name)
    shutil.copytree(Path("crates/horizon-theme/fonts"), gallery / "fonts")
    shutil.copyfile(Path("crates/horizon-theme/tokens.css"), site / "assets" / "tokens.css")
    # The mark, in the theme's own SVG, for the tab and the social card.
    mark = Path("docs/media/brand/mark.svg")
    if mark.exists():
        shutil.copyfile(mark, site / "assets" / "vortex-mark.svg")
    shutil.copyfile(Path("docs/media/vortex-plus/intro.gif"), site / "assets" / "media" / "intro.gif")
    (site / ".nojekyll").write_text("", encoding="utf-8")

    if args.no_apk or args.link_release:
        # A local look: everything but the APKs. The page falls back to its own numbers and sends
        # the download buttons to the release page, unless a release's assets are linked below.
        (site / "assets" / "media" / "intro.gif").write_bytes(
            Path("docs/media/vortex-plus/intro.gif").read_bytes()
        )
        manifest = json.loads((site / "latest-release.json").read_text(encoding="utf-8"))
        (site / "latest-release.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        if args.link_release:
            repo, _, tag = args.link_release.partition("@")
            if not repo or not tag:
                print("--link-release wants REPO@TAG", flush=True)
                return 2
            manifest = link_release(repo, tag, token)
            (site / "latest-release.json").write_text(
                json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
            )
            for abi, asset in manifest["assets"].items():
                print(f'{abi}: {asset["filename"]} {asset["size_mb"]} {asset["sha256"]}', flush=True)
        print(f"Prepared {site} without APKs", flush=True)
        return 0

    manifest = {
        "status": "pending_deploy",
        "tag_name": "v1.1.2",
        "version": "1.1.2",
        "name": "Vortex+ Release",
        "published_at": "",
        "notes": "Official signed Release APK builds: Vortex+For64Bit (arm64-v8a), Vortex+For32Bit (armeabi-v7a) and Vortex+Universal.",
        "assets": {},
    }

    bundled = False
    if args.run_id:
        run_info = api_get(f"https://api.github.com/repos/{args.repo}/actions/runs/{args.run_id}", token)
        bundled = populate_from_run(
            args.run_id,
            args.repo,
            downloads,
            manifest,
            {
                "headSha": run_info.get("head_sha", ""),
                "createdAt": run_info.get("created_at") or run_info.get("updated_at", ""),
                "runNumber": str(run_info.get("run_number", "")),
            },
        )

    if not bundled:
        releases = api_get(f"https://api.github.com/repos/{args.repo}/releases?per_page=30", token)
        selected_release = None
        selected_assets = {}
        for rel in releases:
            if rel.get("draft") or rel.get("prerelease"):
                continue
            tag_text = f"{rel.get('tag_name', '')} {rel.get('name', '')}"
            if DISALLOWED.search(tag_text):
                continue
            found = {}
            for asset in rel.get("assets", []):
                abi = match_abi(asset.get("name", ""))
                if abi and abi not in found:
                    found[abi] = asset
            if len(found) == 3:
                selected_release = rel
                selected_assets = found
                break

        if selected_release is not None:
            tag = selected_release.get("tag_name", "v1.1.2").strip()
            manifest.update(
                {
                    "status": "ready",
                    "tag_name": tag,
                    "version": tag.lstrip("vV"),
                    "name": selected_release.get("name") or tag,
                    "published_at": selected_release.get("published_at") or "",
                    "notes": selected_release.get("body") or manifest["notes"],
                }
            )
            for abi, asset in selected_assets.items():
                dest = downloads / TARGET_NAMES[abi]
                print(f"Downloading release asset {asset['name']} -> {dest}", flush=True)
                download_file(asset["url"], dest, token)
                digest = verify_apk(dest, asset)
                size = dest.stat().st_size
                manifest["assets"][abi] = {
                    "filename": TARGET_NAMES[abi],
                    "url": f"./downloads/{TARGET_NAMES[abi]}",
                    "size_bytes": size,
                    "size_mb": f"{size / (1024 * 1024):.1f} MB",
                    "sha256": digest,
                }
            bundled = True

    if not bundled:
        runs = json.loads(
            subprocess.check_output(
                [
                    "gh",
                    "run",
                    "list",
                    "--repo",
                    args.repo,
                    "--workflow",
                    "vortex-plus.yml",
                    "--status",
                    "success",
                    "--limit",
                    "15",
                    "--json",
                    "databaseId,createdAt,headSha,number",
                ],
                text=True,
            )
        )
        for run in runs:
            if populate_from_run(
                str(run["databaseId"]),
                args.repo,
                downloads,
                manifest,
                {
                    "headSha": run.get("headSha", ""),
                    "createdAt": run.get("createdAt", ""),
                    "runNumber": str(run.get("number", "")),
                },
            ):
                bundled = True
                break

    if not bundled:
        raise SystemExit("Failed to bundle all 3 release APKs (arm64, armv7, universal)")

    (site / "latest-release.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(
        "Prepared latest-release.json:",
        json.dumps({k: v for k, v in manifest.items() if k != "notes"}, indent=2),
        flush=True,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
