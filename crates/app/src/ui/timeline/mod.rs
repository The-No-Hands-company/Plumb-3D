//! Animation timeline panel, dope sheet, NLA mixer, and F-Curve graph editor.

mod fcurve_editor;
mod panel;

pub use crate::ui::status_bar::draw_status_bar;
pub use panel::{draw_timeline, draw_timeline_inner};
