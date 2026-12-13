use core_math::vec3;
use geo_kernel::*;
use graph_engine::*;

use app::state::AppState;
use app::types::*;
use app::ui::actions::UiActions;


pub fn draw_add_menu(state: &AppState, actions: &mut UiActions, ui: &mut egui::Ui) {
    ui.menu_button("Add", |ui| {
        if state.app_profile == AppProfile::Sculptor {
            if ui.button("Clay Sphere (Quad-Sphere)").clicked() {
                actions.spawn_mesh = Some(("DigitalClay", Primitives::create_clay_sphere(1.5, 4)));
                ui.close_menu();
            }
            if ui.button("Plumb Bob (Clay Base)").clicked() {
                actions.spawn_mesh = Some(("PlumbBobClay", Primitives::create_plumb_bob_detailed(32)));
                ui.close_menu();
            }
            ui.separator();
        }
        ui.menu_button("Mesh Primitives", |ui| {
            if ui.button("Box / Cube").clicked() {
                actions.spawn_mesh = Some(("Cube", Primitives::create_cube(2.0)));
                ui.close_menu();
            }
            if ui.button("Plane Grid").clicked() {
                actions.spawn_mesh = Some(("Plane", Primitives::create_plane(4.0, 4.0, 4, 4)));
                ui.close_menu();
            }
            if ui.button("UV Sphere").clicked() {
                actions.spawn_mesh = Some(("Sphere", Primitives::create_uv_sphere(1.2, 16, 16)));
                ui.close_menu();
            }
            if ui.button("Cylinder").clicked() {
                actions.spawn_mesh = Some(("Cylinder", Primitives::create_cylinder(1.0, 2.5, 16)));
                ui.close_menu();
            }
            if ui.button("Torus / Donut").clicked() {
                actions.spawn_mesh = Some(("Torus", Primitives::create_torus(1.5, 0.4, 24, 16)));
                ui.close_menu();
            }
            if ui.button("Cone").clicked() {
                actions.spawn_mesh = Some(("Cone", Primitives::create_cone(1.2, 2.5, 16)));
                ui.close_menu();
            }
            if ui.button("Pyramid").clicked() {
                actions.spawn_mesh = Some(("Pyramid", Primitives::create_pyramid(2.0, 2.5)));
                ui.close_menu();
            }
            if ui.button("Capsule / Pill").clicked() {
                actions.spawn_mesh = Some(("Capsule", Primitives::create_capsule(0.8, 1.8, 16, 6)));
                ui.close_menu();
            }
            if ui.button("IcoSphere (Geodesic)").clicked() {
                actions.spawn_mesh = Some(("IcoSphere", Primitives::create_icosphere(1.2, 2)));
                ui.close_menu();
            }
            if ui.button("Geodesic Dome").clicked() {
                actions.spawn_mesh =
                    Some(("GeodesicDome", Primitives::create_geodesic_dome(2.0, 2)));
                ui.close_menu();
            }
            if ui.button("Pipe / Screw Thread").clicked() {
                actions.spawn_mesh = Some((
                    "PipeThread",
                    Primitives::create_pipe_thread(1.2, 0.3, 2.0, 16),
                ));
                ui.close_menu();
            }
            if ui.button("Plumb Bob (Mascot)").clicked() {
                actions.spawn_mesh = Some(("PlumbBob", Primitives::create_plumb_bob()));
                ui.close_menu();
            }
        });
        ui.menu_button("Bio-Vegetation (L-System)", |ui| {
            if ui.button("Oak Tree").clicked() {
                if let Ok(m) = LSystem::from_preset(LSystemPreset::OakTree).generate_mesh() {
                    actions.spawn_mesh = Some(("OakTree", m));
                }
                ui.close_menu();
            }
            if ui.button("Fern Plant").clicked() {
                if let Ok(m) = LSystem::from_preset(LSystemPreset::FernPlant).generate_mesh() {
                    actions.spawn_mesh = Some(("FernPlant", m));
                }
                ui.close_menu();
            }
            if ui.button("Ivy Vines").clicked() {
                if let Ok(m) = LSystem::from_preset(LSystemPreset::IvyVines).generate_mesh() {
                    actions.spawn_mesh = Some(("IvyVines", m));
                }
                ui.close_menu();
            }
            if ui.button("Biomechanical Conduit").clicked() {
                if let Ok(m) =
                    LSystem::from_preset(LSystemPreset::SciFiBiomechanicalConduit).generate_mesh()
                {
                    actions.spawn_mesh = Some(("BioConduit", m));
                }
                ui.close_menu();
            }
        });
        ui.menu_button("Curves & Splines", |ui| {
            if ui.button("Bezier Path").clicked() {
                actions.spawn_curve = Some(0);
                ui.close_menu();
            }
            if ui.button("Bezier Circle").clicked() {
                actions.spawn_curve = Some(1);
                ui.close_menu();
            }
            if ui.button("Helical Spiral").clicked() {
                actions.spawn_curve = Some(2);
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Lathe Vase (Spline)").clicked() {
                let profile = vec![
                    (0.0, -1.2),
                    (0.7, -1.2),
                    (0.15, -0.3),
                    (0.2, 0.6),
                    (0.8, 1.3),
                    (0.0, 1.3),
                ];
                if let Ok(m) = Spline::lathe(&profile, 24, 2.0 * std::f32::consts::PI) {
                    actions.spawn_mesh = Some(("LatheVase", m));
                }
                ui.close_menu();
            }
            if ui.button("Curved Pipe (Spline)").clicked() {
                let circle = Spline::circle_cross_section(0.25, 12);
                let mut spline = Spline::new();
                spline.add_point(BezierPoint::smooth(
                    vec3(-2.0, 0.0, -1.0),
                    vec3(0.0, 1.5, 0.0),
                ));
                spline.add_point(BezierPoint::smooth(
                    vec3(0.0, 2.0, 0.0),
                    vec3(1.5, 0.0, 0.0),
                ));
                spline.add_point(BezierPoint::smooth(
                    vec3(2.0, 0.5, 1.0),
                    vec3(0.0, -1.0, 0.0),
                ));
                let path = spline.sample(12);
                if let Ok(m) = Spline::sweep(&circle, &path, false) {
                    actions.spawn_mesh = Some(("CurvedPipe", m));
                }
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Loft Selected Curves (Ctrl+L)").clicked() {
                actions.trigger_loft_curves = true;
                ui.close_menu();
            }
            if ui.button("Fillet Curve Corners (0.2m)").clicked() {
                actions.trigger_fillet_curve = Some(0.2);
                ui.close_menu();
            }
            if ui.button("Revolve / Lathe Curve (360 deg)").clicked() {
                actions.trigger_lathe_curve = Some((16, 360.0));
                ui.close_menu();
            }
        });
        ui.menu_button("OpenVDB Volumetrics", |ui| {
            if ui.button("Cumulus Cloud (Level-Set Mesh)").clicked() {
                let cloud = geo_kernel::VolumeGenerators::create_cumulus_cloud(
                    core_math::Vec3::ZERO,
                    2.0,
                    1.0,
                    0.4,
                );
                let mesh = cloud.extract_isosurface(0.35);
                actions.spawn_mesh = Some(("VdbCumulusCloud", mesh));
                ui.close_menu();
            }
            if ui
                .button("Atmospheric Ground Fog (Level-Set Mesh)")
                .clicked()
            {
                let fog = geo_kernel::VolumeGenerators::create_ground_fog(4.0, 1.5, 0.8, 0.4);
                let mesh = fog.extract_isosurface(0.2);
                actions.spawn_mesh = Some(("VdbGroundFog", mesh));
                ui.close_menu();
            }
        });
        ui.menu_button("Lights", |ui| {
            if ui.button("Directional Light (Sun)").clicked() {
                actions.spawn_light = Some(("SunLight", LightType::Directional));
                ui.close_menu();
            }
            if ui.button("Point Light (Omni)").clicked() {
                actions.spawn_light = Some(("PointLight", LightType::Point));
                ui.close_menu();
            }
            if ui.button("Spot Light (Cone)").clicked() {
                actions.spawn_light = Some(("SpotLight", LightType::Spot));
                ui.close_menu();
            }
        });
        if ui.button("Camera").clicked() {
            actions.spawn_camera = true;
            ui.close_menu();
        }
        if ui.button("Joint / Bone Armature").clicked() {
            actions.spawn_joint = true;
            ui.close_menu();
        }
    });
}
