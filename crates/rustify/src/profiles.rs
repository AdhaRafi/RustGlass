use crate::{
    blackhole_stage::{StageLayout, StageStylePrefs},
    i18n::tr,
    mini_widget::{MiniWidgetPrefs, MiniWidgetSize, MiniWidgetSkin, MiniWidgetStyle},
    model::{Extras, EQ_PRESETS},
    theme_studio::{ThemePrefs, ThemePreset},
    ui_kit::*,
};
use rust_glass::prelude::*;
use rustify_player::EQ_BANDS;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserProfile {
    pub id: String,
    pub name: String,
    pub badge_hex: u32,
    pub theme: ThemePrefs,
    pub mini_widget: MiniWidgetPrefs,
    pub mini_on_minimize: bool,
    pub stage_style: StageStylePrefs,
    pub eq_enabled: bool,
    pub eq_pro: bool,
    pub eq_preset: usize,
    pub eq_gains: [f32; EQ_BANDS],
    pub eq_detail: [f32; 6],
    pub eq_effect: u8,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            id: "default".into(),
            name: "Default".into(),
            badge_hex: 0xc0adff,
            theme: ThemePrefs::default(),
            mini_widget: MiniWidgetPrefs::default(),
            mini_on_minimize: true,
            stage_style: StageStylePrefs::default(),
            eq_enabled: false,
            eq_pro: false,
            eq_preset: 0,
            eq_gains: [0.0; EQ_BANDS],
            eq_detail: [0.0; 6],
            eq_effect: 0,
        }
    }
}

impl UserProfile {
    pub fn capture(id: String, name: String, extra: &Extras) -> Self {
        Self {
            id,
            name,
            badge_hex: extra.theme.resolve_accent().to_hex(),
            theme: extra.theme.clone(),
            mini_widget: extra.mini_widget.clone(),
            mini_on_minimize: extra.mini_on_minimize,
            stage_style: extra.stage_style.clone(),
            eq_enabled: extra.eq_enabled,
            eq_pro: extra.eq_pro,
            eq_preset: extra.eq_preset,
            eq_gains: extra.eq_gains,
            eq_detail: extra.eq_detail,
            eq_effect: extra.eq_effect,
        }
    }

    pub fn apply_to(&self, extra: &mut Extras) {
        extra.theme = self.theme.clone();
        extra.mini_widget = self.mini_widget.clone();
        extra.mini_on_minimize = self.mini_on_minimize;
        extra.stage_style = self.stage_style.clone();
        extra.eq_enabled = self.eq_enabled;
        extra.eq_pro = self.eq_pro;
        extra.eq_preset = self.eq_preset;
        extra.eq_gains = self.eq_gains;
        extra.eq_detail = self.eq_detail;
        extra.eq_effect = self.eq_effect;
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileStore {
    pub active_id: String,
    pub profiles: Vec<UserProfile>,
}

impl ProfileStore {
    pub fn ensure_defaults(extra: &mut Extras) {
        if !extra.profiles.profiles.is_empty() {
            if !extra
                .profiles
                .profiles
                .iter()
                .any(|p| p.id == extra.profiles.active_id)
            {
                extra.profiles.active_id = extra.profiles.profiles[0].id.clone();
            }
            return;
        }

        let default_p = UserProfile::capture("default".into(), "Default".into(), extra);

        let mut ipod_theme = ThemePrefs::default();
        ipod_theme.select_preset(ThemePreset::Arctic);
        let ipod_p = UserProfile {
            id: "ipod-classic".into(),
            name: "iPod Focus".into(),
            badge_hex: 0x93c5fd,
            theme: ipod_theme,
            mini_widget: MiniWidgetPrefs {
                style: MiniWidgetStyle::Ipod,
                skin: MiniWidgetSkin::SpaceGray,
                size: MiniWidgetSize::Small,
            },
            mini_on_minimize: true,
            stage_style: StageStylePrefs {
                enabled: true,
                layout: StageLayout::Standard,
                ..Default::default()
            },
            eq_enabled: false,
            eq_pro: false,
            eq_preset: 0,
            eq_gains: [0.0; EQ_BANDS],
            eq_detail: [0.0; 6],
            eq_effect: 0,
        };

        let mut oled_theme = ThemePrefs::default();
        oled_theme.select_preset(ThemePreset::Obsidian);
        let deep_idx = EQ_PRESETS
            .iter()
            .position(|(n, _)| *n == "Deep")
            .unwrap_or(0);
        let oled_p = UserProfile {
            id: "midnight-oled".into(),
            name: "Midnight OLED".into(),
            badge_hex: 0xe2e8f0,
            theme: oled_theme,
            mini_widget: MiniWidgetPrefs {
                style: MiniWidgetStyle::Ipod,
                skin: MiniWidgetSkin::Midnight,
                size: MiniWidgetSize::Medium,
            },
            mini_on_minimize: true,
            stage_style: StageStylePrefs {
                enabled: true,
                layout: StageLayout::LyricFocus,
                ..Default::default()
            },
            eq_enabled: true,
            eq_pro: false,
            eq_preset: deep_idx,
            eq_gains: EQ_PRESETS[deep_idx].1,
            eq_detail: [0.0; 6],
            eq_effect: 0,
        };

        let mut bass_theme = ThemePrefs::default();
        bass_theme.select_preset(ThemePreset::Crimson);
        let bass_idx = EQ_PRESETS
            .iter()
            .position(|(n, _)| *n == "Bass Booster")
            .unwrap_or(0);
        let bass_p = UserProfile {
            id: "bass-neon".into(),
            name: "Bass Neon".into(),
            badge_hex: 0xff4d6d,
            theme: bass_theme,
            mini_widget: MiniWidgetPrefs {
                style: MiniWidgetStyle::Ipod,
                skin: MiniWidgetSkin::Crimson,
                size: MiniWidgetSize::Medium,
            },
            mini_on_minimize: true,
            stage_style: StageStylePrefs {
                enabled: true,
                layout: StageLayout::Standard,
                ..Default::default()
            },
            eq_enabled: true,
            eq_pro: false,
            eq_preset: bass_idx,
            eq_gains: EQ_PRESETS[bass_idx].1,
            eq_detail: [0.0; 6],
            eq_effect: 0,
        };

        extra.profiles.active_id = default_p.id.clone();
        extra.profiles.profiles = vec![default_p, ipod_p, oled_p, bass_p];
    }

    pub fn active(&self) -> Option<&UserProfile> {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_id)
            .or_else(|| self.profiles.first())
    }

    pub fn active_name(&self) -> &str {
        self.active().map(|p| p.name.as_str()).unwrap_or("Default")
    }

    pub fn active_badge(&self) -> Color {
        self.active()
            .map(|p| Color::hex(p.badge_hex))
            .unwrap_or_else(accent_color)
    }
}

pub fn sync_active_profile(extra: &mut Extras) {
    ProfileStore::ensure_defaults(extra);
    let active_id = extra.profiles.active_id.clone();
    if let Some(idx) = extra
        .profiles
        .profiles
        .iter()
        .position(|p| p.id == active_id)
    {
        let name = extra.profiles.profiles[idx].name.clone();
        extra.profiles.profiles[idx] = UserProfile::capture(active_id, name, extra);
    }
}

pub fn switch_profile(extra: &mut Extras, target_id: &str) -> bool {
    ProfileStore::ensure_defaults(extra);
    if extra.profiles.active_id == target_id {
        return false;
    }
    sync_active_profile(extra);
    let Some(target) = extra
        .profiles
        .profiles
        .iter()
        .find(|p| p.id == target_id)
        .cloned()
    else {
        return false;
    };
    extra.profiles.active_id = target.id.clone();
    target.apply_to(extra);
    true
}

pub fn create_profile(extra: &mut Extras, raw_name: &str) -> Option<String> {
    ProfileStore::ensure_defaults(extra);
    let trimmed = raw_name.trim();
    if trimmed.is_empty() {
        return None;
    }
    sync_active_profile(extra);
    let base: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let base = base.trim_matches('-').to_owned();
    let mut id = if base.is_empty() {
        "profile".to_owned()
    } else {
        base
    };
    let mut n = 2usize;
    while extra.profiles.profiles.iter().any(|p| p.id == id) {
        id = format!("{id}-{n}");
        n += 1;
    }
    let prof = UserProfile::capture(id.clone(), trimmed.chars().take(28).collect(), extra);
    extra.profiles.active_id = id.clone();
    extra.profiles.profiles.push(prof);
    Some(id)
}

pub fn delete_profile(extra: &mut Extras, target_id: &str) -> bool {
    ProfileStore::ensure_defaults(extra);
    if extra.profiles.profiles.len() <= 1 {
        return false;
    }
    let before = extra.profiles.profiles.len();
    extra.profiles.profiles.retain(|p| p.id != target_id);
    if extra.profiles.profiles.len() == before {
        return false;
    }
    if extra.profiles.active_id == target_id {
        let next = extra.profiles.profiles[0].clone();
        extra.profiles.active_id = next.id.clone();
        next.apply_to(extra);
    }
    true
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProfileCardAction {
    pub switched: bool,
    pub saved: bool,
    pub editing: bool,
}

pub fn draw_profiles_card(
    ui: &mut Ui,
    extra: &mut Extras,
    draft_name: &mut String,
) -> ProfileCardAction {
    ProfileStore::ensure_defaults(extra);
    let mut act = ProfileCardAction::default();
    let profiles_snap: Vec<(String, String, u32, String)> = extra
        .profiles
        .profiles
        .iter()
        .map(|p| {
            let sub_lbl = format!(
                "{} · {}",
                p.mini_widget.style.label(),
                p.mini_widget.skin.label()
            );
            (p.id.clone(), p.name.clone(), p.badge_hex, sub_lbl)
        })
        .collect();
    let active_id = extra.profiles.active_id.clone();
    let can_delete = profiles_snap.len() > 1;

    let avail_w = ui.available_width();
    let cols: usize = if avail_w >= 540. { 2 } else { 1 };
    let rows = profiles_snap.len().div_ceil(cols);
    let cell_h = 54.;
    let gap = 10.;
    let grid_h = rows as f32 * cell_h + (rows.saturating_sub(1)) as f32 * gap;
    let card_h = 18. + 42. + 12. + grid_h + 16. + 38. + 18.;

    let card = row(ui, card_h);
    surface(ui, card, 22., 0.12);

    let pad = 18.;
    let inner_w = (card.width() - pad * 2.).max(140.);
    let mut y = pad;

    text(
        ui,
        sub(card, pad, y, inner_w, 22.),
        tr("Profiles"),
        18.,
        Weight::Bold,
        WHITE,
    );
    text(
        ui,
        sub(card, pad, y + 22., inner_w, 19.),
        tr("Switch Theme, Mini Widget, Stage & Equalizer setups in one click."),
        13.,
        Weight::Regular,
        MUTED,
    );
    y += 42. + 12.;

    let mut want_switch: Option<String> = None;
    let mut want_delete: Option<String> = None;

    let col_w = (inner_w - gap * (cols as f32 - 1.)) / cols as f32;
    for (idx, (id, name, hex, sub_lbl)) in profiles_snap.iter().enumerate() {
        let col = idx % cols;
        let row_i = idx / cols;
        let cell = sub(
            card,
            pad + col as f32 * (col_w + gap),
            y + row_i as f32 * (cell_h + gap),
            col_w,
            cell_h,
        );
        let is_active = *id == active_id;
        let del_r = rect(cell.right() - 32., cell.center().y - 12., 24., 24.);
        let main_r = if can_delete && !is_active {
            rect(cell.left(), cell.top(), cell.width() - 34., cell.height())
        } else {
            cell
        };
        let (r, hv) = hit(ui, ("prof-item", idx), main_r, name);
        let d = press(ui, &r);
        let box_r = cell.shrink(d * 1.2);
        let badge = Color::hex(*hex);
        {
            let mut p = ui.painter();
            p.fill(
                box_r,
                15.,
                if is_active {
                    badge.fade(0.18)
                } else {
                    Color::white(0.06 + hv * 0.06)
                },
            );
            p.stroke(
                box_r,
                15.,
                if is_active { 1.5 } else { 1.0 },
                if is_active {
                    badge.fade(0.85)
                } else {
                    Color::white(0.13 + hv * 0.12)
                },
            );
            let dot = Rect::from_center_size(
                vec2(box_r.left() + 22., box_r.center().y),
                Vec2::splat(16.),
            );
            p.fill(dot, Corner::Capsule, badge);
            if is_active {
                p.icon(dot.center(), 10., Icon::Check, Color::hex(0x0b0c12));
            }
        }
        let tx = box_r.left() + 40.;
        let tw = (box_r.width() - if can_delete && !is_active { 76. } else { 48. }).max(40.);
        text(
            ui,
            rect(tx, box_r.top() + 8., tw, 20.),
            name,
            14.,
            Weight::Semibold,
            WHITE,
        );
        text(
            ui,
            rect(tx, box_r.top() + 28., tw, 16.),
            sub_lbl,
            11.5,
            Weight::Regular,
            MUTED,
        );

        if r.clicked() && !is_active {
            want_switch = Some(id.clone());
        }

        if can_delete && !is_active {
            let (dr, dh) = hit(ui, ("prof-del", idx), del_r, tr("Delete profile"));
            if dh > 0.02 {
                ui.painter()
                    .fill(del_r, Corner::Capsule, PINK.fade(0.18 * dh));
            }
            ui.painter()
                .icon(del_r.center(), 13., Icon::Trash, MUTED.lerp(PINK, dh));
            if dr.clicked() {
                want_delete = Some(id.clone());
            }
        }
    }
    y += grid_h + 16.;

    // Create new profile row
    let create_row = sub(card, pad, y, inner_w, 38.);
    let btn_w = 132.;
    let edit_w = (inner_w - btn_w - 10.).max(100.);
    let te = ui.in_rect("prof-new-name", sub(create_row, 0., 0., edit_w, 38.), |ui| {
        ui.add(
            TextEdit::new(draft_name)
                .hint(tr("New profile name (e.g. Study, Gaming)"))
                .width(edit_w),
        )
    });
    act.editing = te.focused;
    let submit = te.focused && ui.ctx.input.take_key(rust_glass::input::Key::Enter);
    if (pill(
        ui,
        "prof-create-btn",
        sub(create_row, edit_w + 10., 0., btn_w, 38.),
        tr("Save profile"),
        Some(Icon::Plus),
        !draft_name.trim().is_empty(),
    ) || submit)
        && !draft_name.trim().is_empty()
    {
        if create_profile(extra, draft_name).is_some() {
            draft_name.clear();
            act.saved = true;
            ui.ctx.toast(Some(Icon::Check), tr("Profile saved"));
        }
    }

    if let Some(id) = want_switch {
        if switch_profile(extra, &id) {
            act.switched = true;
            act.saved = true;
        }
    }
    if let Some(id) = want_delete {
        if delete_profile(extra, &id) {
            act.saved = true;
            ui.ctx.toast(Some(Icon::Check), tr("Profile deleted"));
        }
    }

    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_switches_creates_and_deletes_profiles() {
        let mut extra = Extras::default();
        ProfileStore::ensure_defaults(&mut extra);
        assert_eq!(extra.profiles.profiles.len(), 4);
        assert_eq!(extra.profiles.active_id, "default");

        // Customize current default profile before switching
        extra.mini_widget.skin = MiniWidgetSkin::Silver;
        assert!(switch_profile(&mut extra, "midnight-oled"));
        assert_eq!(extra.profiles.active_id, "midnight-oled");
        assert_eq!(extra.mini_widget.skin, MiniWidgetSkin::Midnight);
        assert!(extra.eq_enabled);

        // Switching back preserves our earlier Silver edit on default!
        assert!(switch_profile(&mut extra, "default"));
        assert_eq!(extra.mini_widget.skin, MiniWidgetSkin::Silver);

        // Create a custom profile
        let new_id = create_profile(&mut extra, "Late Night Coding").unwrap();
        assert_eq!(extra.profiles.active_id, new_id);
        assert_eq!(extra.profiles.profiles.len(), 5);

        // Delete it falls back to first profile cleanly
        assert!(delete_profile(&mut extra, &new_id));
        assert_eq!(extra.profiles.profiles.len(), 4);
        assert_eq!(extra.profiles.active_id, "default");
    }
}
