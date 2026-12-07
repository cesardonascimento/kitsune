use egui::{Margin, TextEdit};

pub fn text<'a>(value: &'a mut String, hint: &str) -> TextEdit<'a> {
    TextEdit::singleline(value)
        .hint_text(hint)
        .desired_width(220.0)
        .margin(Margin::symmetric(14.0, 8.0))
}
