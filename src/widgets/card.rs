use egui::{Frame, Margin, Rounding, Stroke};

use crate::theme::Palette;

pub fn card(palette: &Palette) -> Frame {
    Frame::none()
        .fill(palette.card_bg)
        .stroke(Stroke::new(1.0_f32, palette.border))
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::symmetric(16.0, 14.0))
}
