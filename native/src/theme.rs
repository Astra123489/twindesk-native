// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Visual language: dark/light palette, accent colours, system fonts, custom-painted controls.
use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Response, RichText, Stroke, TextStyle, Ui};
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
    pub accent: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub bad: Color32,
}

pub fn accent_color(name: &str) -> Color32 {
    match name {
        "purple" => Color32::from_rgb(0xa8, 0x55, 0xf7),
        "pink" => Color32::from_rgb(0xff, 0x37, 0x5f),
        "orange" => Color32::from_rgb(0xff, 0x9f, 0x0a),
        "green" => Color32::from_rgb(0x30, 0xd1, 0x58),
        "teal" => Color32::from_rgb(0x30, 0xd5, 0xc8),
        _ => Color32::from_rgb(0x0a, 0x84, 0xff),
    }
}

pub fn accent_names() -> &'static [(&'static str, &'static str)] {
    &[("blue", "Blue"), ("purple", "Purple"), ("pink", "Pink"), ("orange", "Orange"), ("green", "Green"), ("teal", "Teal")]
}

impl Palette {
    pub fn new(dark: bool, accent: &str) -> Self {
        let accent = accent_color(accent);
        if dark {
            Self {
                dark,
                bg: Color32::from_rgb(0x0c, 0x11, 0x18),
                sidebar: Color32::from_rgb(0x09, 0x0d, 0x13),
                card: Color32::from_rgb(0x14, 0x1b, 0x26),
                card_hi: Color32::from_rgb(0x1a, 0x22, 0x30),
                inset: Color32::from_rgb(0x0f, 0x15, 0x1e),
                border: Color32::from_rgb(0x23, 0x2d, 0x3d),
                border_hi: Color32::from_rgb(0x33, 0x40, 0x55),
                text: Color32::from_rgb(0xe9, 0xee, 0xf6),
                muted: Color32::from_rgb(0x8d, 0x9a, 0xae),
                faint: Color32::from_rgb(0x5f, 0x6c, 0x80),
                accent,
                accent_soft: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 34),
                on_accent: Color32::WHITE,
                good: Color32::from_rgb(0x34, 0xc7, 0x59),
                warn: Color32::from_rgb(0xff, 0x9f, 0x0a),
                bad: Color32::from_rgb(0xff, 0x45, 0x3a),
            }
        } else {
            Self {
                dark,
                bg: Color32::from_rgb(0xf3, 0xf5, 0xf9),
                sidebar: Color32::from_rgb(0xe9, 0xed, 0xf3),
                card: Color32::from_rgb(0xff, 0xff, 0xff),
                card_hi: Color32::from_rgb(0xf7, 0xf9, 0xfc),
                inset: Color32::from_rgb(0xee, 0xf1, 0xf6),
                border: Color32::from_rgb(0xd8, 0xdf, 0xe9),
                border_hi: Color32::from_rgb(0xbf, 0xc9, 0xd8),
                text: Color32::from_rgb(0x10, 0x17, 0x27),
                muted: Color32::from_rgb(0x62, 0x6f, 0x84),
                faint: Color32::from_rgb(0x8b, 0x97, 0xa8),
                accent: if accent == Color32::from_rgb(0x0a, 0x84, 0xff) { Color32::from_rgb(0x0b, 0x6f, 0xd6) } else { accent },
                accent_soft: Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 26),
                on_accent: Color32::WHITE,
                good: Color32::from_rgb(0x1c, 0x9c, 0x4a),
                warn: Color32::from_rgb(0xc9, 0x7a, 0x00),
                bad: Color32::from_rgb(0xd9, 0x2d, 0x2d),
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
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = p.inset;
    visuals.faint_bg_color = p.card_hi;
    visuals.hyperlink_color = p.accent;
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, p.accent);
    let r = CornerRadius::same(8);
    visuals.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: p.card, weak_bg_fill: p.card, bg_stroke: Stroke::new(1.0, p.border),
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: p.card_hi, weak_bg_fill: p.card_hi, bg_stroke: Stroke::new(1.0, p.border),
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: p.card_hi, weak_bg_fill: p.card_hi, bg_stroke: Stroke::new(1.0, p.border_hi),
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.active = egui::style::WidgetVisuals {
        bg_fill: p.accent_soft, weak_bg_fill: p.accent_soft, bg_stroke: Stroke::new(1.0, p.accent),
        corner_radius: r, fg_stroke: Stroke::new(1.0, p.text), expansion: 0.0,
    };
    visuals.widgets.open = visuals.widgets.active;
    ctx.set_theme(if p.dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
    ctx.set_visuals(visuals);
    ctx.data_mut(|d| d.insert_temp(large_targets_key(), large));
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(10.0, if large { 10.0 } else { 8.0 });
        style.spacing.button_padding = if large { egui::vec2(14.0, 9.0) } else { egui::vec2(12.0, 6.0) };
        style.spacing.interact_size.y = if large { 38.0 } else { 30.0 };
        style.spacing.icon_width_inner = if large { 12.0 } else { 10.0 };
        style.spacing.scroll.bar_width = 8.0;
        style.text_styles.insert(TextStyle::Body, FontId::new(14.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Button, FontId::new(14.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Heading, FontId::new(24.0, FontFamily::Proportional));
        style.text_styles.insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    });
}

#[allow(dead_code)]
pub fn text(size: f32, color: Color32) -> RichText {
    RichText::new("").size(size).color(color)
}

pub fn strong(s: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(s).size(size).color(color).strong()
}

pub fn card_frame(p: &Palette) -> Frame {
    Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(18))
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
    ui.add_space(2.0);
    ui.label(strong(title, 15.0, p.text));
    if let Some(s) = sub {
        if !s.is_empty() {
            ui.label(RichText::new(s).size(12.5).color(p.muted));
        }
    }
    ui.add_space(2.0);
}

/// Pill-shaped button. Returns the response.
pub fn button(ui: &mut Ui, p: &Palette, label: &str, primary: bool, danger: bool) -> Response {
    let (fill, txt, stroke) = if primary {
        (p.accent, p.on_accent, Stroke::NONE)
    } else if danger {
        (Color32::TRANSPARENT, p.bad, Stroke::new(1.0, p.bad.linear_multiply(0.6)))
    } else {
        (p.card_hi, p.text, Stroke::new(1.0, p.border))
    };
    let large = large_targets(ui);
    let btn = egui::Button::new(RichText::new(label).size(if large { 14.0 } else { 13.0 }).color(txt).strong())
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .min_size(egui::vec2(0.0, if large { 38.0 } else { 30.0 }));
    let resp = ui.add(btn);
    if resp.hovered() && !primary {
        ui.painter().rect_stroke(resp.rect, CornerRadius::same(8), Stroke::new(1.0, p.border_hi), egui::StrokeKind::Inside);
    }
    // Keyboard focus ring: custom fills hide egui's own focus style, so draw an accent ring instead.
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(2.0), CornerRadius::same(10), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

pub fn small_button(ui: &mut Ui, p: &Palette, label: &str) -> Response {
    let large = large_targets(ui);
    let btn = egui::Button::new(RichText::new(label).size(if large { 13.0 } else { 12.0 }).color(if large { p.text } else { p.muted }))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(7))
        .min_size(egui::vec2(0.0, if large { 32.0 } else { 24.0 }));
    let resp = ui.add(btn);
    if resp.has_focus() {
        ui.painter().rect_stroke(resp.rect.expand(1.5), CornerRadius::same(9), Stroke::new(2.0, p.accent), egui::StrokeKind::Outside);
    }
    resp
}

/// Custom pill toggle. Returns true if clicked.
pub fn toggle(ui: &mut Ui, p: &Palette, on: &mut bool, enabled: bool) -> bool {
    let large = large_targets(ui);
    let desired = if large { egui::vec2(52.0, 30.0) } else { egui::vec2(42.0, 24.0) };
    let (rect, mut resp) = ui.allocate_exact_size(desired, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.12);
    let bg = if !enabled {
        p.border
    } else if *on {
        p.accent
    } else {
        p.border_hi
    };
    let bg = lerp_color(if *on { p.border_hi } else { p.border }, bg, t);
    let radius: u8 = if large { 15 } else { 12 };
    ui.painter().rect_filled(rect, CornerRadius::same(radius), bg);
    let r = if large { 11.0 } else { 9.0 };
    let cx = egui::lerp((rect.left() + r + 3.0)..=(rect.right() - r - 3.0), t);
    ui.painter().circle_filled(egui::pos2(cx, rect.center().y), r, Color32::WHITE);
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
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), if p.dark { 30 } else { 24 });
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    ui.painter().galley(egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0), galley, color);
}

pub fn progress_bar(ui: &mut Ui, p: &Palette, frac: f32, width: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), p.inset);
    let w = (width * frac.clamp(0.0, 1.0)).max(0.0);
    if w > 0.5 {
        let r = egui::Rect::from_min_size(rect.min, egui::vec2(w, 8.0));
        ui.painter().rect_filled(r, CornerRadius::same(4), color);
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
