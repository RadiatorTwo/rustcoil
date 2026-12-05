//! The launcher's look, after Recoil's own menus: gunmetal parts on a dark screen full of
//! faint data, buttons as metal capsules holding a red plate that glows orange, a red neon bar
//! on the left with the title upright, black display panels with an orange grid. Titles,
//! buttons and plates in a wide face (Michroma, SIL OFL 1.1, `assets/OFL.txt`). No picture of
//! the game is used.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Response,
    Sense, Shadow, Stroke, StrokeKind, TextStyle, Ui, Vec2, pos2, vec2,
};

/// The screen behind everything.
pub const BLACK: Color32 = Color32::from_rgb(6, 8, 10);
/// Metal: the capsules, rails and frames.
pub const METAL: Color32 = Color32::from_rgb(78, 88, 86);
pub const METAL_DARK: Color32 = Color32::from_rgb(40, 47, 46);
pub const METAL_LIGHT: Color32 = Color32::from_rgb(132, 146, 142);
/// The plates' red, dark and lit, and the neon's orange.
pub const RED_DARK: Color32 = Color32::from_rgb(96, 18, 8);
pub const RED: Color32 = Color32::from_rgb(170, 36, 14);
pub const ORANGE: Color32 = Color32::from_rgb(255, 92, 40);
/// Text: on the display panels (orange-pink, as the briefings'), bright, and dim.
pub const TEXT: Color32 = Color32::from_rgb(255, 170, 140);
pub const BRIGHT: Color32 = Color32::from_rgb(255, 236, 224);
pub const DIM: Color32 = Color32::from_rgb(176, 106, 86);
/// The display panels' inside.
pub const SCREEN: Color32 = Color32::from_rgb(12, 6, 5);

/// The wide face (titles, plates, buttons).
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("michroma".into(), FontData::from_static(include_bytes!("../assets/Michroma.ttf")).into());
    fonts.families.insert(FontFamily::Name("display".into()), vec!["michroma".into()]);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (TextStyle::Heading, display(20.0)),
        (TextStyle::Body, FontId::proportional(15.0)),
        (TextStyle::Button, FontId::proportional(15.0)),
        (TextStyle::Small, FontId::proportional(12.5)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    style.spacing.item_spacing = vec2(10.0, 8.0);
    style.spacing.button_padding = vec2(12.0, 5.0);
    style.spacing.interact_size = vec2(40.0, 28.0);
    style.spacing.combo_width = 220.0;

    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.override_text_color = Some(TEXT);
    v.panel_fill = BLACK;
    v.window_fill = Color32::from_rgb(20, 12, 10);
    v.window_stroke = Stroke::new(1.5, METAL_LIGHT);
    v.window_corner_radius = CornerRadius::same(6);
    v.menu_corner_radius = CornerRadius::same(6);
    v.popup_shadow = Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(180) };
    v.extreme_bg_color = Color32::from_rgb(20, 10, 8);
    v.selection.bg_fill = RED;
    v.selection.stroke = Stroke::new(1.0, BRIGHT);
    v.hyperlink_color = ORANGE;
    let w = &mut v.widgets;
    let radius = CornerRadius::same(4);
    w.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(90, 40, 28));
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.bg_fill = Color32::from_rgb(34, 16, 12);
    w.inactive.weak_bg_fill = Color32::from_rgb(34, 16, 12);
    w.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(120, 50, 32));
    w.inactive.fg_stroke = Stroke::new(1.5, TEXT);
    w.inactive.corner_radius = radius;
    w.hovered.bg_fill = Color32::from_rgb(70, 22, 12);
    w.hovered.weak_bg_fill = Color32::from_rgb(70, 22, 12);
    w.hovered.bg_stroke = Stroke::new(1.5, ORANGE);
    w.hovered.fg_stroke = Stroke::new(1.5, BRIGHT);
    w.hovered.corner_radius = radius;
    w.hovered.expansion = 0.0;
    w.active.bg_fill = RED;
    w.active.weak_bg_fill = RED;
    w.active.bg_stroke = Stroke::new(1.5, ORANGE);
    w.active.fg_stroke = Stroke::new(1.5, BRIGHT);
    w.active.corner_radius = radius;
    w.active.expansion = 0.0;
    w.open = w.hovered;
    ctx.set_global_style(style);
}

/// A gradient across `rect`: `a` at the top (or left) to `b` at the bottom (or right).
pub fn gradient(painter: &Painter, rect: Rect, a: Color32, b: Color32, across: bool) {
    let mut mesh = Mesh::default();
    let (tr, bl) = if across { (b, a) } else { (a, b) };
    mesh.colored_vertex(rect.left_top(), a);
    mesh.colored_vertex(rect.right_top(), tr);
    mesh.colored_vertex(rect.left_bottom(), bl);
    mesh.colored_vertex(rect.right_bottom(), b);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(mesh);
}

/// A small fixed noise (the same picture every frame).
fn noise(k: u32) -> u32 {
    let mut x = k.wrapping_mul(0x9e37_79b9) ^ 0x85eb_ca6b;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x
}

/// The screen behind everything: near black, faint scan lines, rows of dim data and a few
/// coloured streaks, as the menus' busy background.
pub fn background(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, BLACK);
    let mut y = rect.top();
    let mut k = 0;
    while y < rect.bottom() {
        let n = noise(k);
        // a band of data: short dashes along a line
        if n % 3 == 0 {
            let color = match n >> 8 & 7 {
                0 => Color32::from_rgba_unmultiplied(70, 200, 90, 14),
                1 | 2 => Color32::from_rgba_unmultiplied(255, 110, 50, 12),
                _ => Color32::from_rgba_unmultiplied(120, 150, 210, 12),
            };
            let mut x = rect.left() + (n >> 12 & 63) as f32;
            let mut j = 0;
            while x < rect.right() {
                let m = noise(k * 131 + j);
                let len = 4.0 + (m & 15) as f32;
                if m >> 5 & 1 == 0 {
                    painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(len, 2.0)), 0.0, color);
                }
                x += len + 3.0 + (m >> 9 & 7) as f32;
                j += 1;
            }
        }
        painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], Stroke::new(1.0, Color32::from_black_alpha(90)));
        y += 4.0;
        k += 1;
    }
}

/// The red neon bar on the left with `title` upright in it, reading upwards.
pub fn neon_bar(painter: &Painter, rect: Rect, title: &str) {
    gradient(painter, rect, Color32::from_rgb(60, 6, 2), Color32::from_rgb(150, 26, 8), true);
    gradient(painter, Rect::from_min_max(pos2(rect.right() - 18.0, rect.top()), rect.max), Color32::from_rgba_unmultiplied(255, 90, 30, 0), Color32::from_rgba_unmultiplied(255, 120, 60, 70), true);
    let size = (rect.width() * 0.78).min(64.0);
    let galley = painter.layout_no_wrap(title.to_uppercase(), display(size), BRIGHT);
    let h = galley.size().y;
    // rotated a quarter turn back: the text's top goes left, it reads from the bottom up
    let at = pos2(rect.center().x - h / 2.0, rect.bottom() - 26.0);
    // the neon's glow: the letters again around them, fainter further out
    for (d, a) in [(9.0, 10), (6.0, 18), (3.5, 34), (1.8, 70)] {
        let g = painter.layout_no_wrap(title.to_uppercase(), display(size), Color32::from_rgba_unmultiplied(255, 60, 16, a));
        for k in 0..12 {
            let t = k as f32 * std::f32::consts::TAU / 12.0;
            painter.add(egui::epaint::TextShape::new(at + vec2(t.cos(), t.sin()) * d, g.clone(), Color32::WHITE).with_angle(-std::f32::consts::FRAC_PI_2));
        }
    }
    painter.add(egui::epaint::TextShape::new(at, galley, Color32::from_rgb(255, 214, 196)).with_angle(-std::f32::consts::FRAC_PI_2));
}

/// A vertical metal rail (beside the neon bar).
pub fn rail(painter: &Painter, rect: Rect) {
    gradient(painter, rect, METAL_DARK, METAL_LIGHT, true);
    gradient(painter, Rect::from_min_max(pos2(rect.center().x, rect.top()), rect.max), METAL_LIGHT, METAL_DARK, true);
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::from_black_alpha(160)), StrokeKind::Inside);
}

/// A horizontal metal pipe from `from` (x) to `to` (x) at height `y`, with a collar at its end.
pub fn pipe(painter: &Painter, from: f32, to: f32, y: f32, lit: bool) {
    let r = Rect::from_min_max(pos2(from, y - 4.0), pos2(to, y + 4.0));
    gradient(painter, r, METAL_LIGHT, METAL_DARK, false);
    painter.line_segment([pos2(from, y - 1.0), pos2(to, y - 1.0)], Stroke::new(1.0, Color32::from_white_alpha(40)));
    if lit {
        painter.line_segment([pos2(from, y + 1.0), pos2(to, y + 1.0)], Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 90, 40, 140)));
    }
    let collar = Rect::from_center_size(pos2(to - 6.0, y), vec2(12.0, 14.0));
    gradient(painter, collar, METAL_LIGHT, METAL_DARK, false);
    painter.rect_stroke(collar, 2.0, Stroke::new(1.0, Color32::from_black_alpha(160)), StrokeKind::Inside);
}

/// A glow around a rounded rectangle: rims growing outward, fading.
pub fn glow(painter: &Painter, rect: Rect, radius: u8, color: Color32, strength: f32) {
    for i in 1..=6u8 {
        let a = (strength * 50.0 / i as f32) as u8;
        painter.rect_stroke(
            rect.expand(i as f32 * 1.5),
            CornerRadius::same(radius.saturating_add(i * 2)),
            Stroke::new(1.6, color.gamma_multiply_u8(a)),
            StrokeKind::Outside,
        );
    }
}

/// A metal capsule: rounded, lit from above, with a dark rim.
fn capsule(painter: &Painter, rect: Rect, radius: u8) {
    painter.rect_filled(rect, CornerRadius::same(radius), METAL_DARK);
    let top = Rect::from_min_max(rect.min + vec2(radius as f32 * 0.5, 2.0), pos2(rect.right() - radius as f32 * 0.5, rect.center().y));
    gradient(painter, top, METAL_LIGHT.gamma_multiply(0.9), METAL, false);
    let bottom = Rect::from_min_max(pos2(top.left(), rect.center().y), pos2(top.right(), rect.bottom() - 2.0));
    gradient(painter, bottom, METAL, METAL_DARK, false);
    painter.rect_stroke(rect, CornerRadius::same(radius), Stroke::new(1.5, Color32::from_rgb(24, 28, 28)), StrokeKind::Inside);
    painter.rect_stroke(rect.shrink(1.5), CornerRadius::same(radius.saturating_sub(1)), Stroke::new(1.0, Color32::from_white_alpha(28)), StrokeKind::Inside);
}

/// A red plate set into a capsule: dark red, lit orange when `lit`, brighter under the pointer.
fn plate(painter: &Painter, rect: Rect, lit: bool, hover: bool, down: bool) {
    let (a, b) = match (down, lit, hover) {
        (true, ..) => (Color32::from_rgb(120, 24, 8), Color32::from_rgb(200, 60, 20)),
        (_, true, _) => (Color32::from_rgb(255, 120, 50), Color32::from_rgb(190, 40, 12)),
        (_, _, true) => (Color32::from_rgb(200, 52, 20), Color32::from_rgb(120, 22, 8)),
        _ => (Color32::from_rgb(150, 32, 12), RED_DARK),
    };
    painter.rect_filled(rect, CornerRadius::same(4), b);
    gradient(painter, Rect::from_min_max(rect.min + vec2(2.0, 2.0), pos2(rect.right() - 2.0, rect.center().y)), a, b, false);
    painter.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.5, Color32::from_rgb(30, 8, 4)), StrokeKind::Inside);
}

/// A button as the menu's: a metal capsule with a red plate and its name; the plate is lit
/// orange when `lit` (the page shown) and brighter under the pointer.
pub fn button(ui: &mut Ui, text: &str, size: Vec2, lit: bool) -> Response {
    button_with(ui, text, size, lit, false)
}

/// The main action's button: lit, with a glow around it.
pub fn main_button(ui: &mut Ui, text: &str, size: Vec2) -> Response {
    let glows = ui.is_enabled();
    button_with(ui, text, size, true, glows)
}

fn button_with(ui: &mut Ui, text: &str, size: Vec2, lit: bool, glows: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let enabled = ui.is_enabled();
    let p = ui.painter();
    let hover = response.hovered() && enabled;
    let down = response.is_pointer_button_down_on() && enabled;
    let r = (rect.height() * 0.32) as u8;
    if glows {
        glow(p, rect, r, ORANGE, if hover { 1.4 } else { 1.0 });
    }
    capsule(p, rect, r);
    let inner = rect.shrink2(vec2(rect.height() * 0.32 + 4.0, rect.height() * 0.2));
    plate(p, inner, lit, hover, down);
    let color = match (enabled, lit || hover) {
        (false, _) => DIM,
        (_, true) => Color32::WHITE,
        _ => Color32::from_rgb(255, 160, 130),
    };
    p.text(inner.center(), egui::Align2::CENTER_CENTER, text.to_uppercase(), display((inner.height() * 0.42).min(15.0)), color);
    response
}

/// A smaller button inside a page, as wide as its text.
pub fn small_button(ui: &mut Ui, text: &str) -> Response {
    let width = ui.painter().layout_no_wrap(text.to_uppercase(), display(11.0), TEXT).size().x + 58.0;
    button(ui, text, vec2(width, 34.0), false)
}

/// A black display panel in a metal frame with an orange grid, as the briefings'.
pub fn screen(painter: &Painter, rect: Rect) {
    capsule(painter, rect, 14);
    let inner = rect.shrink(9.0);
    painter.rect_filled(inner, CornerRadius::same(8), SCREEN);
    let grid = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 90, 40, 16));
    let mut x = inner.left() + 24.0;
    while x < inner.right() {
        painter.line_segment([pos2(x, inner.top() + 2.0), pos2(x, inner.bottom() - 2.0)], grid);
        x += 24.0;
    }
    let mut y = inner.top() + 24.0;
    while y < inner.bottom() {
        painter.line_segment([pos2(inner.left() + 2.0, y), pos2(inner.right() - 2.0, y)], grid);
        y += 24.0;
    }
    painter.rect_stroke(inner, CornerRadius::same(8), Stroke::new(1.5, Color32::from_rgb(20, 22, 22)), StrokeKind::Outside);
    // bolts in the frame's corners
    for c in [rect.left_top() + vec2(5.0, 5.0), rect.right_top() + vec2(-5.0, 5.0), rect.left_bottom() + vec2(5.0, -5.0), rect.right_bottom() + vec2(-5.0, -5.0)] {
        painter.circle_filled(c, 2.5, METAL_DARK);
        painter.circle_stroke(c, 2.5, Stroke::new(1.0, Color32::from_white_alpha(40)));
    }
}

/// A title plate as the briefing's "MISSION 1": black in a metal capsule, orange letters.
pub fn title_plate(painter: &Painter, center: Pos2, text: &str) -> Rect {
    let galley = painter.layout_no_wrap(text.to_uppercase(), display(14.0), ORANGE);
    let rect = Rect::from_center_size(center, vec2(galley.size().x + 60.0, 34.0));
    capsule(painter, rect, 10);
    let inner = rect.shrink2(vec2(10.0, 6.0));
    painter.rect_filled(inner, CornerRadius::same(6), SCREEN);
    painter.galley(inner.center() - galley.size() / 2.0, galley, ORANGE);
    rect
}

/// A status plate as the briefing's mission name: black in a metal frame, bright text.
pub fn status_plate(painter: &Painter, rect: Rect, text: &str) {
    capsule(painter, rect, 8);
    let inner = rect.shrink(6.0);
    painter.rect_filled(inner, CornerRadius::same(4), SCREEN);
    let font = FontId::proportional(15.0);
    let galley = painter.layout(text.to_string(), font, BRIGHT, inner.width() - 20.0);
    painter.galley(pos2(inner.left() + 12.0, inner.center().y - galley.size().y / 2.0), galley, BRIGHT);
}

/// A section's title inside a page: the wide face in orange, a fading line under it.
pub fn section(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    let galley = ui.painter().layout_no_wrap(text.to_uppercase(), display(12.0), ORANGE);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y + 8.0), Sense::hover());
    ui.painter().galley(rect.left_top(), galley, ORANGE);
    let line = Rect::from_min_size(pos2(rect.left(), rect.bottom() - 2.0), vec2(rect.width(), 1.0));
    gradient(ui.painter(), line, Color32::from_rgba_unmultiplied(255, 90, 40, 170), Color32::from_rgba_unmultiplied(255, 90, 40, 0), true);
}

/// An on/off switch: a metal slot with a lamp that glows when on.
pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(58.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let p = ui.painter();
    let hover = response.hovered();
    p.rect_filled(rect, CornerRadius::same(12), Color32::from_rgb(18, 10, 8));
    p.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.5, if hover { METAL_LIGHT } else { METAL }), StrokeKind::Inside);
    let t = ui.ctx().animate_bool(response.id, *on);
    let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
    let knob = pos2(x, rect.center().y);
    if t > 0.0 {
        let lit = Rect::from_min_max(rect.min + vec2(3.0, 3.0), pos2(x, rect.bottom() - 3.0));
        p.rect_filled(lit, CornerRadius::same(9), Color32::from_rgba_unmultiplied(220, 60, 20, (t * 150.0) as u8));
    }
    p.circle_filled(knob, 9.0, METAL);
    p.circle_stroke(knob, 9.0, Stroke::new(1.0, Color32::from_black_alpha(160)));
    let lamp = if *on { ORANGE } else { Color32::from_rgb(70, 20, 10) };
    if *on {
        p.circle_filled(knob, 7.0, Color32::from_rgba_unmultiplied(255, 90, 40, 60));
    }
    p.circle_filled(knob, 4.0, lamp);
    response
}
