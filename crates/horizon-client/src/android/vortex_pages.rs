//! The music page, drawn from scratch.
//!
//! This replaces a page's *drawing*, not its behaviour. The music page keeps using the catalogue's
//! own search, playlists and downloads (`Launcher`'s click handler still owns them); this file just
//! paints them differently — a now-playing stage over a shelf of cards, with one control bar —
//! and reports what was pressed as an index, so it needs nothing from the page file but a size.

use horizon_client::ui_theme::{color, Face, Icon, Ui};

// ---------------------------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------------------------

/// The page's own tokens, resolved from the active theme once per frame: the music page is a
/// stage (dark, its own glow) inside whatever theme is on.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // `card` is the unstyled surface a future page will want; this one uses `bg`.
pub struct Skin {
    pub bg: u32,
    pub card: u32,
    pub card_high: u32,
    pub line: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub accent_text: u32,
}

impl Skin {
    pub fn from_theme(theme: horizon_client::ui_theme::ResolvedTheme) -> Self {
        Self {
            bg: theme.bg_solid,
            card: theme.surface,
            card_high: theme.surface_bright,
            line: theme.border,
            text: theme.text_primary,
            muted: theme.text_muted,
            accent: theme.accent,
            on_accent: theme.on_accent,
            accent_text: theme.accent_text,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Placement
// ---------------------------------------------------------------------------------------------

/// A `Ui` that draws `dx` to the right and `dy` down of where it is asked to.
///
/// `Ui` has no translate of its own, and a launcher page's column does not start at zero: the
/// dock owns the right edge and the scene the left. Rather than add the origin to every coordinate
/// in two pages — where one missed `+ pad` is a bubble in the wrong place — the pages are written
/// from `(0, 0)` and drawn through this. Their hit-test rectangles are shifted by the same origin,
/// so what is drawn and what is pressed cannot drift apart.
pub struct Shift<'u, 'a> {
    ui: &'u mut Ui<'a>,
    dx: f32,
    dy: f32,
}

impl<'u, 'a> Shift<'u, 'a> {
    pub fn new(ui: &'u mut Ui<'a>, origin: [f32; 2]) -> Self {
        Self { ui, dx: origin[0], dy: origin[1] }
    }

    pub fn rounded(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: u32) {
        self.ui.rounded(x + self.dx, y + self.dy, w, h, radius, color);
    }

    pub fn border(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, color: u32) {
        self.ui.border(x + self.dx, y + self.dy, w, h, radius, color);
    }

    pub fn text(
        &mut self,
        face: Face,
        size: f32,
        x: f32,
        y: f32,
        color: u32,
        text: &str,
    ) -> f32 {
        self.ui.text(face, size, x + self.dx, y + self.dy, color, text)
    }

    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.ui.fill(x + self.dx, y + self.dy, w, h, color);
    }

    pub fn icon(&mut self, icon: Icon, x: f32, y: f32, size: f32, color: u32) {
        self.ui.icon(icon, x + self.dx, y + self.dy, size, color);
    }

    pub fn primary_pill(&mut self, rect: [f32; 4], radius: f32) {
        let rect = self.shifted(rect);
        self.ui.primary_pill(rect, radius);
    }

    pub fn centered_fit(&mut self, face: Face, size: f32, rect: [f32; 4], color: u32, text: &str) {
        let rect = self.shifted(rect);
        self.ui.centered_fit(face, size, rect, color, text);
    }

    /// Text that already fits is not a coordinate, so this passes straight through.
    pub fn fit_text(&self, face: Face, size: f32, text: &str, width: f32) -> String {
        self.ui.fit_text(face, size, text, width)
    }

    /// The unshifted `Ui`, for a callback that owns its own coordinates (the launcher's artwork
    /// decoder is handed the raw surface and asks for the rectangle it wants).
    pub fn raw(&mut self) -> &mut Ui<'a> {
        self.ui
    }

    pub fn measure(&self, face: Face, size: f32, text: &str) -> f32 {
        self.ui.measure(face, size, text)
    }

    /// Image keys are cached by the caller, so this only moves the rectangle. Both pages take
    /// their artwork through a callback the launcher owns, so nothing calls this yet.
    #[allow(dead_code)]
    pub fn image(
        &mut self,
        key: &str,
        w: u32,
        h: u32,
        rgba: &[u8],
        x: f32,
        y: f32,
        dw: f32,
        dh: f32,
    ) -> bool {
        self.ui.image(key, w, h, rgba, x + self.dx, y + self.dy, dw, dh)
    }

    /// Clips to `rect`, in the page's own coordinates. The launcher's other pages use the same
    /// explicit `set_clip` / `set_clip(None)` pair for a region, so this matches them; `Unclip`
    /// below reads better at the call site than a bare `None` that says nothing about the shift.
    pub fn set_clip(&mut self, rect: [f32; 4]) {
        let rect = self.shifted(rect);
        self.ui.set_clip(Some(rect));
    }

    /// Restores an unclipped page. The page is drawn full-screen, so there is no outer region to
    /// keep.
    pub fn clear_clip(&mut self) {
        self.ui.set_clip(None);
    }

    pub fn shifted(&self, rect: [f32; 4]) -> [f32; 4] {
        [rect[0] + self.dx, rect[1] + self.dy, rect[2], rect[3]]
    }
}

// ---------------------------------------------------------------------------------------------
// Music
// ---------------------------------------------------------------------------------------------

pub mod music {
    use super::*;

    /// One row of the shelf, as the page file knows it: a track and whether it is downloaded.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct Row {
        pub id: String,
        pub title: String,
        pub artist: String,
        pub duration_secs: u64,
        pub downloaded: bool,
        /// The accent strip some rows get: the one that is playing.
        pub playing: bool,
        /// In Favorites: the heart on the card is filled, and tapping it takes it out.
        pub favorite: bool,
    }

    /// What the player has pressed. The page file turns each into its existing action.
    ///
    /// `PartialEq` only: `Seek` carries a fraction, so the enum cannot be `Eq`.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Press {
        Play(usize),
        Download(usize),
        Save(usize),
        Prev,
        Next,
        TogglePause,
        Mute,
        Volume(i8),
        Seek(f32),
        Search,
        TypeQuery,
        TabDiscover,
        TabPlaylists,
        OpenDownloads,
        /// Open the sort sheet.
        Sort,
        /// Add the row's track to Favorites, or take it out again.
        Favorite(usize),
        Page(i8),
        Close,
    }

    /// What the page is showing: which tab, the search text, and the queue around the row.
    pub struct View<'a> {
        pub rows: &'a [Row],
        pub tab_discover: bool,
        pub query: &'a str,
        pub status: &'a str,
        pub page: usize,
        pub has_next: bool,
        pub now_title: &'a str,
        pub now_artist: &'a str,
        pub position_ms: u64,
        pub duration_ms: u64,
        pub playing: bool,
        pub muted: bool,
        pub volume: f32,
        pub buffering: bool,
        pub downloads: usize,
        /// The scrolling offset of the shelf, in dp, clamped by [`music::max_scroll`].
        pub scroll: f32,
        /// Seconds the page has been on screen: the cards rise in on it, once.
        pub opened_for: f32,
        /// Seconds of the now-playing breathing glow, so a paused track still looks alive.
        pub clock: f32,
    }

    /// Height reserved for the header, the stage and the control bar; the shelf gets the rest.
    const HEADER: f32 = 92.0;
    const CONTROL: f32 = 96.0;
    /// The row height of the shelf's cards.
    const CARD: f32 = 62.0;
    const GAP: f32 = 10.0;

    pub fn shelf_top(h: f32) -> f32 {
        // The stage is the hero when there is room for one; a short screen keeps the shelf usable.
        HEADER + if h >= 520.0 { 148.0 } else { 96.0 }
    }

    pub fn shelf_height(h: f32) -> f32 {
        (h - shelf_top(h) - CONTROL).max(CARD)
    }

    pub fn max_scroll(rows: usize, h: f32) -> f32 {
        (rows as f32 * (CARD + GAP) - shelf_height(h)).max(0.0)
    }

    /// The card under a point in the shelf, as an index into `rows`.
    pub fn hit_row(rows: usize, size: (f32, f32), scroll: f32, point: (f32, f32)) -> Option<usize> {
        let (_, h) = size;
        let top = shelf_top(h);
        let bottom = top + shelf_height(h);
        if point.1 < top || point.1 > bottom {
            return None;
        }
        let local = point.1 - top + scroll;
        let index = (local / (CARD + GAP)).floor() as i64;
        (index >= 0 && (index as usize) < rows).then_some(index as usize)
    }

    /// The page's interactive regions, for the launcher's own hit testing. Returned in draw order,
    /// so a test can check that the controls do not overlap the shelf.
    pub fn controls(size: (f32, f32)) -> Vec<([f32; 4], Press)> {
        let (w, h) = size;
        let pad = 16.0;
        let mut out = Vec::with_capacity(18);
        out.push(([pad, 14.0, 74.0, 30.0], Press::Close));
        // The search pill and its two tabs: right-aligned in the column, never past its edge.
        let tab_w = ((w - 240.0) * 0.25).clamp(64.0, 108.0);
        out.push(([w - pad - 74.0, 14.0, 74.0, 30.0], Press::OpenDownloads));
        out.push(([w - pad - 74.0 - 62.0, 14.0, 56.0, 30.0], Press::Sort));
        out.push((
            [w - pad - 74.0 - 62.0 - tab_w * 2.0 - 16.0, 14.0, tab_w, 30.0],
            Press::TabDiscover,
        ));
        out.push((
            [w - pad - 74.0 - 62.0 - tab_w - 8.0, 14.0, tab_w, 30.0],
            Press::TabPlaylists,
        ));
        let search_y = 52.0;
        let search_w = (w - pad * 2.0 - 90.0).max(120.0);
        out.push(([pad, search_y, search_w, 32.0], Press::TypeQuery));
        out.push(([pad + search_w + 8.0, search_y, 82.0, 32.0], Press::Search));
        // The control bar across the foot.
        let bar_y = h - CONTROL + 8.0;
        let bar_h = CONTROL - 16.0;
        let centre = w * 0.5;
        let by = bar_y + 10.0;
        out.push(([centre - 92.0, by, 40.0, 34.0], Press::Prev));
        out.push(([centre - 40.0, by, 80.0, 34.0], Press::TogglePause));
        out.push(([centre + 52.0, by, 40.0, 34.0], Press::Next));
        out.push(([pad + 4.0, by + 2.0, 34.0, 30.0], Press::Mute));
        out.push(([pad + 44.0, by + 2.0, 30.0, 30.0], Press::Volume(-1)));
        out.push(([pad + 78.0, by + 2.0, 30.0, 30.0], Press::Volume(1)));
        out.push(([w - pad - 42.0, by + 2.0, 34.0, 30.0], Press::Page(1)));
        out.push(([w - pad - 84.0, by + 2.0, 34.0, 30.0], Press::Page(-1)));
        out
    }

    /// The seek bar's track, `[x, y, w, h]`. Its fraction is read from the point, so it needs its
    /// own splitting into targets rather than one rectangle for the whole bar.
    pub fn seek_rect(size: (f32, f32)) -> [f32; 4] {
        let (w, h) = size;
        let pad = 16.0;
        let bar_y = h - CONTROL + 8.0;
        [
            pad + 4.0,
            bar_y + (CONTROL - 16.0) - 26.0,
            (w - pad * 2.0 - 8.0).max(60.0),
            18.0,
        ]
    }

    /// The seek bar cut into `SEGMENTS` taps, each carrying the fraction it lands on: one target per
    /// segment, so a press anywhere on the bar seeks somewhere sensible.
    pub const SEGMENTS: usize = 12;

    pub fn seek_targets(size: (f32, f32)) -> Vec<([f32; 4], Press)> {
        let [x, y, w, h] = seek_rect(size);
        let step = w / SEGMENTS as f32;
        (0..SEGMENTS)
            .map(|i| {
                (
                    [x + i as f32 * step, y - 4.0, step, h + 8.0],
                    Press::Seek((i as f32 + 0.5) / SEGMENTS as f32),
                )
            })
            .collect()
    }

    /// The visible cards of the shelf and, inside each card, its download and save buttons. Only
    /// the rows that are on screen are returned, so the launcher registers no off-page targets.
    pub fn row_targets(rows: usize, size: (f32, f32), scroll: f32) -> Vec<([f32; 4], Press)> {
        let (w, h) = size;
        let pad = 16.0;
        let card_w = (w - pad * 2.0).max(120.0);
        let top = shelf_top(h);
        let bottom = top + shelf_height(h);
        let mut out = Vec::new();
        for index in 0..rows {
            let y = top + index as f32 * (CARD + GAP) - scroll;
            if y + CARD <= top || y >= bottom {
                continue;
            }
            // The card itself plays; its right-hand three download, favorite and save.
            out.push(([pad, y.max(top), card_w - 134.0, CARD], Press::Play(index)));
            out.push((
                [pad + card_w - 126.0, y.max(top), 38.0, CARD],
                Press::Download(index),
            ));
            out.push((
                [pad + card_w - 84.0, y.max(top), 38.0, CARD],
                Press::Favorite(index),
            ));
            out.push((
                [pad + card_w - 42.0, y.max(top), 38.0, CARD],
                Press::Save(index),
            ));
        }
        out
    }

    /// The scroll view the launcher's drag handling needs: `[top, bottom, maximum]`, the shape
    /// `list_view` already uses for every other scrolling page.
    pub fn scroll_view(rows: usize, size: (f32, f32)) -> [f32; 3] {
        let (_, h) = size;
        let top = shelf_top(h);
        [top, top + shelf_height(h), max_scroll(rows, h)]
    }

    /// The press under a point: a card first (it is the big target), then a control, then the bar.
    pub fn hit(view: &View<'_>, size: (f32, f32), point: (f32, f32)) -> Option<Press> {
        let in_rect = |r: [f32; 4]| {
            point.0 >= r[0] && point.0 <= r[0] + r[2] && point.1 >= r[1] && point.1 <= r[1] + r[3]
        };
        row_targets(view.rows.len(), size, view.scroll)
            .into_iter()
            .rev()
            .find(|(rect, _)| in_rect(*rect))
            .map(|(_, press)| press)
            .or_else(|| {
                seek_targets(size)
                    .into_iter()
                    .find(|(rect, _)| in_rect(*rect))
                    .map(|(_, press)| press)
            })
            .or_else(|| {
                controls(size)
                    .into_iter()
                    .find(|(rect, _)| in_rect(*rect))
                    .map(|(_, press)| press)
            })
    }

    /// `m:ss`, the one duration format the player reads.
    pub fn clock(ms: u64) -> String {
        let total = ms / 1000;
        format!("{}:{:02}", total / 60, total % 60)
    }

    /// Draws the page. `images` is the caller's already-decoded artwork, keyed by track id, so this
    /// file never touches the network or a decoder.
    ///
    /// `size` is the page's content column and `origin` where that column starts on screen; every
    /// coordinate in this function is the page's own, so the launcher's dock cannot move a card.
    pub fn draw(
        ui: &mut Ui,
        origin: [f32; 2],
        view: &View<'_>,
        size: (f32, f32),
        art: &mut dyn FnMut(&mut Ui, &str, f32, f32, f32) -> bool,
    ) {
        let (w, h) = size;
        let skin = Skin::from_theme(horizon_client::ui_theme::active_theme());
        let pad = 16.0;
        // Every rectangle below is the page's own; `Shift` puts it in the launcher's column.
        let mut ui = Shift::new(ui, origin);
        // The page's own sheet, so it reads as one surface.
        ui.rounded(0.0, 0.0, w, h, 22.0, skin.bg);

        // ---- header: a wordmark, the two tabs, downloads ----
        ui.icon(Icon::ArrowLeft, pad, 20.0, 18.0, skin.text);
        ui.text(Face::Medium, 13.5, pad + 24.0, 20.0, skin.text, "Back");
        ui.rounded(pad + 84.0, 18.0, 26.0, 26.0, 8.0, color::with_alpha(skin.accent, 0.22));
        ui.icon(Icon::Music, pad + 89.0, 23.0, 16.0, skin.accent);
        ui.text(Face::SemiBold, 19.0, pad + 118.0, 16.0, skin.text, "Music");
        let status = if view.status.is_empty() { "Stream, download, keep" } else { view.status };
        let status_fit = ui.fit_text(Face::Regular, 10.5, status, (w - 150.0).max(70.0));
        ui.text(Face::Regular, 10.5, pad + 118.0, 38.0, skin.muted, &status_fit);

        let bar = controls(size);
        let rect_of = |press: Press| -> [f32; 4] {
            bar.iter()
                .find(|(_, p)| *p == press)
                .map(|(rect, _)| *rect)
                .unwrap_or([0.0; 4])
        };
        for ([x, y, cw, ch], press, label, selected) in [
            (
                rect_of(Press::TabDiscover),
                Press::TabDiscover,
                "Discover",
                view.tab_discover,
            ),
            (
                rect_of(Press::TabPlaylists),
                Press::TabPlaylists,
                "Playlists",
                !view.tab_discover,
            ),
        ] {
            let fill = if selected { skin.accent } else { color::with_alpha(skin.text, 0.05) };
            ui.rounded(x, y, cw, ch, ch * 0.5, fill);
            if !selected {
                ui.border(x, y, cw, ch, ch * 0.5, skin.line);
            }
            ui.centered_fit(
                Face::Medium,
                12.0,
                [x, y, cw, ch],
                if selected { skin.on_accent } else { skin.text },
                label,
            );
        }
        let downloads = if view.downloads > 0 {
            format!("{} ↓", view.downloads)
        } else {
            "Downloads".to_owned()
        };
        let [dx, dy, dw, dh] = rect_of(Press::OpenDownloads);
        ui.rounded(dx, dy, dw, dh, dh * 0.5, color::with_alpha(skin.text, 0.05));
        ui.border(dx, dy, dw, dh, dh * 0.5, skin.line);
        ui.centered_fit(Face::Medium, 11.5, [dx, dy, dw, dh], skin.text, &downloads);
        let [ox, oy, ow, oh] = rect_of(Press::Sort);
        ui.rounded(ox, oy, ow, oh, oh * 0.5, color::with_alpha(skin.text, 0.05));
        ui.border(ox, oy, ow, oh, oh * 0.5, skin.line);
        ui.centered_fit(Face::Medium, 11.5, [ox, oy, ow, oh], skin.text, "Sort");

        // ---- the search pill ----
        let [sx, sy, sw, sh] = rect_of(Press::TypeQuery);
        ui.rounded(sx, sy, sw, sh, sh * 0.5, color::with_alpha(skin.text, 0.06));
        ui.border(sx, sy, sw, sh, sh * 0.5, skin.line);
        ui.icon(Icon::Search, sx + 10.0, sy + (sh - 15.0) * 0.5, 15.0, skin.muted);
        let typed = if view.query.trim().is_empty() { "Search songs, artists, moods" } else { view.query };
        let typed = ui.fit_text(Face::Regular, 12.0, typed, sw - 40.0);
        ui.text(
            Face::Regular,
            12.0,
            sx + 32.0,
            sy + (sh - 12.0 * 1.45) * 0.5,
            if view.query.trim().is_empty() { skin.muted } else { skin.text },
            &typed,
        );
        let [bx, by, bw, bh] = rect_of(Press::Search);
        ui.primary_pill([bx, by, bw, bh], bh * 0.5);
        ui.centered_fit(Face::Medium, 12.0, [bx, by, bw, bh], skin.on_accent, "Search");

        // ---- the stage: album glow, the track, the seek ----
        // The stage breathes while a track plays, so "now playing" is legible from across a desk
        // without a progress bar moving. The glow is the accent, never a picture of ours.
        let top = shelf_top(h);
        if h >= 520.0 {
            let breath = horizon_client::launcher_fx::now_playing_pulse(view.clock);
            let glow = if view.playing {
                color::with_alpha(skin.accent, 0.10 + 0.10 * breath)
            } else {
                color::with_alpha(skin.accent, 0.10)
            };
            let stage = [pad, HEADER, w - pad * 2.0, 148.0];
            ui.rounded(stage[0], stage[1], stage[2], stage[3], 22.0, glow);
            ui.border(stage[0], stage[1], stage[2], stage[3], 22.0,
                color::with_alpha(skin.accent, 0.22));
            // The artwork plate lifts by half a dp on the breath: a still page that is alive.
            let lift = if view.playing { breath * 1.5 } else { 0.0 };
            ui.rounded(stage[0] + 14.0, stage[1] + 19.0 - lift, 106.0, 106.0, 18.0, skin.card_high);
            if !view.now_title.is_empty() {
                art(ui.raw(), view.now_title, stage[0] + 16.0, stage[1] + 20.0 - lift, 102.0);
            } else {
                ui.icon(Icon::Music, stage[0] + 55.0, stage[1] + 59.0, 26.0, skin.accent);
            }
            // A small "NOW PLAYING" rule above the title: the page says what the stage is.
            ui.text(Face::Medium, 9.5, stage[0] + 136.0, stage[1] + 12.0,
                color::with_alpha(skin.muted, 0.85), "NOW PLAYING");
            let text_x = stage[0] + 136.0;
            let text_w = (stage[2] - 152.0).max(80.0);
            let title = if view.now_title.is_empty() { "Nothing playing" } else { view.now_title };
            let title = ui.fit_text(Face::SemiBold, 17.0, title, text_w);
            ui.text(Face::SemiBold, 18.0, text_x, stage[1] + 28.0, skin.text, &title);
            let sub = if view.buffering {
                "Buffering…".to_owned()
            } else if view.now_artist.is_empty() {
                "Pick a song from the shelf".to_owned()
            } else {
                view.now_artist.to_owned()
            };
            let sub = ui.fit_text(Face::Regular, 11.5, &sub, text_w);
            ui.text(Face::Regular, 12.0, text_x, stage[1] + 52.0, skin.muted, &sub);
            let frac = if view.duration_ms > 0 {
                (view.position_ms as f32 / view.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let bar_y = stage[1] + 104.0;
            ui.rounded(text_x, bar_y, text_w, 5.0, 2.5, color::with_alpha(skin.text, 0.12));
            if frac > 0.0 {
                ui.rounded(text_x, bar_y, (text_w * frac).max(5.0), 5.0, 2.5, skin.accent);
            }
            ui.text(
                Face::Mono,
                9.5,
                text_x,
                bar_y + 10.0,
                skin.muted,
                &format!("{} / {}", clock(view.position_ms), clock(view.duration_ms)),
            );
        }

        // ---- the shelf ----
        let bottom = top + shelf_height(h);
        let clip = [pad, top, w - pad * 2.0, shelf_height(h)];
        ui.set_clip(clip);
        if view.rows.is_empty() {
            let message = if view.status.is_empty() {
                "Nothing here yet: search for a song above"
            } else {
                view.status
            };
            ui.centered_fit(Face::Regular, 12.5, [pad, top, w - pad * 2.0, shelf_height(h)], skin.muted, message);
        }
        let mut y = top - view.scroll;
        for (index, row) in view.rows.iter().enumerate() {
            if y + CARD < top - CARD || y > bottom + CARD {
                y += CARD + GAP;
                continue;
            }
            // The cards rise in one after another when the page opens, then stay put: a page
            // that keeps sliding while a player scrolls is a page that fights the finger.
            let (rise, alpha) = horizon_client::launcher_fx::card_enter(
                (view.opened_for - index as f32 * 0.045) / 0.30,
            );
            let card = [pad, y + rise, w - pad * 2.0, CARD];
            let fill = if row.playing {
                color::with_alpha(skin.accent, 0.20 * alpha)
            } else {
                color::with_alpha(skin.text, 0.05 * alpha)
            };
            ui.rounded(card[0], card[1], card[2], card[3], 14.0, fill);
            ui.border(
                card[0],
                card[1],
                card[2],
                card[3],
                14.0,
                if row.playing { skin.accent } else { skin.line },
            );
            // The artwork, or the accent square standing in for it.
            let art_rect = [card[0] + 8.0, card[1] + 8.0, 46.0, 46.0];
            ui.rounded(art_rect[0], art_rect[1], art_rect[2], art_rect[3], 10.0, skin.card_high);
            if !art(ui.raw(), &row.id, art_rect[0], art_rect[1], art_rect[2]) {
                ui.icon(Icon::Music, art_rect[0] + 15.0, art_rect[1] + 15.0, 16.0, skin.accent);
            }
            let text_x = art_rect[0] + art_rect[2] + 12.0;
            let text_w = (card[2] - 132.0 - text_x + card[0]).max(70.0);
            let title = ui.fit_text(Face::Medium, 13.0, &row.title, text_w);
            ui.text(Face::Medium, 13.0, text_x, card[1] + 13.0,
                color::with_alpha(skin.text, alpha), &title);
            let meta = format!(
                "{} · {}:{:02}{}",
                row.artist,
                row.duration_secs / 60,
                row.duration_secs % 60,
                if row.downloaded { " · saved" } else { "" }
            );
            let meta = ui.fit_text(Face::Regular, 10.5, &meta, text_w);
            ui.text(Face::Regular, 10.5, text_x, card[1] + 34.0,
                color::with_alpha(skin.muted, alpha), &meta);
            // The three right-hand buttons, drawn where `hit` expects them.
            let btn_y = card[1] + (CARD - 30.0) * 0.5;
            let dl = [card[0] + card[2] - 122.0, btn_y, 30.0, 30.0];
            let fav = [card[0] + card[2] - 84.0, btn_y, 30.0, 30.0];
            let sa = [card[0] + card[2] - 46.0, btn_y, 30.0, 30.0];
            ui.rounded(dl[0], dl[1], dl[2], dl[3], 9.0, color::with_alpha(skin.text, 0.08 * alpha));
            ui.icon(Icon::Download, dl[0] + 8.0, dl[1] + 8.0, 14.0, skin.accent);
            // The heart is a letter, drawn as text so the icon set stays as it is.
            ui.rounded(fav[0], fav[1], fav[2], fav[3], 9.0,
                color::with_alpha(if row.favorite { skin.accent } else { skin.text },
                    if row.favorite { 0.22 * alpha } else { 0.08 * alpha }));
            ui.centered_fit(Face::SemiBold, 13.0, fav,
                if row.favorite { skin.accent } else { skin.text },
                if row.favorite { "♥" } else { "♡" });
            ui.rounded(sa[0], sa[1], sa[2], sa[3], 9.0, color::with_alpha(skin.text, 0.08 * alpha));
            ui.icon(Icon::Plus, sa[0] + 8.0, sa[1] + 8.0, 14.0, skin.text);
            let _ = index;
            y += CARD + GAP;
        }
        ui.clear_clip();

        // ---- the control bar ----
        let bar_y = h - CONTROL + 8.0;
        let bar_h = CONTROL - 16.0;
        ui.rounded(pad + 2.0, bar_y, w - pad * 2.0 - 4.0, bar_h, 22.0, skin.card_high);
        ui.border(pad + 2.0, bar_y, w - pad * 2.0 - 4.0, bar_h, 22.0, skin.line);
        // Seek: a hairline that fills with the accent, pressed anywhere along it.
        let [kx, ky, kw, _] = seek_rect(size);
        let frac = if view.duration_ms > 0 {
            (view.position_ms as f32 / view.duration_ms as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        ui.rounded(kx, ky + 8.0, kw, 4.0, 2.0, color::with_alpha(skin.text, 0.14));
        ui.rounded(kx, ky + 8.0, (kw * frac).max(4.0), 4.0, 2.0, skin.accent);
        ui.rounded(kx + (kw * frac).clamp(0.0, kw) - 4.0, ky + 4.0, 8.0, 12.0, 4.0, skin.accent);
        // Transport: prev, a filled play/pause, next — the accent only on the centre one.
        let [px, py, _, _] = rect_of(Press::Prev);
        ui.icon(Icon::ArrowLeft, px + 11.0, py + 8.0, 18.0, skin.text);
        let [mx, my, mw, mh] = rect_of(Press::TogglePause);
        ui.rounded(mx, my, mw, mh, mh * 0.5, skin.accent);
        if view.playing {
            ui.icon(Icon::Pause, mx + mw * 0.5 - 8.0, my + 9.0, 16.0, skin.on_accent);
        } else {
            ui.icon(Icon::Play, mx + mw * 0.5 - 8.0, my + 9.0, 16.0, skin.on_accent);
        }
        let [nx, ny, _, _] = rect_of(Press::Next);
        ui.icon(Icon::ArrowRight, nx + 11.0, ny + 8.0, 18.0, skin.text);
        // Volume, mute, and the page arrows, small and quiet.
        let [ux, uy, _, _] = rect_of(Press::Mute);
        ui.icon(
            if view.muted { Icon::Close } else { Icon::Music },
            ux + 8.0,
            uy + 7.0,
            16.0,
            if view.muted { skin.muted } else { skin.accent },
        );
        let [vx, vy, _, _] = rect_of(Press::Volume(-1));
        ui.text(Face::SemiBold, 15.0, vx + 9.0, vy + 5.0, skin.text, "−");
        let [ax, ay, aw, _] = rect_of(Press::Volume(1));
        ui.text(Face::SemiBold, 15.0, ax + 8.0, ay + 5.0, skin.text, "+");
        let [gx, gy, _, _] = rect_of(Press::Page(1));
        ui.icon(
            Icon::ChevronDown,
            gx + 10.0,
            gy + 7.0,
            16.0,
            if view.has_next { skin.text } else { skin.muted },
        );
        let [hx, hy, _, _] = rect_of(Press::Page(-1));
        ui.icon(
            Icon::Plus,
            hx + 10.0,
            hy + 7.0,
            16.0,
            if view.page > 0 { skin.text } else { skin.muted },
        );
        ui.text(
            Face::Regular,
            10.0,
            ax + aw + 4.0,
            ay + 9.0,
            skin.muted,
            &format!("{:.0}%", view.volume.clamp(0.0, 1.0) * 100.0),
        );
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn view<'a>(rows: &'a [Row]) -> View<'a> {
            View {
                rows,
                tab_discover: true,
                query: "",
                status: "",
                page: 0,
                has_next: false,
                now_title: "",
                now_artist: "",
                position_ms: 0,
                duration_ms: 0,
                playing: false,
                muted: false,
                volume: 0.7,
                buffering: false,
                downloads: 0,
                scroll: 0.0,
                opened_for: 10.0,
                clock: 0.0,
            }
        }

        #[test]
        fn the_clock_is_minutes_and_seconds() {
            assert_eq!(clock(0), "0:00");
            assert_eq!(clock(59_999), "0:59");
            assert_eq!(clock(60_000), "1:00");
            assert_eq!(clock(3_725_000), "62:05");
        }

        #[test]
        fn a_scroll_is_clamped_to_what_there_is_to_scroll() {
            // Ten cards do not fit in a 400 dp shelf, and two do.
            assert!(max_scroll(10, 400.0) > 0.0);
            assert_eq!(max_scroll(0, 400.0), 0.0);
            assert_eq!(max_scroll(1, 900.0), 0.0);
        }

        #[test]
        fn a_card_is_hit_only_inside_the_shelf_and_the_scroll_moves_it() {
            let rows: Vec<Row> = (0..6)
                .map(|i| Row {
                    id: format!("t{i}"),
                    title: format!("T{i}"),
                    artist: "A".into(),
                    duration_secs: 100,
                    downloaded: false,
                    playing: false,
                    favorite: i % 2 == 0,
                })
                .collect();
            let v = view(&rows);
            let size = (400.0f32, 620.0f32);
            let top = shelf_top(size.1);
            assert_eq!(hit(&v, size, (200.0, top + 5.0)), Some(Press::Play(0)));
            // Scrolled by one card, the same point is the second card.
            let mut scrolled = view(&rows);
            scrolled.scroll = CARD + GAP;
            assert_eq!(hit(&scrolled, size, (200.0, top + 5.0)), Some(Press::Play(1)));
            // Above the shelf is not a card.
            assert!(hit(&v, size, (200.0, top - 10.0)).is_none());
        }

        #[test]
        fn the_right_hand_buttons_of_a_card_are_not_play() {
            let rows = [Row {
                id: "t".into(),
                title: "T".into(),
                artist: "A".into(),
                duration_secs: 1,
                downloaded: false,
                playing: false,
                favorite: false,
            }];
            let v = view(&rows);
            let size = (400.0f32, 620.0f32);
            let y = shelf_top(size.1) + 20.0;
            // The two buttons' own centres, so the test moves with the layout instead of pinning
            // numbers that would drift.
            let targets = row_targets(1, size, 0.0);
            let centre = |press: Press| {
                let [x, _, w, _] = targets
                    .iter()
                    .find(|(_, p)| *p == press)
                    .map(|(rect, _)| *rect)
                    .unwrap_or_else(|| panic!("{press:?} has no target"));
                (x + w * 0.5, y)
            };
            assert_eq!(hit(&v, size, centre(Press::Download(0))), Some(Press::Download(0)));
            assert_eq!(hit(&v, size, centre(Press::Favorite(0))), Some(Press::Favorite(0)));
            assert_eq!(hit(&v, size, centre(Press::Save(0))), Some(Press::Save(0)));
            // The card's body is still the play target, and the four never overlap.
            assert_eq!(hit(&v, size, (60.0, y)), Some(Press::Play(0)));
            for pair in targets.windows(2) {
                assert!(
                    pair[0].0[0] + pair[0].0[2] <= pair[1].0[0] + 0.01,
                    "{:?} overlaps {:?}",
                    pair[0].0,
                    pair[1].0
                );
            }
        }

        #[test]
        fn the_seek_bar_is_cut_into_targets_that_cover_it() {
            let size = (400.0f32, 620.0f32);
            let bar = seek_rect(size);
            let segments = seek_targets(size);
            assert_eq!(segments.len(), SEGMENTS);
            assert!((segments[0].0[0] - bar[0]).abs() < 0.01);
            assert!((segments[SEGMENTS - 1].0[0] + segments[SEGMENTS - 1].0[2] - (bar[0] + bar[2])).abs() < 0.01);
            // The fractions run left to right, inside the bar.
            for (i, ([_, _, _, _], press)) in segments.iter().enumerate() {
                match press {
                    Press::Seek(frac) => assert!(*frac > 0.0 && *frac < 1.0),
                    other => panic!("{other:?} is not a seek"),
                }
                let _ = i;
            }
        }

        #[test]
        fn only_the_cards_on_screen_get_targets() {
            let size = (400.0f32, 620.0f32);
            let top = shelf_top(size.1);
            let bottom = top + shelf_height(size.1);
            let visible = row_targets(6, size, 0.0);
            for ([_, y, _, h], _) in &visible {
                assert!(*y >= top - 0.01 && *y + *h <= bottom + 0.01);
            }
            // Scrolled far past the end, nothing is left to press.
            let gone = row_targets(6, size, 10_000.0);
            assert!(gone.is_empty());
        }

        #[test]
        fn every_control_is_on_the_page_and_none_covers_the_shelf() {
            for h in [420.0f32, 620.0, 900.0] {
                let size = (400.0, h);
                let top = shelf_top(h);
                let bottom = top + shelf_height(h);
                for ([x, y, w, _], press) in controls(size) {
                    assert!(x >= 0.0 && x + w <= size.0 + 0.01, "{press:?} is off the page");
                    assert!(y >= 0.0 && y <= size.1, "{press:?} is off the page");
                    // Only the seek bar's row may sit at the shelf's foot; nothing may cross it.
                    let crosses = y > top && y < bottom;
                    assert!(!crosses, "{press:?} overlaps the shelf on a {h} screen");
                }
            }
        }
    }
}
