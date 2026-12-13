//! Plumb Studio Hub egui UI modules.

mod cards;
mod dashboard;
mod palette;
mod projects;

pub use dashboard::{draw_hub_ui, HubUiAction, HubUiState};
