//! Project and 3D format import/export action handlers.

mod export_3d;
mod export_eval;
mod import_3d;
mod project_io;

use super::UiActions;
use crate::state::AppState;

pub use import_3d::import_model_from_file;
pub use project_io::{handoff_to_app, open_plmb_file};

pub fn handle_io_ops(state: &mut AppState, actions: &mut UiActions) {
    project_io::handle_project_io(state, actions);
    export_3d::handle_export_3d(state, actions);
    import_3d::handle_import_3d(state, actions);
}
