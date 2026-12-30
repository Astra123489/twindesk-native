// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Visual language: dark/light palette, accent colours, system fonts, custom-painted controls.
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Rect, Response, RichText, Stroke, TextStyle, Ui};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub sidebar: Color32,
    pub card: Color32,
    pub card_hi: Color32,
    pub inset: Color32,
    pub border: Color32,
    pub border_hi: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub faint: Color32,
    /// The accent as readable text/links/focus rings (Aether's `--acc-text`).
    pub accent: Color32,
    /// The raw selected accent (Aether's `--accent`), used for the 20 % selection tint.
    pub accent_raw: Color32,
    pub accent_soft: Color32,
    /// The pastel fill of a primary button (Aether's `--acc`) and its ink.
    pub accent_fill: Color32,
    pub accent_ink: Color32,
    /// A switch that is on (Aether's `.switch:checked` fill) and the knob on it.
    pub switch_on: Color32,
    pub switch_knob: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

// ---------- OKLCH helpers (same colour model as Aether's `oklch(from var(--accent) …)`) ----------
fn srgb_to_lin(v: u8) -> f32 {
    let c = v as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn lin_to_srgb(v: f32) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn rgb_to_oklab(c: Color32) -> (f32, f32, f32) {
    let (r, g, b) = (srgb_to_lin(c.r()), srgb_to_lin(c.g()), srgb_to_lin(c.b()));
    let l = 0.412_221_47 * r + 0.536_332_54 * g + 0.051_445_995 * b;
    let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
    let s = 0.088_302_46 * r + 0.281_718_84 * g + 0.629_978_7 * b;
    let (l_, m_, s_) = (l.cbrt(), m.cbrt(), s.cbrt());
    (
        0.210_454_26 * l_ + 0.793_617_8 * m_ - 0.004_072_047 * s_,
        1.977_998_5 * l_ - 2.428_592_2 * m_ + 0.450_593_7 * s_,
        0.025_904_037 * l_ + 0.782_771_77 * m_ - 0.808_675_77 * s_,
    )
}

fn oklab_to_rgb(l: f32, a: f32, b: f32) -> Color32 {
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l, m, s) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_93 * s;
    let g = -1.268_438 * l + 2.609_757_4 * m - 0.341_319_4 * s;
    let b = -0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s;
    Color32::from_rgb(lin_to_srgb(r), lin_to_srgb(g), lin_to_srgb(b))
}

/// `oklch(from raw l min(c, c_max) h)`, optionally scaling chroma by `c_mul`.
pub fn accent_tone(raw: Color32, l: f32, c_max: f32, c_mul: f32) -> Color32 {
    let (_, a, b) = rgb_to_oklab(raw);
    let c = (a * a + b * b).sqrt();
    let h = b.atan2(a);
    let nc = (c * c_mul).min(c_max);
    oklab_to_rgb(l, nc * h.cos(), nc * h.sin())
}

/// Accent presets. Values are raw accents (like Electron's `--accent`); Aether derives the
/// readable text, pastel primary, switch fill and 20 % selection tint from them in OKLCH.
/// "purple" is the deep indigo the installed Electron build uses today (it renders as #8b7ff0).
pub fn accent_color(name: &str) -> Color32 {
    match name {
        "purple" => Color32::from_rgb(0x2e, 0x11, 0xa6),
        "pink" => Color32::from_rgb(0xff, 0x37, 0x5f),
        "orange" => Color32::from_rgb(0xff, 0x9f, 0x0a),
        "green" => Color32::from_rgb(0x30, 0xd1, 0x58),
        "teal" => Color32::from_rgb(0x00, 0xc7, 0xbe),
        _ => Color32::from_rgb(0x0a, 0x84, 0xff),
    }
}

pub fn accent_names() -> &'static [(&'static str, &'static str)] {
    &[("blue", "Blue"), ("purple", "Purple"), ("pink", "Pink"), ("orange", "Orange"), ("green", "Green"), ("teal", "Teal")]
}

impl Palette {
    pub fn new(dark: bool, accent: &str) -> Self {
        let raw = accent_color(accent);
        if dark {
            // Aether dark: #18181a content, #1c1c1f sidebar, cards = 80 % white + 20 % accent at 6.2 %
            // over the backdrop, 20 % raw-accent selection, pastel primary with #101114 ink.
            let bg = Color32::from_rgb(0x18, 0x18, 0x1a);
            let tint = lerp_color(Color32::WHITE, raw, 0.20);
            let card = lerp_color(bg, tint, 0.062);
            let accent_fill = accent_tone(raw, 0.80, 0.09, 1.0);
            let accent_ink = Color32::from_rgb(0x10, 0x11, 0x14);
            let switch_on = accent_tone(raw, 0.68, 0.14, 1.0);
            Self {
                dark,
                bg,
                sidebar: Color32::from_rgb(0x1c, 0x1c, 0x1f),
                card,
                card_hi: lerp_color(card, Color32::WHITE, 0.055),
                inset: lerp_color(bg, Color32::WHITE, 0.035),
                border: lerp_color(bg, Color32::WHITE, 0.085),
                border_hi: lerp_color(bg, Color32::WHITE, 0.16),
                text: Color32::from_rgb(0xf5, 0xf5, 0xf7),
                muted: Color32::from_rgb(0xa3, 0xa3, 0xa8),
                faint: Color32::from_rgb(0x77, 0x77, 0x7c),
                accent: accent_tone(raw, 0.84, 0.12, 1.0),
                accent_raw: raw,
                accent_soft: Color32::from_rgba_unmultiplied(raw.r(), raw.g(), raw.b(), 51),
                accent_fill,
                accent_ink,
                switch_on,
                switch_knob: Color32::WHITE,
                on_accent: accent_ink,
                good: Color32::from_rgb(0x32, 0xd7, 0x4b),
                warn: Color32::from_rgb(0xff, 0xb3, 0x40),
                bad: Color32::from_rgb(0xff, 0x45, 0x3a),
            }
        } else {
            // Aether light: frosted #f2f2f5 content, #e9e9ee sidebar, white 72 % cards, a tint of the
            // accent for the main button, deep accent text.
            let bg = Color32::from_rgb(0xf2, 0xf2, 0xf5);
            let accent_fill = lerp_color(Color32::WHITE, raw, 0.30);
            let accent_ink = accent_tone(raw, 0.38, 1.0, 1.0);
            let switch_on = accent_tone(raw, 0.79, 0.095, 1.0);
            Self {
                dark,
                bg,
                sidebar: Color32::from_rgb(0xe9, 0xe9, 0xee),
                card: Color32::from_rgb(0xfb, 0xfb, 0xfd),
                card_hi: Color32::from_rgb(0xf0, 0xf0, 0xf4),
                inset: Color32::from_rgb(0xeb, 0xeb, 0xef),
                border: Color32::from_rgb(0xdc, 0xdc, 0xe2),
                border_hi: Color32::from_rgb(0xc6, 0xc6, 0xce),
                text: Color32::from_rgb(0x1d, 0x1d, 0x1f),
                muted: Color32::from_rgb(0x6e, 0x6e, 0x73),
                faint: Color32::from_rgb(0xa1, 0xa1, 0xa6),
                accent: accent_tone(raw, 0.45, 0.16, 1.0),
                accent_raw: raw,
                accent_soft: Color32::from_rgba_unmultiplied(raw.r(), raw.g(), raw.b(), 46),
                accent_fill,
                accent_ink,
                switch_on,
                switch_knob: Color32::from_rgb(0x10, 0x11, 0x14),
                on_accent: accent_ink,
                good: Color32::from_rgb(0x30, 0xb9, 0x4d),
                warn: Color32::from_rgb(0xe8, 0xa1, 0x0c),
                bad: Color32::from_rgb(0xe5, 0x37, 0x3a),
            }
        }
    }
}

pub fn install_fonts(ctx: &egui::Context, lang: &str) {
    let mut fonts = FontDefinitions::default();
    let candidates: [(&str, &[&str], FontFamily); 3] = [
        ("segoe", &["C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"], FontFamily::Proportional),
        ("segoe_sym", &["C:\\Windows\\Fonts\\seguisym.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"], FontFamily::Proportional),
        ("consolas", &["C:\\Windows\\Fonts\\consola.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"], FontFamily::Monospace),
    ];
    let mut loaded = Vec::new();
    for (name, paths, family) in candidates.iter().take(3) {
        for p in *paths {
            if let Ok(bytes) = std::fs::read(p) {
                fonts.font_data.insert((*name).to_owned(), Arc::new(FontData::from_owned(bytes)));
                loaded.push(((*name).to_owned(), family.clone()));
                break;
            }
        }
    }
    for (name, family) in &loaded {
        fonts.families.entry(family.clone()).or_default().insert(0, name.clone());
    }
    // Script fallback fonts are only loaded when the UI language needs them (keeps idle RAM low).
    let script_fonts: &[(&str, &[&str])] = match lang {
        "zh" => &[("cjk_zh", &["C:////Windows////Fonts////msyh.ttc", "C:////Windows////Fonts////simsun.ttc", "C:////Windows////Fonts////simhei.ttf"])],
        "ja" => &[("cjk_ja", &["C:////Windows////Fonts////YuGothM.ttc", "C:////Windows////Fonts////meiryo.ttc", "C:////Windows////Fonts////msgothic.ttc"])],
        "ko" => &[("cjk_ko", &["C:////Windows////Fonts////malgun.ttf", "C:////Windows////Fonts////gulim.ttc"])],
        "hi" => &[("indic_hi", &["C:////Windows////Fonts////Nirmala.ttf", "C:////Windows////Fonts////mangal.ttf"])],
        _ => &[],
    };
    for (name, paths) in script_fonts {
        for p in *paths {
            if let Ok(bytes) = std::fs::read(p) {
                fonts.font_data.insert((*name).to_owned(), Arc::new(FontData::from_owned(bytes)));
                fonts.families.entry(FontFamily::Proportional).or_default().push((*name).to_owned());
                break;
            }
        }
    }
    // Symbol/emoji fallbacks from egui's bundled fonts remain at the end of each family.
    ctx.set_fonts(fonts);
}

/// Temp-data key: true when the accessibility option "larger buttons and hit targets" is on.
pub fn large_targets_key() -> egui::Id { egui::Id::new("tdn.large_targets") }

/// True when the user turned on larger buttons and hit targets.
pub fn large_targets(ui: &Ui) -> bool {
    ui.ctx().data(|d| d.get_temp::<bool>(large_targets_key()).unwrap_or(false))
}

pub fn apply_style(ctx: &egui::Context, p: &Palette, large: bool) {
    let mut visuals = if p.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    visuals.override_text_color = Some(p.text);
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.card;
    visuals.window_stroke = Stroke::new(1.0, p.border);
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.menu_corner_radius = CornerRadius::same(12);
    visuals.extreme_bg_color = lerp_color(p.bg, p.text, 0.09);
    visuals.faint_bg_color = p.card_hi;
    visuals.hyperlink_color = p.accent;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(p.accent_raw.r(), p.accent_raw.g(), p.accent_raw.b(), 90);
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    // Aether fields: a flat 9 % text fill, no border, 10 px radius; hover/press lift the fill.
    let fill = lerp_color(p.bg, p.text, 0.09);
    let fill_hi = lerp_color(p.bg, p.text, 0.14);
    let fill_on = lerp_color(p.bg, p.text, 0.18);
    let r = CornerRadius::same(10);
    visuals.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: Color32::TRANSPARENT, weak_bg_fill: Color32::TRANSPARENT, bg_stroke: Stroke::NONE,
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: fill, weak_bg_fill: fill, bg_stroke: Stroke::NONE,
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: fill_hi, weak_bg_fill: fill_hi, bg_stroke: Stroke::NONE,
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.active = egui::style::WidgetVisuals {
        bg_fill: fill_on, weak_bg_fill: fill_on, bg_stroke: Stroke::NONE,
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.open = visuals.widgets.active;
    ctx.set_theme(if p.dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
    ctx.set_visuals(visuals);
    ctx.data_mut(|d| d.insert_temp(large_targets_key(), large));
    ctx.all_styles_mut(|style| {
        // Electron's type scale: 13 px body/controls, 12 px small, 22–24 px page titles, 12 px mono.
        style.spacing.item_spacing = egui::vec2(8.0, if large { 10.0 } else { 8.0 });
        style.spacing.button_padding = if large { egui::vec2(14.0, 8.0) } else { egui::vec2(14.0, 5.0) };
        style.spacing.interact_size.y = if large { 38.0 } else { 28.0 };
        style.spacing.icon_width_inner = if large { 12.0 } else { 10.0 };
        style.spacing.scroll.bar_width = 6.0;
        style.text_styles.insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace));
    });
}

#[allow(dead_code)]
pub fn text(size: f32, color: Color32) -> RichText {
    RichText::new("").size(size).color(color)
}

pub fn strong(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color).strong()
}

/// Aether card: 20 px radius, no border, accent-tinted 6.2 % surface over the backdrop.
pub fn card_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(20))
        .inner_margin(Margin::same(16))
}

#[allow(dead_code)]
pub fn inset_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.inset)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
}

pub fn section_title(ui: &mut Ui, p: &Palette, title: &str, sub: Option<&str>) {
    ui.add_space(1.0);
    ui.label(strong(title, 14.0, p.text));
    if let Some(s) = sub {
        if !s.is_empty() {
            ui.label(RichText::new(s).size(12.0).color(p.muted));
        }
    }
    ui.add_space(1.0);
}

/// Pill-shaped button. Aether: 28 px pill, 6×14 padding, secondary = 9 % text fill,
/// primary = pastel accent fill with #101114 ink (deep accent tint + dark ink in light).
pub fn button(ui: &mut Ui, p: &Palette, label: &str, primary: bool, danger: bool) -> Response {
    let large = large_targets(ui);
    let (fill, txt) = if primary {
        if danger { (p.bad, Color32::WHITE) } else { (p.accent_fill, p.accent_ink) }
    } else if danger {
        (p.card_hi, p.bad)
    } else {
        (p.card_hi, p.text)
    };
    let h = if large { 36.0 } else { 28.0 };
    let btn = egui::Button::new(RichText::new(label).size(if large { 13.5 } else { 13.0 }).color(txt))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255))
        .min_size(egui::vec2(0.0, h));
    let resp = ui.add(btn);
    if resp.hovered() {
        let hover = if primary {
            if p.dark { Color32::from_rgba_unmultiplied(p.bg.r(), p.bg.g(), p.bg.b(), 31) }
            else { Color32::from_rgba_unmultiplied(p.accent_raw.r(), p.accent_raw.g(), p.accent_raw.b(), 24) }
        } else if p.dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 24)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 90)
        };
        ui.painter().rect_filled(resp.rect, CornerRadius::same(255), hover);
    }
    // Keyboard focus ring: custom fills hide egui's own focus style, so draw an accent ring instead.
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(2.0), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Primary pill that can be disabled (Aether `.btn.primary:disabled`: 45 % opacity). Same fill/ink
/// as `button(primary = true)`, with the same hover overlay.
pub fn primary_enabled(ui: &mut Ui, p: &Palette, label: &str, enabled: bool, min_w: f32, min_h: f32) -> Response {
    let (fill, txt) = if enabled { (p.accent_fill, p.accent_ink) } else { (p.card_hi, p.faint) };
    let btn = egui::Button::new(RichText::new(label).size(13.0).color(txt))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255))
        .min_size(egui::vec2(min_w, min_h.max(28.0)));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() {
        let hover = if p.dark { Color32::from_rgba_unmultiplied(p.bg.r(), p.bg.g(), p.bg.b(), 31) }
            else { Color32::from_rgba_unmultiplied(p.accent_raw.r(), p.accent_raw.g(), p.accent_raw.b(), 24) };
        ui.painter().rect_filled(resp.rect, CornerRadius::same(255), hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(2.0), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Filter chip (Aether pill): selected = pastel accent fill + dark ink, unselected = 9 % fill.
pub fn chip_enabled(ui: &mut Ui, p: &Palette, label: &str, selected: bool, enabled: bool) -> Response {
    let (fill, txt) = if !enabled {
        (p.card_hi, p.faint)
    } else if selected {
        (p.accent_fill, p.accent_ink)
    } else {
        (p.card_hi, p.text)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.0).color(txt))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255))
        .min_size(egui::vec2(0.0, 28.0));
    let resp = ui.add_enabled(enabled, btn);
    if enabled && resp.hovered() && !selected {
        ui.painter().rect_filled(resp.rect, CornerRadius::same(255), Color32::from_rgba_unmultiplied(255, 255, 255, if p.dark { 24 } else { 90 }));
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(2.0), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Aether segmented control (`.seg`): a round track filled with text at 9 %, the chosen option a
/// lighter pill at 16 %, 3 px padding, 2 px gap, 12 px side padding. Returns the clicked value.
pub fn segmented(ui: &mut Ui, p: &Palette, options: &[(&str, &str)], selected: &str) -> Option<String> {
    let font = FontId::new(13.0, FontFamily::Proportional);
    let widths: Vec<f32> = options.iter().map(|(_, label)| {
        ui.painter().layout_no_wrap((*label).to_string(), font.clone(), p.text).size().x + 24.0
    }).collect();
    let total: f32 = widths.iter().sum::<f32>() + 2.0 * (options.len().saturating_sub(1)) as f32 + 6.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(total, 32.0), egui::Sense::hover());
    let track = lerp_color(p.bg, p.text, 0.09);
    let on = lerp_color(p.bg, p.text, 0.16);
    ui.painter().rect_filled(rect, CornerRadius::same(255), track);
    let mut x = rect.left() + 3.0;
    let mut clicked = None;
    for (i, (value, label)) in options.iter().enumerate() {
        let r = Rect::from_min_size(egui::pos2(x, rect.top() + 3.0), egui::vec2(widths[i], 26.0));
        let resp = ui.interact(r, ui.id().with(("seg", value)), egui::Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let is_on = *value == selected;
        if is_on {
            ui.painter().rect_filled(r, CornerRadius::same(255), on);
        } else if resp.hovered() {
            ui.painter().rect_filled(r, CornerRadius::same(255), lerp_color(track, on, 0.5));
        }
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, *label, font.clone(), p.text);
        if resp.has_focus() {
            ui.painter().rect_stroke(r.expand(1.5), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
        }
        if resp.clicked() && !is_on {
            clicked = Some((*value).to_string());
        }
        x += widths[i] + 2.0;
    }
    clicked
}

/// Aether choice chip: pill, 28 px high, 12 px side padding. Selected = pastel accent fill with dark
/// ink; unselected = 9 % text fill. Used for language choices and filter chips.
pub fn pill_chip(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let (fill, txt) = if selected { (p.accent_fill, p.accent_ink) } else { (p.card_hi, p.text) };
    let btn = egui::Button::new(RichText::new(label).size(12.5).color(txt))
        .fill(fill)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255))
        .min_size(egui::vec2(0.0, 28.0));
    let resp = ui.add(btn);
    if resp.hovered() && !selected {
        ui.painter().rect_filled(resp.rect, CornerRadius::same(255), Color32::from_rgba_unmultiplied(255, 255, 255, if p.dark { 24 } else { 90 }));
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(2.0), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Aether text button (`.btn.link`): accent words, no fill; hover adds a soft pill fill.
pub fn link_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    let btn = egui::Button::new(RichText::new(label).size(12.5).color(p.accent))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255));
    let resp = ui.add(btn);
    if resp.hovered() {
        ui.painter().rect_filled(resp.rect, CornerRadius::same(255), if p.dark { Color32::from_rgba_unmultiplied(255, 255, 255, 20) } else { Color32::from_rgba_unmultiplied(0, 0, 0, 10) });
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(1.5), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

pub fn small_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    let large = large_targets(ui);
    let btn = egui::Button::new(RichText::new(label).size(if large { 13.0 } else { 12.0 }).color(p.text))
        .fill(p.card_hi)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(255))
        .min_size(egui::vec2(0.0, if large { 32.0 } else { 26.0 }));
    let resp = ui.add(btn);
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(1.5), CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Custom pill toggle, 38 × 22 like Electron's `.switch`. Returns true if clicked.
pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool, enabled: bool) -> bool {
    let large = large_targets(ui);
    let desired = if large { egui::vec2(48.0, 28.0) } else { egui::vec2(38.0, 22.0) };
    let (rect, mut resp) = ui.allocate_exact_size(desired, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.12);
    let off = if p.dark { Color32::from_rgb(0x44, 0x44, 0x4a) } else { Color32::from_rgb(0xc8, 0xc8, 0xce) };
    let on_col = if enabled { p.switch_on } else { p.switch_on.gamma_multiply(0.45) };
    let bg = if enabled { lerp_color(off, on_col, t) } else { off.gamma_multiply(0.6) };
    let radius: u8 = if large { 14 } else { 11 };
    ui.painter().rect_filled(rect, CornerRadius::same(radius), bg);
    let r = if large { 10.5 } else { 8.0 };
    let pad = if large { 3.5 } else { 3.0 };
    let cx = egui::lerp((rect.left() + r + pad)..=(rect.right() - r - pad), t);
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y + 0.5), r + 0.5, Color32::from_rgba_unmultiplied(0, 0, 0, 36));
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y), r, p.switch_knob);
    // Focus ring for keyboard users (Tab to the switch, Space/Enter flips it).
    if resp.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), CornerRadius::same(radius + 2), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    if resp.clicked() && enabled {
        *on = !*on;
        return true;
    }
    false
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

pub fn badge(ui: &mut Ui, p: &Palette, label: &str, color: Color32) {
    let galley = ui.painter().layout_no_wrap(label.to_string(), FontId::new(11.0, FontFamily::Proportional), color);
    let size = egui::vec2(galley.size().x + 16.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), if p.dark { 38 } else { 30 });
    ui.painter().rect_filled(rect, CornerRadius::same(255), bg);
    ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, color);
}

/// In-page section link (Aether `.sec-link`): 32 px pill, 12 px inset; the active section is a
/// 24 % accent tint with accent words, hover is a 9 % text fill.
pub fn section_link(ui: &mut Ui, p: &Palette, label: &str, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if selected {
        let a = Color32::from_rgba_unmultiplied(p.accent_raw.r(), p.accent_raw.g(), p.accent_raw.b(), 61);
        ui.painter().rect_filled(rect, CornerRadius::same(255), a);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(255), lerp_color(p.bg, p.text, 0.09));
    }
    ui.painter().text(egui::pos2(rect.left() + 12.0, rect.center().y), egui::Align2::LEFT_CENTER, label, FontId::new(13.0, FontFamily::Proportional), if selected { p.accent } else { p.text });
    if resp.has_focus() {
        ui.painter().rect_stroke(rect, CornerRadius::same(255), Stroke::new(2.0, p.accent), egui::StrokeKind::Inside);
    }
    resp
}

/// Electron-style centred empty state: 60 px accent-tinted round with a glyph, 16 px title,
/// 13 px muted body and an optional primary pill. Returns true when the action was clicked.
pub fn empty_state(ui: &mut Ui, p: &Palette, glyph: &str, title: &str, body: &str, action: Option<&str>) -> bool {
    let mut clicked = false;
    ui.add_space(34.0);
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(60.0, 60.0), egui::Sense::hover());
        ui.painter().circle_filled(r.center(), 30.0, Color32::from_rgba_unmultiplied(p.accent_raw.r(), p.accent_raw.g(), p.accent_raw.b(), 34));
        ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, glyph, FontId::new(25.0, FontFamily::Proportional), p.accent);
        ui.add_space(10.0);
        ui.label(strong(title, 16.0, p.text));
        if !body.is_empty() {
            ui.add(egui::Label::new(RichText::new(body).size(13.0).color(p.muted)).wrap());
        }
        if let Some(label) = action {
            ui.add_space(10.0);
            if button(ui, p, label, true, false).clicked() {
                clicked = true;
            }
        }
    });
    ui.add_space(34.0);
    clicked
}

/// Aether note: a neutral card with a coloured round sign and the text beside it (not a tinted strip).
pub fn note(ui: &mut Ui, p: &Palette, color: Color32, title: &str, body: &str) {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (r, _) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 17.0, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 42));
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "!", FontId::new(16.0, FontFamily::Proportional), color);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    if !title.is_empty() {
                        ui.add(egui::Label::new(strong(title, 13.0, p.text)).wrap());
                    }
                    if !body.is_empty() {
                        ui.add(egui::Label::new(RichText::new(body).size(12.5).color(p.muted)).wrap());
                    }
                });
            });
        });
}

pub fn progress_bar(ui: &mut Ui, p: &Palette, frac: f32, width: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 5.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), p.inset);
    let w = (width * frac.clamp(0.0, 1.0)).max(0.0);
    if w > 0.5 {
        let r = egui::Rect::from_min_size(rect.min, egui::vec2(w, 5.0));
        ui.painter().rect_filled(r, CornerRadius::same(3), color);
    }
}

pub fn hline(ui: &mut Ui, p: &Palette) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, p.border);
}

pub fn kv(ui: &mut Ui, p: &Palette, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(13.0).color(p.muted));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).size(13.0).color(p.text));
        });
    });
}
