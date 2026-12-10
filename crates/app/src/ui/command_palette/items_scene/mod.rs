//! Scene, view, shading, and studio command palette entries.

mod studio_and_modes;
mod view_and_io;

use super::items::PaletteItem;

pub fn extend_scene_commands(list: &mut Vec<PaletteItem>) {
    list.extend_from_slice(view_and_io::PART_A);
    list.extend_from_slice(studio_and_modes::PART_B);
}
