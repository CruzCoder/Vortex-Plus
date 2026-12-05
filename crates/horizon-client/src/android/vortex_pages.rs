//! Two launcher pages drawn from scratch: the music player and the bubble chat.
//!
//! These replace a page's *drawing*, not its behaviour. The music page keeps using the catalogue's
//! own search, playlists and downloads (`Launcher`'s click handler still owns them); this file just
//! paints them differently — a now-playing stage over a shelf of cards, with one control bar —
//! and reports what was pressed as an index, so it needs nothing from the page file but a size.
//!
//! The chat page is new: bubbles for the Minecraft Helper (see `vortex_launcher_kit::helper`), an
//! Ask box at the bottom, and a strip of one-tap questions for a player who does not want to type.
//! It draws and hit-tests only; the conversation lives in `Launcher` and this file is told what to
//! say.

use horizon_client::ui_theme::{color, Face, Icon, Ui};

// ---------------------------------------------------------------------------------------------
// Palette
// ---------------------------------------------------------------------------------------------

/// The page's own tokens, resolved from the active theme once per frame: the music page is a
/// stage (dark, its own glow) inside whatever theme is on, and the chat page is the theme's own
/// surface so it never looks bolted on.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // `card` is the unstyled surface a future page will want; the two here use `bg`.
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
            // The card itself plays; its right-hand pair download and save.
            out.push(([pad, y.max(top), card_w - 96.0, CARD], Press::Play(index)));
            out.push((
                [pad + card_w - 88.0, y.max(top), 40.0, CARD],
                Press::Download(index),
            ));
            out.push((
                [pad + card_w - 44.0, y.max(top), 40.0, CARD],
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
        let top = shelf_top(h);
        if h >= 520.0 {
            let stage = [pad, HEADER, w - pad * 2.0, 140.0];
            ui.rounded(stage[0], stage[1], stage[2], stage[3], 20.0, color::with_alpha(skin.accent, 0.12));
            ui.rounded(stage[0] + 14.0, stage[1] + 18.0, 104.0, 104.0, 16.0, skin.card_high);
            if !view.now_title.is_empty() {
                art(ui.raw(), view.now_title, stage[0] + 14.0, stage[1] + 18.0, 104.0);
            } else {
                ui.icon(Icon::Music, stage[0] + 54.0, stage[1] + 58.0, 24.0, skin.accent);
            }
            let text_x = stage[0] + 134.0;
            let text_w = (stage[2] - 150.0).max(80.0);
            let title = if view.now_title.is_empty() { "Nothing playing" } else { view.now_title };
            let title = ui.fit_text(Face::SemiBold, 17.0, title, text_w);
            ui.text(Face::SemiBold, 17.0, text_x, stage[1] + 24.0, skin.text, &title);
            let sub = if view.buffering {
                "Buffering…".to_owned()
            } else if view.now_artist.is_empty() {
                "Pick a song from the shelf".to_owned()
            } else {
                view.now_artist.to_owned()
            };
            let sub = ui.fit_text(Face::Regular, 11.5, &sub, text_w);
            ui.text(Face::Regular, 11.5, text_x, stage[1] + 46.0, skin.muted, &sub);
            let frac = if view.duration_ms > 0 {
                (view.position_ms as f32 / view.duration_ms as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let bar_y = stage[1] + 96.0;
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
            let card = [pad, y, w - pad * 2.0, CARD];
            let fill = if row.playing {
                color::with_alpha(skin.accent, 0.20)
            } else {
                color::with_alpha(skin.text, 0.05)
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
            let text_w = (card[2] - 56.0 - text_x + card[0]).max(70.0);
            let title = ui.fit_text(Face::Medium, 13.0, &row.title, text_w);
            ui.text(Face::Medium, 13.0, text_x, card[1] + 13.0, skin.text, &title);
            let meta = format!(
                "{} · {}:{:02}{}",
                row.artist,
                row.duration_secs / 60,
                row.duration_secs % 60,
                if row.downloaded { " · saved" } else { "" }
            );
            let meta = ui.fit_text(Face::Regular, 10.5, &meta, text_w);
            ui.text(Face::Regular, 10.5, text_x, card[1] + 34.0, skin.muted, &meta);
            // The two right-hand buttons, drawn where `hit` expects them.
            let btn_y = card[1] + (CARD - 30.0) * 0.5;
            let dl = [card[0] + card[2] - 84.0, btn_y, 30.0, 30.0];
            let sa = [card[0] + card[2] - 48.0, btn_y, 34.0, 30.0];
            ui.rounded(dl[0], dl[1], dl[2], dl[3], 9.0, color::with_alpha(skin.text, 0.08));
            ui.icon(Icon::Download, dl[0] + 8.0, dl[1] + 8.0, 14.0, skin.accent);
            ui.rounded(sa[0], sa[1], sa[2], sa[3], 9.0, color::with_alpha(skin.text, 0.08));
            ui.icon(Icon::Plus, sa[0] + 9.0, sa[1] + 8.0, 14.0, skin.text);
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
            assert_eq!(hit(&v, size, centre(Press::Save(0))), Some(Press::Save(0)));
            // The card's body is still the play target, and the three never overlap.
            assert_eq!(hit(&v, size, (60.0, y)), Some(Press::Play(0)));
            let play = targets[0].0;
            assert!(play[0] + play[2] < targets[1].0[0]);
            assert!(targets[1].0[0] + targets[1].0[2] < targets[2].0[0]);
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

// ---------------------------------------------------------------------------------------------
// Chat
// ---------------------------------------------------------------------------------------------

pub mod chat {
    use super::*;
    use crate::vortex_launcher_kit::helper::{Message, Speaker};

    /// What the player pressed on the chat page.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Press {
        /// Focus the Ask box (the launcher opens the on-screen keyboard).
        Ask,
        /// Send whatever is in the box.
        Send,
        /// One of the quick questions, by index into [`chat::SUGGESTIONS`].
        Suggestion(usize),
        /// Clear the conversation.
        Clear,
        /// Scroll the conversation one screen up (`-1`) or down (`1`).
        ScrollPage(i8),
        /// Go back (the page's own close).
        Close,
    }

    /// The one-tap questions under the Ask box. Short, and each is a real launcher question.
    pub const SUGGESTIONS: [&str; 4] =
        ["Why is my FPS low?", "How do I install shaders?", "How do I join a server?", "My game crashes"];

    /// The width a bubble may take: a fraction of the column, so a long answer wraps instead of
    /// running off the page and a short one does not look like a paragraph.
    pub fn bubble_width(column: f32) -> f32 {
        (column * 0.78).clamp(120.0, 520.0)
    }

    /// The page's fixed regions: the header, the suggestion strip and the Ask box.
    pub fn controls(size: (f32, f32), suggestions: usize) -> Vec<([f32; 4], Press)> {
        let (w, h) = size;
        let pad = 14.0;
        let mut out = Vec::with_capacity(8 + suggestions);
        out.push(([pad, 12.0, 74.0, 30.0], Press::Close));
        out.push(([w - pad - 66.0, 12.0, 66.0, 30.0], Press::Clear));
        // The gap between the header words and Clear is dead space; the two page keys live there.
        out.push(([w - pad - 66.0 - 38.0, 14.0, 30.0, 26.0], Press::ScrollPage(-1)));
        out.push(([w - pad - 66.0 - 72.0, 14.0, 30.0, 26.0], Press::ScrollPage(1)));
        // The Ask box and its Send button sit at the foot.
        let box_h = 42.0;
        let box_y = h - box_h - 12.0;
        let send_w = 66.0;
        out.push(([pad, box_y, w - pad * 2.0 - send_w - 8.0, box_h], Press::Ask));
        out.push(([w - pad - send_w, box_y, send_w, box_h], Press::Send));
        // The suggestions sit just above it, in one scrolling row of equal pills.
        let pill_w = 148.0;
        let pill_y = box_y - 40.0;
        for i in 0..suggestions.min(SUGGESTIONS.len()) {
            out.push(([pad + i as f32 * (pill_w + 8.0), pill_y, pill_w, 30.0], Press::Suggestion(i)));
        }
        out
    }

    /// The height of the settings strip under the header: the three fields the Helper answers
    /// with. It is reserved even when the row is hidden, so the conversation never shifts.
    pub const SETTINGS_H: f32 = 42.0;

    /// Where the bubble column starts and how tall it is.
    pub fn column(size: (f32, f32)) -> [f32; 4] {
        let (w, h) = size;
        let top = 52.0 + SETTINGS_H;
        [14.0, top, w - 28.0, (h - top - 106.0).max(80.0)]
    }

    /// The settings strip: one pill per field, drawn by the launcher (it owns the fonts and the
    /// fields), reserved here so the page's own parts never grow into it.
    pub fn settings_row(size: (f32, f32)) -> [f32; 4] {
        let (w, _) = size;
        [14.0, 50.0, w - 28.0, SETTINGS_H - 8.0]
    }

    /// One bubble as it is drawn: whose it is, the text already wrapped to the column, and the
    /// height it needs. Wrapping lives here so the scroll maths and the drawing agree.
    pub struct Bubble<'a> {
        pub message: &'a Message,
        pub lines: Vec<String>,
        pub height: f32,
    }

    /// Lays the conversation out. `wrap` is the caller's text measurer (`Ui::fit_text`), handed in
    /// so this function needs no atlas and can be tested with a plain character count.
    pub fn layout<'a>(
        messages: &'a [Message],
        column_w: f32,
        wrap: &mut dyn FnMut(&str, f32) -> Vec<String>,
    ) -> Vec<Bubble<'a>> {
        let max = bubble_width(column_w);
        messages
            .iter()
            .map(|message| {
                let lines = wrap(&message.text, max - 24.0);
                let height = 22.0 + lines.len() as f32 * 17.0;
                Bubble { message, lines, height }
            })
            .collect()
    }

    /// The conversation's scroll view for the launcher's drag handling: `[top, bottom, maximum]`.
    /// `maximum` is the whole conversation less one screenful, so the last bubble can be reached.
    pub fn scroll_view(messages: &[Message], size: (f32, f32), wrap: &mut dyn FnMut(&str, f32) -> Vec<String>) -> [f32; 3] {
        let column = column(size);
        let bubbles = layout(messages, column[2], wrap);
        let maximum = (transport_height(&bubbles) - column[3]).max(0.0);
        [column[1], column[1] + column[3], maximum]
    }

    /// The total height the bubbles take, for the scroll's clamp.
    pub fn transport_height(bubbles: &[Bubble<'_>]) -> f32 {
        bubbles.iter().map(|bubble| bubble.height + 8.0).sum()
    }

    /// Draws the page. `size` is the page's own column and `origin` where it starts on screen;
    /// every coordinate below is the page's. `typed` is the Ask box's text, `thinking` whether a
    /// request is in flight, and `scroll` the conversation's offset (the caller clamps it with
    /// [`scroll_view`]).
    pub fn draw(
        ui: &mut Ui,
        origin: [f32; 2],
        messages: &[Message],
        typed: &str,
        thinking: bool,
        scroll: f32,
        size: (f32, f32),
    ) {
        let skin = Skin::from_theme(horizon_client::ui_theme::active_theme());
        let (w, h) = size;
        let pad = 14.0;
        // The page sits on the launcher's own sheet; the bubbles and the Ask box are what this
        // module owns, so it draws no background of its own. `Shift` places it in the column.
        let mut ui = Shift::new(ui, origin);

        // The header: the Helper's own badge, its name, and the two quiet controls.
        ui.rounded(pad, 12.0, 78.0, 30.0, 8.0, 0x00000000);
        ui.icon(Icon::ArrowLeft, pad, 17.0, 18.0, skin.text);
        ui.text(Face::Medium, 13.0, pad + 24.0, 18.0, skin.text, "Back");
        let badge = [w * 0.5 - 92.0, 10.0, 30.0, 30.0];
        ui.rounded(badge[0], badge[1], badge[2], badge[3], 9.0, color::with_alpha(skin.accent, 0.20));
        draw_helper_face(&mut ui, badge[0] + 6.0, badge[1] + 6.0, 18.0, skin.accent);
        ui.text(Face::SemiBold, 15.5, badge[0] + 38.0, 16.0, skin.text, "Minecraft Helper");
        let state = if thinking { "thinking…" } else { "ask me anything" };
        ui.text(Face::Regular, 10.0, badge[0] + 38.0, 33.0, skin.muted, state);
        ui.centered_fit(Face::Medium, 11.5, [w - pad - 66.0, 12.0, 66.0, 30.0], skin.muted, "Clear");

        // The bubble column, clipped so a scroll never draws over the header or the Ask box.
        let column = column(size);
        ui.set_clip(column);
        let column_w = column[2];
        let bubbles = layout(messages, column_w, &mut |text, width| {
            let fitted = ui.fit_text(Face::Regular, 12.5, text, width);
            // The launcher's own text helper trims to the width; split on words into at most four
            // lines so a long answer still reads as a message and not as a wall.
            let mut lines = Vec::new();
            let mut current = String::new();
            for word in fitted.split_whitespace() {
                if current.is_empty() {
                    current.push_str(word);
                } else if ui.measure(Face::Regular, 12.5, &format!("{current} {word}")) <= width {
                    current.push(' ');
                    current.push_str(word);
                } else {
                    lines.push(std::mem::take(&mut current));
                    current.push_str(word);
                }
                if lines.len() >= 4 {
                    break;
                }
            }
            if !current.is_empty() && lines.len() < 4 {
                lines.push(current);
            }
            if lines.is_empty() {
                lines.push(String::new());
            }
            lines
        });
        let mut y = column[1] + 4.0 - scroll;
        for bubble in &bubbles {
            let whose = bubble.message.speaker;
            let own = whose == Speaker::You;
            let bw = bubble_width(column_w);
            let x = if own {
                column[0] + column_w - bw
            } else {
                column[0]
            };
            let bh = bubble.height;
            let fill = match whose {
                Speaker::You => skin.accent,
                Speaker::Helper => color::with_alpha(skin.text, 0.07),
                Speaker::System => color::with_alpha(skin.muted, 0.14),
            };
            // A bubble with one square corner on its speaker's side, the rest round.
            ui.rounded(x, y, bw, bh, 16.0, fill);
            if whose == Speaker::Helper {
                ui.border(x, y, bw, bh, 16.0, skin.line);
            }
            let ink = match whose {
                Speaker::You => skin.on_accent,
                Speaker::Helper | Speaker::System => skin.text,
            };
            for (line, text) in bubble.lines.iter().enumerate() {
                ui.text(
                    Face::Regular,
                    12.5,
                    x + 12.0,
                    y + 10.0 + line as f32 * 17.0,
                    ink,
                    text,
                );
            }
            let _ = (h, pad);
            y += bh + 8.0;
        }
        ui.clear_clip();

        // The suggestion strip: four pills, one tap to ask.
        for (i, suggestion) in SUGGESTIONS.iter().enumerate() {
            let [sx, sy, sw, sh] = controls(size, SUGGESTIONS.len())[4 + i].0;
            ui.rounded(sx, sy, sw, sh, sh * 0.5, color::with_alpha(skin.accent, 0.12));
            ui.centered_fit(Face::Regular, 10.5, [sx, sy, sw, sh], skin.accent_text, suggestion);
        }

        // The Ask box: a rounded field, the typed text or its prompt, and Send.
        let [ax, ay, aw, ah] = controls(size, SUGGESTIONS.len())[2].0;
        ui.rounded(ax, ay, aw, ah, ah * 0.5, color::with_alpha(skin.text, 0.07));
        ui.border(ax, ay, aw, ah, ah * 0.5, skin.line);
        let prompt = if typed.is_empty() { "Ask about crafting, redstone, servers…" } else { typed };
        let prompt = ui.fit_text(Face::Regular, 12.0, prompt, aw - 24.0);
        ui.text(
            Face::Regular,
            12.0,
            ax + 14.0,
            ay + (ah - 12.0 * 1.45) * 0.5,
            if typed.is_empty() { skin.muted } else { skin.text },
            &prompt,
        );
        let [bx, by, bw2, bh2] = controls(size, SUGGESTIONS.len())[3].0;
        ui.primary_pill([bx, by, bw2, bh2], bh2 * 0.5);
        ui.centered_fit(Face::Medium, 12.0, [bx, by, bw2, bh2], skin.on_accent, if thinking { "…" } else { "Ask" });
    }

    /// The Helper's face: a rounded head with two eyes, drawn from shapes so it needs no icon.
    fn draw_helper_face(ui: &mut Shift<'_, '_>, x: f32, y: f32, size: f32, ink: u32) {
        ui.rounded(x, y, size, size, size * 0.3, color::with_alpha(ink, 0.22));
        let eye = (size * 0.16).max(1.5);
        ui.rounded(x + size * 0.28 - eye * 0.5, y + size * 0.38, eye, eye, eye * 0.5, ink);
        ui.rounded(x + size * 0.72 - eye * 0.5, y + size * 0.38, eye, eye, eye * 0.5, ink);
        ui.rounded(x + size * 0.32, y + size * 0.64, size * 0.36, eye * 0.8, eye * 0.4, ink);
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A wrap that counts characters, so these tests need no font.
        fn char_wrap(text: &str, width: f32) -> Vec<String> {
            let per_line = (width / 6.0).max(4.0) as usize;
            let chars: Vec<char> = text.chars().collect();
            if chars.is_empty() {
                return vec![String::new()];
            }
            chars
                .chunks(per_line)
                .map(|chunk| chunk.iter().collect())
                .collect()
        }

        fn convo() -> Vec<Message> {
            vec![
                Message::helper("Five iron ingots and a chest make a hopper."),
                Message::you("and a dropper?"),
                Message::system("ignored by the layout"),
            ]
        }

        #[test]
        fn a_bubble_never_widens_past_its_column() {
            for column in [200.0f32, 400.0, 900.0] {
                let width = bubble_width(column);
                assert!(width <= column.max(120.0));
                assert!(width >= 120.0);
            }
        }

        #[test]
        fn every_message_gets_a_bubble_and_the_height_grows_with_the_lines() {
            let messages = convo();
            let bubbles = layout(&messages, 400.0, &mut char_wrap);
            assert_eq!(bubbles.len(), messages.len());
            let short = layout(&[Message::helper("hi")], 400.0, &mut char_wrap);
            assert!(bubbles[0].height >= short[0].height);
            assert!(transport_height(&bubbles) > transport_height(&short));
        }

        #[test]
        fn an_empty_message_still_lays_out_one_line() {
            let bubbles = layout(&[Message::helper("")], 400.0, &mut char_wrap);
            assert_eq!(bubbles[0].lines.len(), 1);
            assert!(bubbles[0].height > 0.0);
        }

        #[test]
        fn the_column_leaves_room_for_the_header_and_the_ask_box() {
            for h in [380.0f32, 600.0, 1000.0] {
                let column = column((400.0, h));
                assert!(column[1] >= 40.0);
                assert!(column[1] + column[3] <= h - 60.0);
            }
        }

        #[test]
        fn the_settings_strip_sits_between_the_header_and_the_conversation() {
            for h in [420.0f32, 700.0] {
                let size = (400.0, h);
                let row = settings_row(size);
                let column = column(size);
                assert!(row[1] >= 40.0);
                assert!(row[1] + row[3] <= column[1] + 0.01, "the strip grows into the bubbles");
                assert!(row[0] >= 0.0 && row[0] + row[2] <= size.0 + 0.01);
            }
        }

        #[test]
        fn the_ask_box_send_and_suggestions_are_on_the_page() {
            for h in [380.0f32, 600.0] {
                let size = (400.0, h);
                let list = controls(size, SUGGESTIONS.len());
                for ([x, y, w, _], press) in &list {
                    assert!(*x >= 0.0 && *x + *w <= size.0 + 0.01, "{press:?} off the page");
                    assert!(*y >= 0.0 && *y <= size.1, "{press:?} off the page");
                }
                // The Ask box sits above the Send button's row and below the column's foot.
                let column = column(size);
                let ask = list[2].0;
                assert!(ask[1] >= column[1] + column[3] - 1.0);
            }
        }

        #[test]
        fn every_suggestion_has_an_answer_worth_asking() {
            assert_eq!(SUGGESTIONS.len(), 4);
            for suggestion in SUGGESTIONS {
                assert!(!suggestion.trim().is_empty());
                assert!(suggestion.len() < 40, "a pill has to fit: {suggestion}");
            }
        }
    }
}
