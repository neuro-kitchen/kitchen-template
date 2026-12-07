//! The status line: the last thing that happened, or why a change was refused.

use gpui_kit::{IntoElement, ParentElement as _, SharedString, Styled as _, div};
use kitchen_ui::theme::color;

pub fn status_line(status: &str) -> impl IntoElement {
    div().text_xs().text_color(color::text_muted()).child(SharedString::from(status.to_string()))
}
