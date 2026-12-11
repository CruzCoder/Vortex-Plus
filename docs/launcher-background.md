# The launcher's background

The Android launcher's home is a live, parallaxed scene, not a static picture: a 720p H.264 loop
that the native decoder feeds to the renderer, cover-fitted with a 1.3× overscan so the gyro has
room to drift. **Vortex Valley** is the scene this build ships with — the view from under a tree
over a quiet lake, graded toward dusk so the launcher's white glass controls stay readable.

![Vortex Valley, the scene the launcher opens on](images/launcher-background.png)

## What ships, and what it replaced

`wallpapers/vortex-valley.mp4` (9 s, 1280×720, seamless at the join, 2.5 MB) is compiled into the
app with `include_bytes!`, so the first frame needs no network and no download. Its SHA-256 is
pinned twice: in the catalog entry and in `ensure_bundled_default`, which re-installs the bundled
copy if the file on disk is missing or truncated.

It replaced `greenhouse.mp4` as `DEFAULT_INDEX`. The index itself (the catalog's last entry) did
not change, so nothing else that reads a "default background" had to learn a new position.

## An install that already has a background

- **Never chose one.** An install with no `wallpaper_index`, or one pointing at the old default,
  moves onto Vortex Valley once: `Config::load` writes `wallpaper_default_v2: true` and the
  shipped index, so the player sees the new scene on the next launch.
- **Chose one.** A player on any other wallpaper, a custom photo, a custom video or a theme
  background keeps exactly what they picked. The migration only ever runs once, so picking the
  greenhouse back in the gallery sticks too.

The scene is in the wallpaper gallery like every other one, last in the grid, labelled
`Vortex Valley · Default`; **Default** in that panel (and `Action::ClearWallpaper`) returns to it.
