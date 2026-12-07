use egui::{pos2, vec2, Color32, Response, Rounding, Sense, Ui};

use crate::theme::Palette;

pub fn toggle_switch(ui: &mut Ui, palette: &Palette, on: &mut bool) -> Response {
    let size = vec2(38.0, 21.0);
    let enabled = ui.is_enabled();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let t = ui.ctx().animate_bool(response.id, *on);
        let radius = rect.height() * 0.5;
        let track = if enabled { lerp_color(palette.border, palette.accent, t) } else { palette.disabled_bg };
        let knob = if enabled { palette.accent_contrast } else { palette.text_muted };
        let painter = ui.painter();
        painter.rect_filled(rect, Rounding::same(radius), track);
        let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
        painter.circle_filled(pos2(knob_x, rect.center().y), radius - 2.5, knob);
    }

    response
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}
