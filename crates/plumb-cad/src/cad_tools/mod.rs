//! Plumb CAD Solid Features, Part Generators & Engineering Calculators UI.

mod calculators;
mod categories;
mod parts_gen;
mod solid_ops;
mod drives_springs_ui;
mod gear_couplings_ui;
mod springs_splines_ui;
mod advanced_drives_ui;
mod aerospace_uav_ui;
mod automation_robotics_ui;
mod bearings_shafts_ui;
mod precision_hardware_ui;
mod sheet_metal_chassis_ui;
mod fluid_bodies_ui;
mod linear_motion_ui;
mod mechatronics_enclosures_ui;
mod optics_vacuum_ui;
mod pneumatics_fixtures_ui;
mod state;
mod structural_joinery_ui;
mod tabs;
mod thermal_valves_ui;
mod window;

pub(crate) use state::{
    selected_mesh_clone, spawn_cad_mesh, AxisChoice, CadToolsState, PatternMode,
};
pub use state::{is_cad_tools_open, open_cad_tool_tab, toggle_cad_tools_open};
pub use tabs::CadToolTab;
pub use window::draw_cad_tools_window;
