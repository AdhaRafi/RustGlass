use crate::{css, i18n::tr, model::item_title, ui_kit::*, Desk};
use rust_glass::{
    input::Key,
    prelude::*,
    winit::{
        dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
        window::{Window, WindowLevel},
    },
};
use rustify_player::RepeatMode;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const CARD_W: f32 = 312.0;
pub const COMPACT_H: f32 = 202.0;
pub const HOVER_H: f32 = 248.0;
pub const IPOD_W: f32 = 388.0;
pub const IPOD_H: f32 = 166.0;
const QUEUE_ROW_H: f32 = 40.0;
const MAX_QUEUE_ROWS: usize = 3;
const COLLAPSE_GRACE_SECS: f64 = 0.36;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniWidgetStyle {
    #[default]
    Ipod,
    GlassCard,
}

impl MiniWidgetStyle {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ipod => "iPod Wheel",
            Self::GlassCard => "Glass Card",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Self::Ipod => Self::GlassCard,
            Self::GlassCard => Self::Ipod,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniWidgetSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl MiniWidgetSize {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    pub fn scale(self) -> f32 {
        match self {
            Self::Small => 0.82,
            Self::Medium => 1.0,
            Self::Large => 1.18,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Small => "S",
            Self::Medium => "M",
            Self::Large => "L",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "Compact",
            Self::Medium => "Normal",
            Self::Large => "Large",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Small => Self::Medium,
            Self::Medium => Self::Large,
            Self::Large => Self::Small,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniWidgetSkin {
    #[default]
    SpaceGray,
    Silver,
    Midnight,
    LiquidGlass,
    Emerald,
    Ocean,
    Sakura,
    Crimson,
}

impl MiniWidgetSkin {
    pub const ALL: [Self; 8] = [
        Self::SpaceGray,
        Self::Silver,
        Self::Midnight,
        Self::LiquidGlass,
        Self::Emerald,
        Self::Ocean,
        Self::Sakura,
        Self::Crimson,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::SpaceGray => "Space Gray",
            Self::Silver => "Silver",
            Self::Midnight => "Midnight",
            Self::LiquidGlass => "Liquid Glass",
            Self::Emerald => "Emerald",
            Self::Ocean => "Ocean",
            Self::Sakura => "Sakura",
            Self::Crimson => "Crimson",
        }
    }

    pub fn swatch(self) -> Color {
        match self {
            Self::SpaceGray => Color::hex(0x4b4e54),
            Self::Silver => Color::hex(0xd0d6de),
            Self::Midnight => Color::hex(0x161822),
            Self::LiquidGlass => accent_color(),
            Self::Emerald => Color::hex(0x10b981),
            Self::Ocean => Color::hex(0x0ea5e9),
            Self::Sakura => Color::hex(0xf472b6),
            Self::Crimson => Color::hex(0xe11d48),
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }

    /// `(body_top, body_bot, wheel_bg, wheel_ink, screen_top, screen_bot, accent)`
    fn palette(self, theme_acc: Color) -> (Color, Color, Color, Color, Color, Color, Color) {
        match self {
            Self::SpaceGray => (
                Color::hex(0x4a4c51),
                Color::hex(0x27292d),
                Color::hex(0x1f2024),
                Color::hex(0xdfe3ea),
                Color::hex(0x7c8b99),
                Color::hex(0x2e3640),
                Color::hex(0xdde6f2),
            ),
            Self::Silver => (
                Color::hex(0xe3e7ec),
                Color::hex(0xb0b7c1),
                Color::hex(0xf5f7fa),
                Color::hex(0x464c56),
                Color::hex(0x7d90a3),
                Color::hex(0x2b3644),
                Color::hex(0x3b82f6),
            ),
            Self::Midnight => (
                Color::hex(0x1a1c26),
                Color::hex(0x0b0c12),
                Color::hex(0x090a0f),
                Color::hex(0xd6d9e6),
                Color::hex(0x2d3247),
                Color::hex(0x10121b),
                theme_acc,
            ),
            Self::LiquidGlass => {
                let theme = css::active();
                let top = theme
                    .bg_top
                    .unwrap_or(Color::hex(0x1b1930))
                    .fade(0.76);
                let bot = theme
                    .bg_bottom
                    .unwrap_or(Color::hex(0x0b0c16))
                    .fade(0.88);
                (
                    top,
                    bot,
                    Color::black(0.42),
                    Color::white(0.92),
                    top.lerp(Color::WHITE, 0.16).fade(0.82),
                    bot.fade(0.92),
                    theme_acc,
                )
            }
            Self::Emerald => (
                Color::hex(0x154335),
                Color::hex(0x092119),
                Color::hex(0x071a14),
                Color::hex(0xd1fae5),
                Color::hex(0x1f5c4a),
                Color::hex(0x0b251e),
                Color::hex(0x34d399),
            ),
            Self::Ocean => (
                Color::hex(0x143554),
                Color::hex(0x08192b),
                Color::hex(0x061524),
                Color::hex(0xe0f2fe),
                Color::hex(0x204d73),
                Color::hex(0x0b1f33),
                Color::hex(0x38bdf8),
            ),
            Self::Sakura => (
                Color::hex(0x4a1d35),
                Color::hex(0x230c18),
                Color::hex(0x1c0913),
                Color::hex(0xfce7f3),
                Color::hex(0x632948),
                Color::hex(0x240e1a),
                Color::hex(0xfb7185),
            ),
            Self::Crimson => (
                Color::hex(0x4e1422),
                Color::hex(0x24070e),
                Color::hex(0x1b050a),
                Color::hex(0xffe4e6),
                Color::hex(0x691d2e),
                Color::hex(0x240910),
                Color::hex(0xff4d6d),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MiniWidgetPrefs {
    pub style: MiniWidgetStyle,
    pub skin: MiniWidgetSkin,
    pub size: MiniWidgetSize,
}

impl Default for MiniWidgetPrefs {
    fn default() -> Self {
        Self {
            style: MiniWidgetStyle::Ipod,
            skin: MiniWidgetSkin::SpaceGray,
            size: MiniWidgetSize::Medium,
        }
    }
}

#[derive(Default)]
pub struct MiniWidget {
    pub active: bool,
    pub hovered: bool,
    pub queue_open: bool,
    leave_at: Option<f64>,
    trim_at: Option<f64>,
    last_track_uri: String,
    last_target_size: (f32, f32),
    scrubbing: bool,
    scrub_value: f32,
    last_cover_click: f64,
    saved_size: Option<PhysicalSize<u32>>,
    saved_pos: Option<PhysicalPosition<i32>>,
    saved_max: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MiniAction {
    #[default]
    None,
    RestoreFull,
    DismissToTray,
}

pub fn target_widget_size(
    prefs: &MiniWidgetPrefs,
    hovered: bool,
    queue_open: bool,
    upcoming_count: usize,
) -> (f32, f32) {
    let s = prefs.size.scale();
    match prefs.style {
        MiniWidgetStyle::Ipod => {
            let w = (IPOD_W * s).round();
            let base_h = (IPOD_H * s).round();
            if !queue_open {
                return (w, base_h);
            }
            let rows = upcoming_count.min(MAX_QUEUE_ROWS);
            let extra = if rows == 0 {
                38.0
            } else {
                rows as f32 * (QUEUE_ROW_H - 4.0) + 18.0
            };
            (w, (base_h + extra).round())
        }
        MiniWidgetStyle::GlassCard => {
            let w = (CARD_W * s).round();
            let compact_h = (COMPACT_H * s).round();
            if !hovered {
                return (w, compact_h);
            }
            let hover_h = (HOVER_H * s).round();
            if !queue_open {
                return (w, hover_h);
            }
            let rows = upcoming_count.min(MAX_QUEUE_ROWS);
            let extra = if rows == 0 {
                36.0
            } else {
                rows as f32 * QUEUE_ROW_H + 10.0
            };
            (w, (hover_h + extra).round())
        }
    }
}

impl MiniWidget {
    pub fn enter(&mut self, w: &Window, saved_pos: Option<(i32, i32)>, prefs: &MiniWidgetPrefs) {
        if self.active {
            return;
        }
        self.saved_max = w.is_maximized();
        if self.saved_max {
            w.set_maximized(false);
        }
        self.saved_size = Some(w.inner_size());
        self.saved_pos = w.outer_position().ok();

        let (tw, th) = target_widget_size(prefs, false, false, 0);
        self.active = true;
        self.hovered = false;
        self.queue_open = false;
        self.leave_at = None;
        self.trim_at = Some(0.0);
        self.last_track_uri.clear();
        self.last_target_size = (tw, th);
        self.scrubbing = false;

        crate::chrome::set_mini_mode(true);
        w.set_resizable(false);
        w.set_min_inner_size(Some(LogicalSize::new(tw, th)));
        let _ = w.request_inner_size(LogicalSize::new(tw, th));
        w.set_window_level(WindowLevel::AlwaysOnTop);

        if let Some((x, y)) = saved_pos {
            w.set_outer_position(PhysicalPosition::new(x, y));
        } else if let Some(mon) = w.current_monitor().or_else(|| w.primary_monitor()) {
            let scale = mon.scale_factor();
            let area = mon.size();
            let pos = mon.position();
            let mw = (tw as f64 * scale) as i32;
            let mh = (th as f64 * scale) as i32;
            let margin = (22.0 * scale) as i32;
            let x = pos.x + (area.width as i32 - mw - margin).max(margin);
            let y = pos.y + (area.height as i32 - mh - (56.0 * scale) as i32).max(margin);
            w.set_outer_position(PhysicalPosition::new(x, y));
        }
        w.set_visible(true);
        w.set_minimized(false);
        w.request_redraw();
    }

    pub fn exit(&mut self, w: &Window) -> Option<(i32, i32)> {
        if !self.active {
            return None;
        }
        let last_pos = w.outer_position().ok().map(|p| (p.x, p.y));
        self.active = false;
        self.hovered = false;
        self.queue_open = false;
        self.leave_at = None;
        self.trim_at = None;
        self.last_track_uri.clear();
        self.last_target_size = (0.0, 0.0);
        self.scrubbing = false;

        crate::chrome::set_mini_mode(false);
        w.set_window_level(WindowLevel::Normal);
        w.set_resizable(true);
        w.set_min_inner_size(Some(LogicalSize::new(760.0, 540.0)));
        if let Some(size) = self.saved_size.take() {
            let _ = w.request_inner_size(size);
        } else {
            let _ = w.request_inner_size(LogicalSize::new(1340.0, 844.0));
        }
        if let Some(pos) = self.saved_pos.take() {
            w.set_outer_position(pos);
        }
        if self.saved_max {
            w.set_maximized(true);
        }
        w.set_visible(true);
        w.set_minimized(false);
        w.focus_window();
        w.request_redraw();
        last_pos
    }

    pub fn sync_hover(
        &mut self,
        prefs: &MiniWidgetPrefs,
        pointer_inside: bool,
        now: f64,
        upcoming_count: usize,
        w: Option<&Window>,
    ) -> bool {
        let mut changed = false;
        if pointer_inside || self.scrubbing {
            self.leave_at = None;
            if !self.hovered {
                self.hovered = true;
                changed = true;
            }
        } else if self.hovered {
            let left_since = *self.leave_at.get_or_insert(now);
            if now - left_since >= COLLAPSE_GRACE_SECS {
                self.hovered = false;
                if prefs.style == MiniWidgetStyle::GlassCard {
                    self.queue_open = false;
                }
                self.leave_at = None;
                changed = true;
            }
        }

        let target = target_widget_size(prefs, self.hovered, self.queue_open, upcoming_count);
        if (target.0 - self.last_target_size.0).abs() > 0.5
            || (target.1 - self.last_target_size.1).abs() > 0.5
        {
            self.last_target_size = target;
            if let Some(win) = w {
                win.set_min_inner_size(Some(LogicalSize::new(target.0, target.1)));
                let _ = win.request_inner_size(LogicalSize::new(target.0, target.1));
            }
            changed = true;
        }
        changed
    }

    pub fn draw(
        &mut self,
        ctx: &mut Context,
        desk: &mut Desk,
        glow: ImageId,
        window: Option<&Window>,
    ) -> MiniAction {
        let screen = ctx.screen;

        if ctx.input.take_key(Key::Escape) {
            return MiniAction::RestoreFull;
        }
        if ctx.input.take_key(Key::Space) {
            desk.toggle();
        }

        let track = desk.audio.now_playing.clone();
        let art = track
            .as_ref()
            .map(|t| t.art.clone())
            .filter(|a| !a.sources.is_empty());
        let upcoming = desk.audio.upcoming.clone();
        let upcoming_count = upcoming.len();
        let prefs = desk.extra.mini_widget.clone();

        let pointer_inside = ctx.input.pointer.is_some_and(|p| screen.contains(p));
        let hover_changed =
            self.sync_hover(&prefs, pointer_inside, ctx.time, upcoming_count, window);

        let cur_uri = track.as_ref().map(|t| t.uri.as_str()).unwrap_or("");
        if cur_uri != self.last_track_uri {
            self.last_track_uri = cur_uri.to_owned();
            if !self.queue_open {
                desk.art.trim_for_mini(ctx, art.as_ref());
            }
            self.trim_at = Some(ctx.time + 0.45);
        }
        if let Some(at) = self.trim_at {
            if at == 0.0 {
                self.trim_at = Some(ctx.time + 0.45);
            } else if ctx.time >= at {
                self.trim_at = None;
                if !self.queue_open {
                    desk.art.trim_for_mini(ctx, art.as_ref());
                }
                crate::native::trim_working_set();
            }
        }

        let action = match prefs.style {
            MiniWidgetStyle::Ipod => {
                self.draw_ipod(ctx, desk, glow, window, &prefs, track.as_ref(), art.as_ref(), &upcoming)
            }
            MiniWidgetStyle::GlassCard => self.draw_glass_card(
                ctx,
                desk,
                glow,
                window,
                &prefs,
                track.as_ref(),
                art.as_ref(),
                &upcoming,
            ),
        };

        let playing = desk.audio.is_playing();
        if self.scrubbing || hover_changed {
            ctx.request_repaint();
        } else if self.leave_at.is_some() {
            ctx.request_repaint_after(Duration::from_millis(40));
        } else if playing {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_millis(1500));
        }

        action
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_ipod(
        &mut self,
        ctx: &mut Context,
        desk: &mut Desk,
        glow: ImageId,
        window: Option<&Window>,
        prefs: &MiniWidgetPrefs,
        track: Option<&rustify_core::catalog::Track>,
        art: Option<&rustify_core::catalog::ImageSet>,
        upcoming: &[rustify_player::UpcomingItem],
    ) -> MiniAction {
        let screen = ctx.screen;
        let s = prefs.size.scale();
        let body_h = (IPOD_H * s).round().min(screen.height());
        let body_rect = rect(screen.left(), screen.top(), screen.width(), body_h);
        let theme_acc = accent_color();
        let (body_top, body_bot, wheel_bg, wheel_ink, lcd_top, lcd_bot, skin_acc) =
            prefs.skin.palette(theme_acc);
        let is_silver = prefs.skin == MiniWidgetSkin::Silver;

        // Backdrop: for LiquidGlass skin, render dynamic blurred wallpaper behind the chassis
        if prefs.skin == MiniWidgetSkin::LiquidGlass {
            let cover_color = track
                .and_then(|t| t.color.or_else(|| desk.art.color(&t.art)))
                .unwrap_or(0x8056fa);
            desk.art
                .wallpaper(ctx, art.filter(|_| !desk.extra.plain), glow, cover_color);
        }

        // Outer iPod anodized / glass chassis
        {
            let mut bg = ctx.background();
            bg.gradient(screen, 0., body_top, body_bot, vec2(0.15, 1.0));
            if prefs.skin == MiniWidgetSkin::LiquidGlass {
                bg.image(
                    Rect::from_center_size(
                        vec2(body_rect.left() + 80. * s, body_rect.top() + 50. * s),
                        vec2(240. * s, 160. * s),
                    ),
                    0.,
                    glow,
                    UV,
                    skin_acc.fade(0.22),
                );
            }
            // Subtle top specular highlight edge
            bg.gradient(
                rect(screen.left(), screen.top(), screen.width(), 1.5),
                0.,
                Color::white(if is_silver { 0.65 } else { 0.24 }),
                skin_acc.fade(0.16),
                vec2(1., 0.),
            );
            bg.stroke(
                screen.shrink(0.5),
                8.,
                1.0,
                if is_silver {
                    Color::black(0.16)
                } else {
                    Color::white(0.16)
                },
            );
        }

        let playing = desk.audio.is_playing();
        let duration_ms = desk.audio.duration_ms.max(1);
        let pos_ms = if self.scrubbing {
            (self.scrub_value as f64 * duration_ms as f64) as u64
        } else {
            desk.audio.position_ms.min(duration_ms)
        };
        let progress_frac = (pos_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);
        let title_str = track
            .map(|t| item_title(&t.uri, &t.title).to_owned())
            .unwrap_or_else(|| tr("Nothing playing").to_owned());
        let artist_str = track
            .map(|t| t.artist_names.clone())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| tr("RustGlass").to_owned());

        let mut action = MiniAction::None;
        let mut want_drag = false;
        let mut do_toggle = false;
        let mut do_prev = false;
        let mut do_next = false;
        let mut toggle_queue = false;
        let mut play_queue_idx: Option<usize> = None;
        let mut commit_seek: Option<u64> = None;
        let mut next_style = false;
        let mut next_skin = false;
        let mut next_size = false;

        let pad = (14.0 * s).round();
        let lcd_w = ((body_rect.width() - pad * 2.0) * 0.56).round();
        let lcd_outer = rect(
            body_rect.left() + pad,
            body_rect.top() + pad,
            lcd_w,
            (body_h - pad * 2.0).max(80.0),
        );
        let lcd_inner = lcd_outer.shrink((2.5 * s).max(2.0));

        let wheel_zone_left = lcd_outer.right() + (10.0 * s);
        let wheel_zone_w = (body_rect.right() - pad - wheel_zone_left).max(60.0);
        let wheel_d = (wheel_zone_w.min(body_h - pad * 1.85)).max(72.0);
        let wheel_center = vec2(
            wheel_zone_left + wheel_zone_w * 0.5,
            body_rect.center().y + if self.hovered { 4.0 * s } else { 0.0 },
        );
        let wheel_rect = Rect::from_center_size(wheel_center, Vec2::splat(wheel_d));
        let inner_d = (wheel_d * 0.37).round();
        let center_rect = Rect::from_center_size(wheel_center, Vec2::splat(inner_d));

        region(ctx, "mini-ipod-root", screen, |ui| {
            // === Left Inset LCD Screen ===
            {
                let mut p = ui.painter();
                // Glossy black outer bezel
                p.fill(lcd_outer, (10.0 * s).max(7.0), Color::hex(0x0c0e12));
                p.stroke(lcd_outer, (10.0 * s).max(7.0), 1.0, Color::white(0.14));
                // Backlit LCD gradient
                p.gradient(
                    lcd_inner,
                    (7.5 * s).max(5.0),
                    lcd_top,
                    lcd_bot,
                    vec2(0.15, 1.0),
                );
                // Top glass sheen inside LCD
                let sheen = rect(
                    lcd_inner.left(),
                    lcd_inner.top(),
                    lcd_inner.width(),
                    lcd_inner.height() * 0.38,
                );
                p.gradient(
                    sheen,
                    (6.0 * s).max(4.0),
                    Color::white(0.16),
                    Color::white(0.0),
                    vec2(0.0, 1.0),
                );
            }

            // Album cover inside LCD (left)
            let lcd_pad = (9.0 * s).round();
            let prog_h = (22.0 * s).round();
            let art_sz = (lcd_inner.height() - lcd_pad * 2.0 - prog_h - 4.0 * s)
                .min(lcd_inner.width() * 0.44)
                .max(40.0)
                .round();
            let art_rect = rect(lcd_inner.left() + lcd_pad, lcd_inner.top() + lcd_pad, art_sz, art_sz);

            if let Some(art_set) = art {
                desk.cover(ui, art_rect, art_set, false, Icon::Music);
            } else {
                let mut p = ui.painter();
                p.gradient(
                    art_rect,
                    (7.0 * s).max(5.0),
                    Color::hex(0x2d3247),
                    Color::hex(0x141724),
                    vec2(0.3, 1.0),
                );
                p.icon(art_rect.center(), 20.0 * s, Icon::Music, skin_acc.fade(0.85));
            }
            ui.painter()
                .stroke(art_rect, (7.0 * s).max(5.0), 1.0, Color::white(0.24));

            let (art_r, _) = hit(
                ui,
                "ipod-art",
                art_rect,
                tr("Double-click to open RustGlass"),
            );
            if art_r.clicked() {
                if ui.ctx.time - self.last_cover_click < 0.36 {
                    action = MiniAction::RestoreFull;
                }
                self.last_cover_click = ui.ctx.time;
            }

            // Track title + artist inside LCD (right of album art)
            let tx = art_rect.right() + (9.0 * s).round();
            let tw = (lcd_inner.right() - lcd_pad - tx).max(36.0);
            let title_fs = (14.5 * s).clamp(11.5, 17.5);
            let artist_fs = (11.5 * s).clamp(9.5, 13.5);
            let (line1, line2) = split_two_lines(&title_str, 16);
            if let Some(l2) = line2 {
                text(
                    ui,
                    rect(tx, art_rect.top() + 3.0 * s, tw, title_fs + 4.0),
                    &line1,
                    title_fs,
                    Weight::Bold,
                    Color::WHITE,
                );
                text(
                    ui,
                    rect(tx, art_rect.top() + title_fs + 5.0 * s, tw, title_fs + 4.0),
                    &l2,
                    title_fs,
                    Weight::Bold,
                    Color::WHITE,
                );
                text(
                    ui,
                    rect(tx, art_rect.top() + title_fs * 2.0 + 10.0 * s, tw, artist_fs + 4.0),
                    &artist_str,
                    artist_fs,
                    Weight::Medium,
                    Color::white(0.82),
                );
            } else {
                text(
                    ui,
                    rect(tx, art_rect.top() + 10.0 * s, tw, title_fs + 5.0),
                    &line1,
                    title_fs,
                    Weight::Bold,
                    Color::WHITE,
                );
                text(
                    ui,
                    rect(tx, art_rect.top() + title_fs + 16.0 * s, tw, artist_fs + 5.0),
                    &artist_str,
                    artist_fs,
                    Weight::Medium,
                    Color::white(0.82),
                );
            }

            // Bottom inside LCD: Elapsed | Scrubbable iPod progress bar | Total time
            let time_fs = (10.5 * s).clamp(8.5, 12.5);
            let elapsed_txt = format_elapsed(pos_ms);
            let total_txt = format_elapsed(duration_ms);
            let time_w = (34.0 * s).round();
            let prog_y = lcd_inner.bottom() - prog_h + 2.0 * s;

            text(
                ui,
                rect(lcd_inner.left() + lcd_pad, prog_y, time_w, prog_h - 4.0),
                &elapsed_txt,
                time_fs,
                Weight::Semibold,
                Color::white(0.9),
            );
            let tot_w = ui.ctx.measure(&total_txt, time_fs, Weight::Semibold).x + 2.0;
            text(
                ui,
                rect(lcd_inner.right() - lcd_pad - tot_w, prog_y, tot_w, prog_h - 4.0),
                &total_txt,
                time_fs,
                Weight::Semibold,
                Color::white(0.9),
            );

            let bar_left = lcd_inner.left() + lcd_pad + time_w + 4.0;
            let bar_right = lcd_inner.right() - lcd_pad - tot_w - 6.0;
            let bar_w = (bar_right - bar_left).max(24.0);
            let bar_hit = rect(bar_left, prog_y, bar_w, prog_h - 4.0);
            let bar_id = ui.make_id("ipod-seek");
            let bar_resp = ui.interact(bar_id, bar_hit, Sense::Drag);
            if bar_resp.hovered || bar_resp.held {
                ui.ctx.cursor = rust_glass::context::Cursor::Pointer;
            }
            if bar_resp.pressed || bar_resp.held {
                if let Some(pt) = ui.ctx.input.pointer {
                    self.scrubbing = true;
                    self.scrub_value =
                        ((pt.x - bar_hit.left()) / bar_hit.width().max(1.0)).clamp(0.0, 1.0);
                }
            } else if self.scrubbing {
                self.scrubbing = false;
                commit_seek = Some((self.scrub_value as f64 * duration_ms as f64) as u64);
            }

            let shown_frac = if self.scrubbing {
                self.scrub_value
            } else {
                progress_frac
            };
            {
                let mut p = ui.painter();
                let tr_h = (7.0 * s).clamp(5.0, 9.0);
                let tr_r = Rect::from_center_size(bar_hit.center(), vec2(bar_w, tr_h));
                p.fill(tr_r, (3.0 * s).max(2.0), Color::black(0.32));
                p.stroke(tr_r, (3.0 * s).max(2.0), 0.8, Color::white(0.16));
                let fill_w = (bar_w * shown_frac).max(0.0);
                if fill_w > 1.0 {
                    let fill_r = rect(tr_r.left(), tr_r.top(), fill_w, tr_h);
                    p.gradient(
                        fill_r,
                        (3.0 * s).max(2.0),
                        skin_acc.lerp(Color::WHITE, 0.35),
                        Color::WHITE.fade(0.92),
                        vec2(1., 0.),
                    );
                }
            }

            // === Right Circular Click Wheel ===
            {
                let mut p = ui.painter();
                p.shadow(wheel_rect, Corner::Capsule, 8.0 * s, Color::black(0.34));
                p.fill(wheel_rect, Corner::Capsule, wheel_bg);
                p.stroke(
                    wheel_rect,
                    Corner::Capsule,
                    1.2,
                    if is_silver {
                        Color::black(0.14)
                    } else {
                        Color::white(0.14)
                    },
                );
            }

            let ring_r = (wheel_d * 0.5 + inner_d * 0.5) * 0.5;
            let btn_sz = (wheel_d * 0.28).max(24.0);

            // Top: MUSIC (toggle Up Next drawer)
            let music_r = Rect::from_center_size(
                vec2(wheel_center.x, wheel_center.y - ring_r),
                vec2(wheel_d * 0.48, btn_sz * 0.85),
            );
            {
                let (mr, mh) = hit(ui, "ipod-wheel-music", music_r, tr("Up next"));
                if mh > 0.02 || self.queue_open {
                    ui.painter().fill(
                        music_r.shrink(2.0),
                        Corner::Capsule,
                        if self.queue_open {
                            skin_acc.fade(0.26)
                        } else {
                            Color::white(0.10 * mh)
                        },
                    );
                }
                center(
                    ui,
                    music_r,
                    "MUSIC",
                    (10.0 * s).clamp(8.0, 12.0),
                    Weight::Bold,
                    if self.queue_open {
                        skin_acc
                    } else {
                        wheel_ink.fade(0.85 + 0.15 * mh)
                    },
                );
                if mr.clicked() {
                    toggle_queue = true;
                }
            }

            // Left: Previous
            let prev_r = Rect::from_center_size(
                vec2(wheel_center.x - ring_r, wheel_center.y),
                Vec2::splat(btn_sz),
            );
            if wheel_icon_btn(ui, "ipod-wheel-prev", prev_r, Icon::Backward, tr("Previous"), 13.5 * s, wheel_ink) {
                do_prev = true;
            }

            // Right: Next
            let next_r = Rect::from_center_size(
                vec2(wheel_center.x + ring_r, wheel_center.y),
                Vec2::splat(btn_sz),
            );
            if wheel_icon_btn(ui, "ipod-wheel-next", next_r, Icon::Forward, tr("Next"), 13.5 * s, wheel_ink) {
                do_next = true;
            }

            // Bottom: Play / Pause
            let play_r = Rect::from_center_size(
                vec2(wheel_center.x, wheel_center.y + ring_r),
                Vec2::splat(btn_sz),
            );
            let play_ic = if playing { Icon::Pause } else { Icon::Play };
            if wheel_icon_btn(ui, "ipod-wheel-play", play_r, play_ic, tr("Play / Pause"), 13.5 * s, wheel_ink) {
                do_toggle = true;
            }

            // Center Select Button (click = play/pause, double-click = open full RustGlass)
            {
                let (cr, ch) = hit(
                    ui,
                    "ipod-wheel-center",
                    center_rect,
                    tr("Click: Play/Pause · Double-click: Expand RustGlass"),
                );
                let cd = press(ui, &cr);
                let draw_c = center_rect.shrink(cd * 1.4);
                let mut p = ui.painter();
                p.gradient(
                    draw_c,
                    Corner::Capsule,
                    body_top.lerp(Color::WHITE, ch * 0.12),
                    body_bot,
                    vec2(0.2, 1.0),
                );
                p.stroke(
                    draw_c,
                    Corner::Capsule,
                    1.0,
                    if is_silver {
                        Color::black(0.18)
                    } else {
                        Color::white(0.18)
                    },
                );
                if cr.clicked() {
                    if ui.ctx.time - self.last_cover_click < 0.34 {
                        action = MiniAction::RestoreFull;
                    } else {
                        do_toggle = true;
                    }
                    self.last_cover_click = ui.ctx.time;
                }
            }

            // === Subtle Hover Utility Bar (Style · Skin · S/M/L · Expand · Close) ===
            let hover_a = ui
                .ctx
                .animate_bool(ui.make_id("ipod-hover-bar"), self.hovered, Tuning::SNAP);
            if hover_a > 0.03 {
                let prev_op = ui.opacity;
                ui.opacity *= hover_a;
                let bar_w_ctl = 118.0;
                let bar_h_ctl = 22.0;
                let ctl = rect(
                    body_rect.right() - bar_w_ctl - 8.0,
                    body_rect.top() + 5.0,
                    bar_w_ctl,
                    bar_h_ctl,
                );
                {
                    let mut p = ui.painter();
                    p.fill(ctl, Corner::Capsule, Color::black(0.46));
                    p.stroke(ctl, Corner::Capsule, 1.0, Color::white(0.18));
                }
                let bx = ctl.left() + 3.0;
                let by = ctl.top() + 2.0;

                // 1. Toggle Style (iPod <-> Glass Card)
                if mini_tiny_btn(
                    ui,
                    "ipod-ctl-style",
                    rect(bx, by, 20.0, 18.0),
                    Icon::Devices,
                    tr("Switch widget style (iPod / Glass Card)"),
                ) {
                    next_style = true;
                }
                // 2. Cycle Skin Color
                {
                    let sr = rect(bx + 22.0, by, 20.0, 18.0);
                    let (r, h) = hit(ui, "ipod-ctl-skin", sr, tr("Change widget color"));
                    let dot = Rect::from_center_size(sr.center(), Vec2::splat(10.0 + h * 1.5));
                    ui.painter().fill(dot, Corner::Capsule, prefs.skin.swatch());
                    ui.painter()
                        .stroke(dot, Corner::Capsule, 1.2, Color::white(0.85));
                    if r.clicked() {
                        next_skin = true;
                    }
                }
                // 3. Cycle Size (S / M / L)
                {
                    let zr = rect(bx + 44.0, by, 22.0, 18.0);
                    let (r, h) = hit(ui, "ipod-ctl-size", zr, tr("Resize widget (S / M / L)"));
                    if h > 0.02 {
                        ui.painter()
                            .fill(zr, Corner::Capsule, Color::white(0.14 * h));
                    }
                    center(
                        ui,
                        zr,
                        prefs.size.short_label(),
                        10.0,
                        Weight::Bold,
                        Color::white(0.85 + 0.15 * h),
                    );
                    if r.clicked() {
                        next_size = true;
                    }
                }
                // 4. Expand Full Window
                if mini_tiny_btn(
                    ui,
                    "ipod-ctl-expand",
                    rect(bx + 68.0, by, 20.0, 18.0),
                    Icon::ArrowsOut,
                    tr("Expand RustGlass"),
                ) {
                    action = MiniAction::RestoreFull;
                }
                // 5. Close / Hide Widget (music keeps playing)
                if mini_tiny_btn(
                    ui,
                    "ipod-ctl-close",
                    rect(bx + 90.0, by, 20.0, 18.0),
                    Icon::Close,
                    tr("Hide widget (keeps playing in background)"),
                ) {
                    action = MiniAction::DismissToTray;
                }
                ui.opacity = prev_op;
            }

            // === Optional Up Next Queue Drawer (toggled by clicking MUSIC on wheel) ===
            if self.queue_open && screen.height() > body_h + 24.0 {
                let drawer_top = body_h + 4.0;
                ui.painter().line(
                    vec2(screen.left() + pad, body_h),
                    vec2(screen.right() - pad, body_h),
                    1.0,
                    Color::white(0.12),
                );
                let inner_w = (screen.width() - pad * 2.0).max(120.0);
                if upcoming.is_empty() {
                    center(
                        ui,
                        rect(screen.left() + pad, drawer_top + 4.0, inner_w, 24.0),
                        tr("Queue is empty"),
                        11.5,
                        Weight::Medium,
                        if is_silver { Color::hex(0x374151) } else { MUTED },
                    );
                } else {
                    let text_main = if is_silver { Color::hex(0x111827) } else { WHITE };
                    let text_sub = if is_silver { Color::hex(0x4b5563) } else { MUTED };
                    for (idx, item) in upcoming.iter().take(MAX_QUEUE_ROWS).enumerate() {
                        let row_r = rect(
                            screen.left() + pad,
                            drawer_top + idx as f32 * (QUEUE_ROW_H - 4.0),
                            inner_w,
                            QUEUE_ROW_H - 7.0,
                        );
                        let (rr, rh) = hit(ui, ("ipod-q-row", idx), row_r, &item.track.title);
                        if rh > 0.01 {
                            ui.painter().fill(row_r, 8.0, Color::white(0.11 * rh));
                        }
                        let thumb = rect(row_r.left() + 4.0, row_r.center().y - 11.0, 22.0, 22.0);
                        desk.cover(ui, thumb, &item.track.art, false, Icon::Music);
                        let dur_txt = format_elapsed(item.track.duration_ms);
                        let dur_w = ui.ctx.measure(&dur_txt, 10.0, Weight::Regular).x + 6.0;
                        let qx = thumb.right() + 8.0;
                        let qw = (row_r.right() - qx - dur_w - 6.0).max(40.0);
                        text(
                            ui,
                            rect(qx, row_r.top() + 1.0, qw, 15.0),
                            item_title(&item.track.uri, &item.track.title),
                            11.5,
                            Weight::Semibold,
                            text_main,
                        );
                        text(
                            ui,
                            rect(qx, row_r.top() + 16.0, qw, 13.0),
                            &item.track.artist_names,
                            10.0,
                            Weight::Regular,
                            text_sub,
                        );
                        text(
                            ui,
                            rect(row_r.right() - dur_w - 3.0, row_r.top(), dur_w, row_r.height()),
                            &dur_txt,
                            10.0,
                            Weight::Regular,
                            text_sub,
                        );
                        if rr.clicked() {
                            play_queue_idx = Some(idx);
                        }
                    }
                }
            }

            if ui.ctx.input.pressed
                && !ui.ctx.any_active()
                && ui.ctx.input.pointer.is_some_and(|p| screen.contains(p))
            {
                want_drag = true;
            }
        });

        self.apply_interactions(
            ctx,
            desk,
            window,
            art,
            upcoming.len(),
            do_toggle,
            do_prev,
            do_next,
            false,
            false,
            false,
            track,
            play_queue_idx,
            commit_seek,
            toggle_queue,
            next_style,
            next_skin,
            next_size,
            want_drag,
        );

        action
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_glass_card(
        &mut self,
        ctx: &mut Context,
        desk: &mut Desk,
        glow: ImageId,
        window: Option<&Window>,
        prefs: &MiniWidgetPrefs,
        track: Option<&rustify_core::catalog::Track>,
        art: Option<&rustify_core::catalog::ImageSet>,
        upcoming: &[rustify_player::UpcomingItem],
    ) -> MiniAction {
        let screen = ctx.screen;
        let s = prefs.size.scale();
        let cover_color = track
            .and_then(|t| t.color.or_else(|| desk.art.color(&t.art)))
            .unwrap_or(0x8056fa);

        desk.art
            .wallpaper(ctx, art.filter(|_| !desk.extra.plain), glow, cover_color);

        let theme = css::active();
        let theme_acc = accent_color();
        let (skin_top, skin_bot, _, _, _, _, skin_acc) = prefs.skin.palette(theme_acc);
        let acc = if prefs.skin == MiniWidgetSkin::LiquidGlass {
            theme_acc
        } else {
            skin_acc
        };
        let glass_alpha = (0.62 + theme.glass_tint.unwrap_or(0.22) * 0.24).clamp(0.58, 0.88);
        let bg_top = if prefs.skin == MiniWidgetSkin::LiquidGlass {
            theme.bg_top.unwrap_or(Color::hex(0x141522)).fade(glass_alpha)
        } else {
            skin_top.fade(0.84)
        };
        let bg_bot = if prefs.skin == MiniWidgetSkin::LiquidGlass {
            theme
                .bg_bottom
                .unwrap_or(Color::hex(0x090a12))
                .fade((glass_alpha + 0.14).min(0.95))
        } else {
            skin_bot.fade(0.92)
        };
        {
            let mut bg = ctx.background();
            bg.gradient(screen, 0., bg_top, bg_bot, vec2(0.18, 1.0));
            bg.image(
                Rect::from_center_size(
                    vec2(screen.left() + 60.0 * s, screen.top() + 50.0 * s),
                    vec2(220.0 * s, 170.0 * s),
                ),
                0.,
                glow,
                UV,
                acc.fade(0.18),
            );
            bg.gradient(
                rect(screen.left(), screen.top(), screen.width(), 1.5),
                0.,
                Color::white(0.26),
                acc.fade(0.22),
                vec2(1., 0.),
            );
            bg.stroke(
                screen.shrink(0.5),
                8.,
                1.0,
                theme.surface_border.unwrap_or_else(|| Color::white(0.16)),
            );
        }

        let mut action = MiniAction::None;
        let playing = desk.audio.is_playing();
        let shuffle = desk.audio.shuffle;
        let repeat = desk.audio.repeat;
        let duration_ms = desk.audio.duration_ms.max(1);
        let pos_ms = if self.scrubbing {
            (self.scrub_value as f64 * duration_ms as f64) as u64
        } else {
            desk.audio.position_ms.min(duration_ms)
        };
        let progress_frac = (pos_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);
        let title_str = track
            .map(|t| item_title(&t.uri, &t.title).to_owned())
            .unwrap_or_else(|| tr("Nothing playing").to_owned());
        let artist_str = track
            .map(|t| t.artist_names.clone())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| tr("RustGlass").to_owned());
        let is_liked = track.is_some_and(|t| desk.likes.contains(&t.uri));

        let upcoming_count = upcoming.len();
        let total_tracks = desk
            .audio
            .context_len
            .max(upcoming_count + usize::from(track.is_some()));
        let counter_label = if total_tracks > 0 {
            let cur = (desk.audio.context_index + 1).min(total_tracks);
            format!("{cur} / {total_tracks}")
        } else {
            "0 / 0".to_owned()
        };

        let mut want_drag = false;
        let mut do_toggle = false;
        let mut do_prev = false;
        let mut do_next = false;
        let mut do_shuffle = false;
        let mut do_repeat = false;
        let mut do_like = false;
        let mut toggle_queue = false;
        let mut play_queue_idx: Option<usize> = None;
        let mut commit_seek: Option<u64> = None;
        let mut next_style = false;
        let mut next_skin = false;
        let mut next_size = false;

        let pad = (15.0 * s).round();
        let inner_w = (screen.width() - pad * 2.0).max(120.0);

        region(ctx, "mini-card-root", screen, |ui| {
            let status_y = screen.top() + (10.0 * s).round();
            {
                let moving = playing
                    && ui.ctx.input.focused
                    && !ui.ctx.theme.reduce_motion
                    && !desk.extra.eco;
                let time = (ui.ctx.time % 3600.0) as f32;
                let mut p = ui.painter();
                for i in 0..4 {
                    let bx = screen.left() + pad + i as f32 * 4.2;
                    let bh = if moving {
                        let wave = (time * 6.5 + i as f32 * 1.15).sin() * 0.5 + 0.5;
                        3.5 + wave * 7.0
                    } else if playing {
                        [4.5, 8.5, 6.0, 7.5][i]
                    } else {
                        2.8
                    };
                    let bar = rect(bx, status_y + 9.5 - bh * 0.5, 2.5, bh);
                    p.fill(bar, Corner::Capsule, acc);
                }
            }
            text(
                ui,
                rect(screen.left() + pad + 22.0, status_y, 76.0, 19.0),
                if playing { tr("PLAYING") } else { tr("PAUSED") },
                9.5,
                Weight::Bold,
                MUTED,
            );

            // Top-right actions: Style · Skin · Size · Expand · Close
            let close_r = rect(screen.right() - pad - 20.0, status_y - 1.0, 20.0, 20.0);
            let expand_r = rect(close_r.left() - 23.0, status_y - 1.0, 20.0, 20.0);
            let size_r = rect(expand_r.left() - 24.0, status_y - 1.0, 21.0, 20.0);
            let skin_r = rect(size_r.left() - 23.0, status_y - 1.0, 20.0, 20.0);
            let style_r = rect(skin_r.left() - 23.0, status_y - 1.0, 20.0, 20.0);

            if mini_subtle_btn(ui, "mini-style", style_r, Icon::Devices, tr("Switch to iPod Wheel")) {
                next_style = true;
            }
            {
                let (r, h) = hit(ui, "mini-skin", skin_r, tr("Change widget color"));
                ui.painter()
                    .fill(skin_r, Corner::Capsule, Color::white(0.06 + 0.14 * h));
                let dot = Rect::from_center_size(skin_r.center(), Vec2::splat(9.5));
                ui.painter().fill(dot, Corner::Capsule, prefs.skin.swatch());
                if r.clicked() {
                    next_skin = true;
                }
            }
            {
                let (r, h) = hit(ui, "mini-size", size_r, tr("Resize widget (S / M / L)"));
                ui.painter()
                    .fill(size_r, Corner::Capsule, Color::white(0.06 + 0.14 * h));
                center(
                    ui,
                    size_r,
                    prefs.size.short_label(),
                    10.0,
                    Weight::Bold,
                    muted_color().lerp(text_color(), h),
                );
                if r.clicked() {
                    next_size = true;
                }
            }
            if mini_subtle_btn(
                ui,
                "mini-restore-full",
                expand_r,
                Icon::ArrowsOut,
                tr("Expand RustGlass"),
            ) {
                action = MiniAction::RestoreFull;
            }
            if mini_subtle_btn(
                ui,
                "mini-close-tray",
                close_r,
                Icon::Close,
                tr("Hide widget (keeps playing in background)"),
            ) {
                action = MiniAction::DismissToTray;
            }

            // Hero Track Block
            let hero_y = screen.top() + (37.0 * s).round();
            let art_sz = (60.0 * s).round();
            let art_rect = rect(screen.left() + pad, hero_y, art_sz, art_sz);

            if let Some(art_set) = art {
                desk.cover(ui, art_rect, art_set, false, Icon::Music);
            } else {
                let mut p = ui.painter();
                p.gradient(
                    art_rect,
                    12.,
                    Color::hex(0x28243d),
                    Color::hex(0x141222),
                    vec2(0.3, 1.),
                );
                p.icon(art_rect.center(), 22.0 * s, Icon::Music, acc.fade(0.8));
            }
            ui.painter()
                .stroke(art_rect, 12., 1.0, Color::white(0.18));

            let (art_r, _) = hit(ui, "mini-art", art_rect, tr("Double-click to open RustGlass"));
            if art_r.clicked() {
                if ui.ctx.time - self.last_cover_click < 0.36 {
                    action = MiniAction::RestoreFull;
                }
                self.last_cover_click = ui.ctx.time;
            }

            let info_x = art_rect.right() + (11.0 * s).round();
            let info_w = (screen.right() - info_x - pad).max(70.0);

            text(
                ui,
                rect(info_x, hero_y + 1.0, info_w, 19.0 * s),
                &title_str,
                (14.5 * s).clamp(12.0, 17.0),
                Weight::Bold,
                WHITE,
            );
            text(
                ui,
                rect(info_x, hero_y + 19.0 * s, info_w, 16.0 * s),
                &artist_str,
                (12.0 * s).clamp(10.0, 14.0),
                Weight::Medium,
                MUTED,
            );

            let heart_r = rect(info_x, hero_y + 37.0 * s, 23.0 * s, 23.0 * s);
            {
                let (hr, hh) = hit(
                    ui,
                    "mini-heart",
                    heart_r,
                    if is_liked {
                        tr("Remove from Liked Songs")
                    } else {
                        tr("Save to Liked Songs")
                    },
                );
                let hd = press(ui, &hr);
                let draw_r = heart_r.shrink(hd * 1.2);
                let mut p = ui.painter();
                let bg_c = if is_liked {
                    PINK.fade(0.18 + 0.10 * hh)
                } else {
                    Color::white(0.08 + 0.10 * hh)
                };
                p.fill(draw_r, Corner::Capsule, bg_c);
                p.stroke(
                    draw_r,
                    Corner::Capsule,
                    1.0,
                    if is_liked {
                        PINK.fade(0.45)
                    } else {
                        Color::white(0.14)
                    },
                );
                p.icon(
                    draw_r.center(),
                    12.0 * s,
                    Icon::Heart,
                    if is_liked {
                        PINK
                    } else {
                        muted_color().lerp(text_color(), hh)
                    },
                );
                if hr.clicked() && track.is_some() {
                    do_like = true;
                }
            }

            let badge_w =
                (ui.ctx.measure(&counter_label, 10.5, Weight::Semibold).x + 15.0).max(38.0);
            let badge_r = rect(heart_r.right() + 7.0, hero_y + 39.0 * s, badge_w, 19.0 * s);
            {
                let mut p = ui.painter();
                p.fill(badge_r, Corner::Capsule, Color::white(0.09));
                p.stroke(badge_r, Corner::Capsule, 1.0, Color::white(0.13));
            }
            center(
                ui,
                badge_r,
                &counter_label,
                (10.0 * s).clamp(8.5, 11.5),
                Weight::Semibold,
                MUTED,
            );

            // Progress Bar
            let bar_y = screen.top() + (110.0 * s).round();
            let bar_hit = rect(screen.left() + pad, bar_y, inner_w, 16.0);
            let bar_track = Rect::from_center_size(bar_hit.center(), vec2(inner_w, 4.0));
            let bar_id = ui.make_id("mini-seek-bar");
            let bar_resp = ui.interact(bar_id, bar_hit, Sense::Drag);
            if bar_resp.hovered || bar_resp.held {
                ui.ctx.cursor = rust_glass::context::Cursor::Pointer;
            }
            if bar_resp.pressed || bar_resp.held {
                if let Some(pt) = ui.ctx.input.pointer {
                    self.scrubbing = true;
                    self.scrub_value =
                        ((pt.x - bar_track.left()) / bar_track.width().max(1.0)).clamp(0.0, 1.0);
                }
            } else if self.scrubbing {
                self.scrubbing = false;
                commit_seek = Some((self.scrub_value as f64 * duration_ms as f64) as u64);
            }

            let shown_frac = if self.scrubbing {
                self.scrub_value
            } else {
                progress_frac
            };
            {
                let mut p = ui.painter();
                let h_track = if bar_resp.hovered || self.scrubbing {
                    5.0
                } else {
                    3.6
                };
                let tr_r = Rect::from_center_size(bar_hit.center(), vec2(inner_w, h_track));
                p.fill(tr_r, Corner::Capsule, Color::white(0.16));
                let fill_w = (inner_w * shown_frac).max(0.0);
                if fill_w > 0.5 {
                    let fill_r = rect(tr_r.left(), tr_r.top(), fill_w, h_track);
                    p.gradient(
                        fill_r,
                        Corner::Capsule,
                        acc.lerp(Color::WHITE, 0.3),
                        Color::WHITE,
                        vec2(1., 0.),
                    );
                }
                let knob_x =
                    tr_r.left() + (inner_w * shown_frac).clamp(4.5, (inner_w - 4.5).max(4.5));
                let knob_sz = if self.scrubbing {
                    11.5
                } else if bar_resp.hovered {
                    10.5
                } else {
                    9.0
                };
                let knob =
                    Rect::from_center_size(vec2(knob_x, tr_r.center().y), Vec2::splat(knob_sz));
                p.shadow(knob, Corner::Capsule, 5., Color::black(0.42));
                p.fill(knob, Corner::Capsule, Color::WHITE);
                p.stroke(knob, Corner::Capsule, 1.0, acc.fade(0.75));
            }

            let elapsed_txt = format_elapsed(pos_ms);
            let remain_txt = format_remaining(pos_ms, duration_ms);
            text(
                ui,
                rect(screen.left() + pad, bar_y + 15.0, 48.0, 13.0),
                &elapsed_txt,
                10.0,
                Weight::Medium,
                MUTED,
            );
            let rem_w = ui.ctx.measure(&remain_txt, 10.0, Weight::Medium).x + 2.0;
            text(
                ui,
                rect(screen.right() - pad - rem_w, bar_y + 15.0, rem_w, 13.0),
                &remain_txt,
                10.0,
                Weight::Medium,
                MUTED,
            );

            // 5-Button Transport Dock
            let ctrl_cy = screen.top() + (164.0 * s).round();
            let cx = screen.center().x;
            let play_orb = Rect::from_center_size(vec2(cx, ctrl_cy), Vec2::splat(38.0 * s));
            let prev_r = Rect::from_center_size(vec2(cx - 50.0 * s, ctrl_cy), Vec2::splat(28.0 * s));
            let next_r = Rect::from_center_size(vec2(cx + 50.0 * s, ctrl_cy), Vec2::splat(28.0 * s));
            let shuf_r = Rect::from_center_size(vec2(cx - 96.0 * s, ctrl_cy), Vec2::splat(28.0 * s));
            let rep_r = Rect::from_center_size(vec2(cx + 96.0 * s, ctrl_cy), Vec2::splat(28.0 * s));

            if icon(ui, "mini-shuffle", shuf_r, Icon::Shuffle, tr("Shuffle"), shuffle) {
                do_shuffle = true;
            }
            if mini_icon_btn(ui, "mini-prev", prev_r, Icon::Backward, tr("Previous"), 15.5 * s) {
                do_prev = true;
            }
            if play(ui, "mini-play-orb", play_orb, playing, desk.audio.audio_loading) {
                do_toggle = true;
            }
            if mini_icon_btn(ui, "mini-next", next_r, Icon::Forward, tr("Next"), 15.5 * s) {
                do_next = true;
            }
            let rep_icon = if repeat == RepeatMode::Track {
                Icon::RepeatOne
            } else {
                Icon::Repeat
            };
            if icon(
                ui,
                "mini-repeat",
                rep_r,
                rep_icon,
                tr("Repeat"),
                repeat != RepeatMode::Off,
            ) {
                do_repeat = true;
            }

            // Hover-Reveal "Up next · N songs" Glass Pill
            let hover_h = (HOVER_H * s).round();
            if screen.height() >= hover_h - 12.0 {
                let q_pill = rect(screen.left() + pad, screen.top() + (198.0 * s).round(), inner_w, 33.0);
                let (qr, qh) = hit(ui, "mini-upnext-toggle", q_pill, tr("Up next"));
                let qd = press(ui, &qr);
                let q_draw = q_pill.shrink(qd * 1.0);
                {
                    let mut p = ui.painter();
                    p.gradient(
                        q_draw,
                        11.0,
                        Color::white(0.08 + 0.05 * qh),
                        Color::white(0.04 + 0.04 * qh),
                        vec2(0.2, 1.0),
                    );
                    p.stroke(
                        q_draw,
                        11.0,
                        1.0,
                        if self.queue_open {
                            acc.fade(0.45)
                        } else {
                            Color::white(0.13 + 0.08 * qh)
                        },
                    );
                    p.icon(
                        vec2(q_draw.left() + 16.0, q_draw.center().y),
                        14.0,
                        Icon::MusicQueue,
                        if self.queue_open { acc } else { muted_color() },
                    );
                    p.icon(
                        vec2(q_draw.right() - 16.0, q_draw.center().y),
                        13.0,
                        if self.queue_open {
                            Icon::ChevronUp
                        } else {
                            Icon::ChevronDown
                        },
                        muted_color().lerp(text_color(), qh),
                    );
                }
                let up_lbl = tr("Up next");
                let up_w = ui.ctx.measure(up_lbl, 11.5, Weight::Semibold).x + 2.0;
                text(
                    ui,
                    rect(q_draw.left() + 29.0, q_draw.top(), up_w, q_draw.height()),
                    up_lbl,
                    11.5,
                    Weight::Semibold,
                    WHITE,
                );
                let count_txt = if upcoming_count == 1 {
                    "·  1 song".to_owned()
                } else {
                    format!("·  {upcoming_count} songs")
                };
                text(
                    ui,
                    rect(
                        q_draw.left() + 34.0 + up_w,
                        q_draw.top(),
                        (q_draw.width() - up_w - 64.0).max(40.0),
                        q_draw.height(),
                    ),
                    &count_txt,
                    11.0,
                    Weight::Regular,
                    MUTED,
                );
                if qr.clicked() {
                    toggle_queue = true;
                }

                if self.queue_open && screen.height() >= hover_h + 24.0 {
                    let list_top = q_pill.bottom() + 6.0;
                    if upcoming.is_empty() {
                        center(
                            ui,
                            rect(screen.left() + pad, list_top, inner_w, 26.0),
                            tr("Queue is empty"),
                            11.5,
                            Weight::Medium,
                            MUTED,
                        );
                    } else {
                        for (idx, item) in upcoming.iter().take(MAX_QUEUE_ROWS).enumerate() {
                            let row_r = rect(
                                screen.left() + pad,
                                list_top + idx as f32 * QUEUE_ROW_H,
                                inner_w,
                                QUEUE_ROW_H - 4.0,
                            );
                            let (rr, rh) = hit(ui, ("mini-q-row", idx), row_r, &item.track.title);
                            if rh > 0.01 {
                                ui.painter().fill(row_r, 9.0, Color::white(0.09 * rh));
                            }
                            let thumb =
                                rect(row_r.left() + 5.0, row_r.center().y - 13.0, 26.0, 26.0);
                            desk.cover(ui, thumb, &item.track.art, false, Icon::Music);

                            let dur_txt = format_elapsed(item.track.duration_ms);
                            let dur_w = ui.ctx.measure(&dur_txt, 10.5, Weight::Regular).x + 6.0;
                            let tx = thumb.right() + 9.0;
                            let tw = (row_r.right() - tx - dur_w - 6.0).max(40.0);
                            text(
                                ui,
                                rect(tx, row_r.top() + 2.0, tw, 16.0),
                                item_title(&item.track.uri, &item.track.title),
                                12.0,
                                Weight::Semibold,
                                WHITE,
                            );
                            text(
                                ui,
                                rect(tx, row_r.top() + 18.0, tw, 14.0),
                                &item.track.artist_names,
                                10.5,
                                Weight::Regular,
                                MUTED,
                            );
                            text(
                                ui,
                                rect(
                                    row_r.right() - dur_w - 3.0,
                                    row_r.top(),
                                    dur_w,
                                    row_r.height(),
                                ),
                                &dur_txt,
                                10.5,
                                Weight::Regular,
                                MUTED,
                            );
                            if rr.clicked() {
                                play_queue_idx = Some(idx);
                            }
                        }
                    }
                }
            }

            if ui.ctx.input.pressed
                && !ui.ctx.any_active()
                && ui.ctx.input.pointer.is_some_and(|p| screen.contains(p))
            {
                want_drag = true;
            }
        });

        self.apply_interactions(
            ctx,
            desk,
            window,
            art,
            upcoming_count,
            do_toggle,
            do_prev,
            do_next,
            do_shuffle,
            do_repeat,
            do_like,
            track,
            play_queue_idx,
            commit_seek,
            toggle_queue,
            next_style,
            next_skin,
            next_size,
            want_drag,
        );

        action
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_interactions(
        &mut self,
        ctx: &mut Context,
        desk: &mut Desk,
        window: Option<&Window>,
        art: Option<&rustify_core::catalog::ImageSet>,
        upcoming_count: usize,
        do_toggle: bool,
        do_prev: bool,
        do_next: bool,
        do_shuffle: bool,
        do_repeat: bool,
        do_like: bool,
        track: Option<&rustify_core::catalog::Track>,
        play_queue_idx: Option<usize>,
        commit_seek: Option<u64>,
        toggle_queue: bool,
        next_style: bool,
        next_skin: bool,
        next_size: bool,
        want_drag: bool,
    ) {
        if do_toggle {
            desk.toggle();
        }
        if do_prev {
            desk.skip(-1);
        }
        if do_next {
            desk.skip(1);
        }
        if do_shuffle {
            desk.toggle_shuffle_active();
        }
        if do_repeat {
            let next_mode = match desk.audio.repeat {
                RepeatMode::Off => RepeatMode::Context,
                RepeatMode::Context => RepeatMode::Track,
                RepeatMode::Track => RepeatMode::Off,
            };
            desk.set_repeat_active(next_mode);
        }
        if do_like {
            if let Some(t) = track {
                desk.like(ctx, t);
            }
        }
        if let Some(idx) = play_queue_idx {
            desk.player.play_upcoming(idx);
        }
        if let Some(ms) = commit_seek {
            desk.seek_active(ms);
        }

        let mut resize_needed = false;
        if toggle_queue {
            self.queue_open = !self.queue_open;
            resize_needed = true;
            if !self.queue_open {
                desk.art.trim_for_mini(ctx, art);
                self.trim_at = Some(ctx.time + 0.35);
            }
        }
        if next_style {
            desk.extra.mini_widget.style = desk.extra.mini_widget.style.toggle();
            self.queue_open = false;
            desk.save();
            resize_needed = true;
        }
        if next_skin {
            desk.extra.mini_widget.skin = desk.extra.mini_widget.skin.next();
            desk.save();
            ctx.request_repaint();
        }
        if next_size {
            desk.extra.mini_widget.size = desk.extra.mini_widget.size.next();
            desk.save();
            resize_needed = true;
        }
        if resize_needed {
            let target = target_widget_size(
                &desk.extra.mini_widget,
                self.hovered,
                self.queue_open,
                upcoming_count,
            );
            self.last_target_size = target;
            if let Some(win) = window {
                win.set_min_inner_size(Some(LogicalSize::new(target.0, target.1)));
                let _ = win.request_inner_size(LogicalSize::new(target.0, target.1));
            }
            ctx.request_repaint();
        }
        if want_drag {
            if let Some(win) = window {
                let _ = win.drag_window();
            }
        }
    }
}

fn split_two_lines(s: &str, max_first: usize) -> (String, Option<String>) {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_first {
        return (s.to_owned(), None);
    }
    if let Some(sp) = s.char_indices().take_while(|(i, _)| *i <= max_first + 2).filter(|(_, c)| *c == ' ').last() {
        let first = s[..sp.0].trim().to_owned();
        let rest = s[sp.0..].trim().to_owned();
        if !first.is_empty() && !rest.is_empty() {
            return (first, Some(rest));
        }
    }
    (s.to_owned(), None)
}

fn wheel_icon_btn(
    ui: &mut Ui,
    key: &'static str,
    a: Rect,
    kind: Icon,
    label: &str,
    icon_size: f32,
    ink: Color,
) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let d = press(ui, &r);
    let draw_r = a.shrink(d * 1.4);
    let mut p = ui.painter();
    if h > 0.02 {
        p.fill(draw_r, Corner::Capsule, Color::white(0.10 * h));
    }
    p.icon(
        draw_r.center(),
        icon_size * (1.0 - d * 0.08),
        kind,
        ink.fade(0.84 + 0.16 * h),
    );
    r.clicked()
}

fn mini_icon_btn(
    ui: &mut Ui,
    key: &'static str,
    a: Rect,
    kind: Icon,
    label: &str,
    icon_size: f32,
) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let d = press(ui, &r);
    let draw_r = a.shrink(d * 1.6);
    let mut p = ui.painter();
    if h > 0.01 {
        p.fill(draw_r, Corner::Capsule, Color::white(0.13 * h));
    }
    p.icon(
        draw_r.center(),
        icon_size * (1.0 - d * 0.08),
        kind,
        text_color().fade(0.88 + 0.12 * h),
    );
    r.clicked()
}

fn mini_subtle_btn(ui: &mut Ui, key: &'static str, a: Rect, kind: Icon, label: &str) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let d = press(ui, &r);
    let draw_r = a.shrink(d * 1.1);
    let mut p = ui.painter();
    p.fill(draw_r, Corner::Capsule, Color::white(0.06 + 0.14 * h));
    p.icon(
        draw_r.center(),
        10.5,
        kind,
        muted_color().lerp(text_color(), h),
    );
    r.clicked()
}

fn mini_tiny_btn(ui: &mut Ui, key: &'static str, a: Rect, kind: Icon, label: &str) -> bool {
    let (r, h) = hit(ui, key, a, label);
    let d = press(ui, &r);
    let draw_r = a.shrink(d * 1.0);
    let mut p = ui.painter();
    if h > 0.02 {
        p.fill(draw_r, Corner::Capsule, Color::white(0.16 * h));
    }
    p.icon(
        draw_r.center(),
        10.5,
        kind,
        Color::white(0.80 + 0.20 * h),
    );
    r.clicked()
}

pub fn format_elapsed(ms: u64) -> String {
    let secs = ms / 1000;
    let m = secs / 60;
    let s = secs % 60;
    format!("{m}:{s:02}")
}

pub fn format_remaining(pos_ms: u64, duration_ms: u64) -> String {
    let rem_secs = duration_ms.saturating_sub(pos_ms) / 1000;
    let m = rem_secs / 60;
    let s = rem_secs % 60;
    format!("-{m}:{s:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_elapsed_and_negative_remaining_times() {
        assert_eq!(format_elapsed(30_000), "0:30");
        assert_eq!(format_remaining(30_000, 217_000), "-3:07");
        assert_eq!(format_remaining(250_000, 217_000), "-0:00");
    }

    #[test]
    fn ipod_size_scales_and_expands_queue_drawer() {
        let mut prefs = MiniWidgetPrefs::default();
        assert_eq!(prefs.style, MiniWidgetStyle::Ipod);
        assert_eq!(target_widget_size(&prefs, false, false, 5), (388.0, 166.0));
        assert_eq!(
            target_widget_size(&prefs, true, true, 3),
            (388.0, (166.0 + 3.0 * 36.0 + 18.0))
        );

        prefs.size = MiniWidgetSize::Small;
        let (sw, sh) = target_widget_size(&prefs, false, false, 0);
        assert!(sw < 388.0 && sh < 166.0);

        prefs.size = MiniWidgetSize::Large;
        let (lw, lh) = target_widget_size(&prefs, false, false, 0);
        assert!(lw > 388.0 && lh > 166.0);
    }

    #[test]
    fn glass_card_hover_reveals_up_next_and_collapses_after_grace() {
        let prefs = MiniWidgetPrefs {
            style: MiniWidgetStyle::GlassCard,
            ..Default::default()
        };
        let mut w = MiniWidget::default();
        assert_eq!(target_widget_size(&prefs, false, false, 10), (CARD_W, COMPACT_H));
        assert!(w.sync_hover(&prefs, true, 1.0, 10, None));
        assert!(w.hovered);
        assert_eq!(w.last_target_size, (CARD_W, HOVER_H));

        w.queue_open = true;
        assert!(w.sync_hover(&prefs, true, 1.05, 10, None));
        assert_eq!(w.last_target_size, (CARD_W, HOVER_H + 3.0 * QUEUE_ROW_H + 10.0));

        assert!(!w.sync_hover(&prefs, false, 1.15, 10, None));
        assert!(w.hovered);

        assert!(w.sync_hover(&prefs, false, 1.60, 10, None));
        assert!(!w.hovered);
        assert!(!w.queue_open);
        assert_eq!(w.last_target_size, (CARD_W, COMPACT_H));
    }
}
