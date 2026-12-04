//! Procedural primitive parameter editor for the Last Operator Adjuster panel.

use crate::types::PrimitiveParams;

pub(super) fn draw_primitive_params(
    ui: &mut egui::Ui,
    params: &PrimitiveParams,
) -> Option<PrimitiveParams> {
                            let mut p = params.clone();
                            let mut changed = false;
                            match &mut p {
                                PrimitiveParams::Box {
                                    width,
                                    height,
                                    depth,
                                    seg_x,
                                    seg_y,
                                    seg_z,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Size:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(width)
                                                    .speed(0.01)
                                                    .range(0.01..=100.0)
                                                    .prefix("X:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(height)
                                                    .speed(0.01)
                                                    .range(0.01..=100.0)
                                                    .prefix("Y:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(depth)
                                                    .speed(0.01)
                                                    .range(0.01..=100.0)
                                                    .prefix("Z:"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Segs:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(seg_x)
                                                    .range(1..=32)
                                                    .prefix("X:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(seg_y)
                                                    .range(1..=32)
                                                    .prefix("Y:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(seg_z)
                                                    .range(1..=32)
                                                    .prefix("Z:"),
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Plane {
                                    width,
                                    length,
                                    sub_x,
                                    sub_z,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Dimensions:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(width)
                                                    .speed(0.01)
                                                    .range(0.01..=100.0)
                                                    .prefix("W:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(length)
                                                    .speed(0.01)
                                                    .range(0.01..=100.0)
                                                    .prefix("L:"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Subdivisions:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(sub_x)
                                                    .range(1..=64)
                                                    .prefix("X:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(sub_z)
                                                    .range(1..=64)
                                                    .prefix("Z:"),
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::UvSphere {
                                    radius,
                                    segments,
                                    rings,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radius:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Segments:");
                                        changed |= ui
                                            .add(egui::DragValue::new(segments).range(3..=64))
                                            .changed();
                                        ui.label("Rings:");
                                        changed |= ui
                                            .add(egui::DragValue::new(rings).range(2..=64))
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Cylinder {
                                    radius,
                                    height,
                                    segments,
                                    cap_fill,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radius:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                        ui.label("Height:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(height)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Segments:");
                                        changed |= ui
                                            .add(egui::DragValue::new(segments).range(3..=64))
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Cap Fill:");
                                        changed |= ui
                                            .selectable_value(
                                                cap_fill,
                                                geo_kernel::CapFillType::Ngon,
                                                "N-Gon",
                                            )
                                            .changed();
                                        changed |= ui
                                            .selectable_value(
                                                cap_fill,
                                                geo_kernel::CapFillType::TriangleFan,
                                                "Fan",
                                            )
                                            .changed();
                                        changed |= ui
                                            .selectable_value(
                                                cap_fill,
                                                geo_kernel::CapFillType::None,
                                                "None",
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Cone {
                                    radius_bottom,
                                    radius_top,
                                    height,
                                    segments,
                                    cap_fill,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("R Base:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius_bottom)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                        ui.label("R Top:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius_top)
                                                    .speed(0.01)
                                                    .range(0.0..=50.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Height:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(height)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                        ui.label("Segments:");
                                        changed |= ui
                                            .add(egui::DragValue::new(segments).range(3..=64))
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Cap Fill:");
                                        changed |= ui
                                            .selectable_value(
                                                cap_fill,
                                                geo_kernel::CapFillType::Ngon,
                                                "N-Gon",
                                            )
                                            .changed();
                                        changed |= ui
                                            .selectable_value(
                                                cap_fill,
                                                geo_kernel::CapFillType::TriangleFan,
                                                "Fan",
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Torus {
                                    major_radius,
                                    minor_radius,
                                    major_segments,
                                    minor_segments,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("R Major:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(major_radius)
                                                    .speed(0.01)
                                                    .range(0.05..=50.0),
                                            )
                                            .changed();
                                        ui.label("R Minor:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(minor_radius)
                                                    .speed(0.01)
                                                    .range(0.01..=20.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Segments:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(major_segments)
                                                    .range(3..=64)
                                                    .prefix("Maj:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(minor_segments)
                                                    .range(3..=64)
                                                    .prefix("Min:"),
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Pyramid {
                                    base_width,
                                    base_depth,
                                    height,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Base W/D:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(base_width)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0)
                                                    .prefix("W:"),
                                            )
                                            .changed();
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(base_depth)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0)
                                                    .prefix("D:"),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Height:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(height)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::Capsule {
                                    radius,
                                    cylinder_height,
                                    segments,
                                    hemisphere_rings,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radius:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                        ui.label("Height:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(cylinder_height)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Segments:");
                                        changed |= ui
                                            .add(egui::DragValue::new(segments).range(3..=64))
                                            .changed();
                                        ui.label("Rings:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(hemisphere_rings)
                                                    .range(2..=32),
                                            )
                                            .changed();
                                    });
                                }
                                PrimitiveParams::IcoSphere {
                                    radius,
                                    subdivisions,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radius:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius)
                                                    .speed(0.01)
                                                    .range(0.01..=50.0),
                                            )
                                            .changed();
                                        ui.label("Subdivisions:");
                                        changed |= ui
                                            .add(egui::DragValue::new(subdivisions).range(1..=4))
                                            .changed();
                                    });
                                }
                                PrimitiveParams::PlumbBob { segments } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radial Segments:");
                                        changed |= ui
                                            .add(egui::DragValue::new(segments).range(8..=48))
                                            .changed();
                                    });
                                }
                                PrimitiveParams::GeodesicDome { radius, frequency } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Radius:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(radius)
                                                    .speed(0.01)
                                                    .range(0.1..=50.0),
                                            )
                                            .changed();
                                        ui.label("Frequency (V):");
                                        changed |= ui
                                            .add(egui::DragValue::new(frequency).range(1..=6))
                                            .changed();
                                    });
                                }
                                PrimitiveParams::PipeThread {
                                    major_diameter,
                                    pitch,
                                    thread_length,
                                    segments_per_turn,
                                } => {
                                    ui.horizontal(|ui| {
                                        ui.label("Major Dia:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(major_diameter)
                                                    .speed(0.01)
                                                    .range(0.1..=20.0),
                                            )
                                            .changed();
                                        ui.label("Pitch:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(pitch)
                                                    .speed(0.005)
                                                    .range(0.05..=5.0),
                                            )
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("Length:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(thread_length)
                                                    .speed(0.01)
                                                    .range(0.1..=50.0),
                                            )
                                            .changed();
                                        ui.label("Segs/Turn:");
                                        changed |= ui
                                            .add(
                                                egui::DragValue::new(segments_per_turn)
                                                    .range(8..=64),
                                            )
                                            .changed();
                                    });
                                }
                            }
    if changed { Some(p) } else { None }
}
