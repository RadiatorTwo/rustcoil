//! The launcher's look: its own, in the game's mood (dark steel, red and orange) but not its
//! menus' shapes. A head with the title across, pages as tabs in a row, buttons as steel panels
//! with two cut corners (red with an orange edge when lit), the page on a black panel with a
//! faint grid. Titles and buttons in a wide face (Michroma, SIL OFL 1.1, `assets/OFL.txt`).
//! Everything is drawn here; no picture of the game is used.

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

/// The corners of `rect` with its top left and bottom right corner cut off by `cut`: the
/// launcher's own shape (a console's panels, not the game's capsules).
pub fn chamfer(rect: Rect, cut: f32) -> Vec<Pos2> {
    vec![
        pos2(rect.left() + cut, rect.top()),
        rect.right_top(),
        pos2(rect.right(), rect.bottom() - cut),
        pos2(rect.right() - cut, rect.bottom()),
        rect.left_bottom(),
        pos2(rect.left(), rect.top() + cut),
    ]
}

fn shape(painter: &Painter, rect: Rect, cut: f32, fill: Color32, stroke: Stroke) {
    painter.add(egui::Shape::convex_polygon(chamfer(rect, cut), fill, stroke));
}

/// A glow around a chamfered shape: outlines growing outward, fading.
fn glow(painter: &Painter, rect: Rect, cut: f32, color: Color32, strength: f32) {
    for i in 1..=5u8 {
        let a = (strength * 46.0 / i as f32) as u8;
        let d = i as f32 * 1.6;
        let mut pts = chamfer(rect.expand(d), cut + d * 0.4);
        pts.push(pts[0]);
        painter.add(egui::Shape::line(pts, Stroke::new(1.5, color.gamma_multiply_u8(a))));
    }
}

/// The head: the title across the top, "Launcher" and the version beside it, an orange rule
/// with a notch under it.
pub fn header(painter: &Painter, rect: Rect, title: &str, version: &str) {
    gradient(painter, rect, Color32::from_rgb(30, 34, 34), Color32::from_rgb(14, 16, 17), false);
    let galley = painter.layout_no_wrap(title.to_uppercase(), display(30.0), BRIGHT);
    let at = pos2(rect.left() + 26.0, rect.center().y - galley.size().y / 2.0 - 2.0);
    let w = galley.size().x;
    painter.galley(at, galley, BRIGHT);
    let sub = painter.layout_no_wrap("LAUNCHER".into(), display(12.0), ORANGE);
    painter.galley(pos2(at.x + w + 16.0, rect.center().y - sub.size().y / 2.0 + 4.0), sub, ORANGE);
    painter.text(pos2(rect.right() - 24.0, rect.center().y), egui::Align2::RIGHT_CENTER, version, display(11.0), DIM);
    // the rule: orange under the title, then thin steel, with a step between
    let y = rect.bottom() - 2.0;
    let step = rect.left() + 26.0 + w + 140.0;
    painter.add(egui::Shape::convex_polygon(
        vec![pos2(rect.left(), y - 3.0), pos2(step, y - 3.0), pos2(step + 6.0, y + 2.0), pos2(rect.left(), y + 2.0)],
        ORANGE,
        Stroke::NONE,
    ));
    painter.line_segment([pos2(step + 6.0, y + 1.5), pos2(rect.right(), y + 1.5)], Stroke::new(1.0, METAL));
}

/// A button: a dark steel panel with two cut corners; lit (the page shown, the main action)
/// it turns red with an orange edge.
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
    let cut = (rect.height() * 0.3).min(12.0);
    if glows {
        glow(p, rect, cut, ORANGE, if hover { 1.4 } else { 1.0 });
    }
    let fill = match (down, lit, hover) {
        (true, ..) => Color32::from_rgb(90, 20, 8),
        (_, true, true) => Color32::from_rgb(170, 40, 14),
        (_, true, _) => Color32::from_rgb(132, 30, 10),
        (_, _, true) => Color32::from_rgb(52, 58, 58),
        _ => Color32::from_rgb(34, 39, 39),
    };
    let edge = match (enabled, lit || hover) {
        (false, _) => Stroke::new(1.0, METAL_DARK),
        (_, true) => Stroke::new(1.5, ORANGE),
        _ => Stroke::new(1.0, METAL),
    };
    shape(p, rect, cut, fill, edge);
    // a light line along the top edge, an orange mark at the left when lit
    p.line_segment([pos2(rect.left() + cut + 2.0, rect.top() + 2.0), pos2(rect.right() - 3.0, rect.top() + 2.0)], Stroke::new(1.0, Color32::from_white_alpha(22)));
    if lit {
        let mark = Rect::from_min_max(pos2(rect.left() + 5.0, rect.top() + cut + 2.0), pos2(rect.left() + 8.0, rect.bottom() - 6.0));
        p.rect_filled(mark, 0.0, Color32::from_rgb(255, 150, 90));
    }
    let color = match (enabled, lit || hover) {
        (false, _) => DIM,
        (_, true) => Color32::WHITE,
        _ => Color32::from_rgb(214, 222, 220),
    };
    p.text(rect.center(), egui::Align2::CENTER_CENTER, text.to_uppercase(), display((rect.height() * 0.3).min(14.0)), color);
    response
}

/// A smaller button inside a page, as wide as its text.
pub fn small_button(ui: &mut Ui, text: &str) -> Response {
    let width = ui.painter().layout_no_wrap(text.to_uppercase(), display(10.0), TEXT).size().x + 44.0;
    button(ui, text, vec2(width, 32.0), false)
}

/// The page's panel: a steel frame with cut corners, black inside with a faint orange grid.
pub fn screen(painter: &Painter, rect: Rect) {
    shape(painter, rect, 18.0, Color32::from_rgb(30, 35, 35), Stroke::new(1.0, METAL));
    let inner = rect.shrink(6.0);
    shape(painter, inner, 14.0, SCREEN, Stroke::new(1.0, Color32::from_rgb(20, 22, 22)));
    let grid = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 90, 40, 14));
    let area = inner.shrink(16.0);
    let mut x = area.left();
    while x < area.right() {
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], grid);
        x += 24.0;
    }
    let mut y = area.top();
    while y < area.bottom() {
        painter.line_segment([pos2(area.left(), y), pos2(area.right(), y)], grid);
        y += 24.0;
    }
    // an orange edge along the cut corners
    for (a, b) in [(pos2(inner.left(), inner.top() + 14.0), pos2(inner.left() + 14.0, inner.top())), (pos2(inner.right() - 14.0, inner.bottom()), pos2(inner.right(), inner.bottom() - 14.0))] {
        painter.line_segment([a, b], Stroke::new(2.0, ORANGE));
    }
}

/// The status line: black in a steel frame with cut corners, bright text.
pub fn status_plate(painter: &Painter, rect: Rect, text: &str) {
    shape(painter, rect, 10.0, Color32::from_rgb(30, 35, 35), Stroke::new(1.0, METAL));
    let inner = rect.shrink(5.0);
    shape(painter, inner, 7.0, SCREEN, Stroke::NONE);
    let galley = painter.layout(text.to_string(), FontId::proportional(15.0), BRIGHT, inner.width() - 24.0);
    painter.galley(pos2(inner.left() + 14.0, inner.center().y - galley.size().y / 2.0), galley, BRIGHT);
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
