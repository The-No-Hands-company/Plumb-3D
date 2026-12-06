//! Plumb Studio Hub — Central Project Browser & Studio Launcher.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

fn main() {
    env_logger::init();
    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(err) => {
            eprintln!("Failed to create event loop: {err}");
            return;
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut hub = HubApp::default();
    if let Err(err) = event_loop.run_app(&mut hub) {
        eprintln!("Event loop error: {err}");
    }
}

#[derive(Default)]
struct HubApp {
    state: Option<HubState>,
}

struct HubState {
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    egui_ctx: egui::Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
    projects: Vec<PathBuf>,
    selected_project: Option<PathBuf>,
    new_project_name: String,
    status_message: String,
}

impl HubState {
    fn new(window: Arc<Window>) -> Result<Self, String> {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| format!("Failed to create wgpu surface: {e}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .ok_or_else(|| "Failed to find suitable GPU adapter".to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("plumb_hub_device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
        .map_err(|e| format!("Failed to request GPU device: {e}"))?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let egui_ctx = egui::Context::default();
        let egui_state = egui_winit::State::new(
            egui_ctx.clone(),
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            None,
        );
        let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);
        let projects = scan_plmb_projects();
        let selected_project = projects.first().cloned();

        Ok(Self {
            window,
            device,
            queue,
            surface,
            config,
            egui_ctx,
            egui_state,
            egui_renderer,
            projects,
            selected_project,
            new_project_name: "MyScene".to_string(),
            status_message: "Ready. Click any studio button or project below to launch.".to_string(),
        })
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn render(&mut self) {
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let mut launch_target: Option<(&'static str, Option<PathBuf>)> = None;
        let mut do_refresh = false;
        let mut do_browse = false;
        let mut do_create_new = false;
        let mut do_open_docs = false;

        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(16, 18, 23))
                        .inner_margin(egui::Margin::same(22.0)),
                )
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("PLUMB STUDIO HUB")
                                    .size(22.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(226, 179, 87)),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "The No Hands Company  |  Choose an app or open a shared .plmb project",
                                )
                                .size(12.0)
                                .color(egui::Color32::from_rgb(155, 165, 185)),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(egui::Button::new("Docs Portal"))
                                .on_hover_text("Open Plumb 3D Documentation in your browser")
                                .clicked()
                            {
                                do_open_docs = true;
                            }
                            if ui.add(egui::Button::new("Refresh")).clicked() {
                                do_refresh = true;
                            }
                            if ui.add(egui::Button::new("Browse .plmb...")).clicked() {
                                do_browse = true;
                            }
                        });
                    });

                    ui.add_space(14.0);
                    ui.separator();
                    ui.add_space(14.0);

                    ui.columns(3, |cols| {
                        if let Some(open_sel) = render_app_card(
                            &mut cols[0],
                            "Plumb Modeler",
                            "v1.79.16",
                            "Polygon, SubD, Curves, Retopo & UV modeling. Clean interface without CAD or sculpting clutter.",
                            egui::Color32::from_rgb(110, 185, 255),
                            self.selected_project.as_deref(),
                        ) {
                            launch_target = Some((
                                "plumb-modeler",
                                if open_sel {
                                    self.selected_project.clone()
                                } else {
                                    None
                                },
                            ));
                        }
                        if let Some(open_sel) = render_app_card(
                            &mut cols[1],
                            "Plumb Sculptor",
                            "v2.73.0",
                            "Dedicated digital clay studio with DynTopo, MatCap shading, and organic brush tools.",
                            egui::Color32::from_rgb(226, 179, 87),
                            self.selected_project.as_deref(),
                        ) {
                            launch_target = Some((
                                "plumb-sculptor",
                                if open_sel {
                                    self.selected_project.clone()
                                } else {
                                    None
                                },
                            ));
                        }
                        if let Some(open_sel) = render_app_card(
                            &mut cols[2],
                            "Plumb CAD",
                            "v1.24.0",
                            "Parametric 2D/3D Sketcher, Assemblies, Drafting, Sheet Metal, FEA, CAM & Mold.",
                            egui::Color32::from_rgb(100, 220, 185),
                            self.selected_project.as_deref(),
                        ) {
                            launch_target = Some((
                                "plumb-cad",
                                if open_sel {
                                    self.selected_project.clone()
                                } else {
                                    None
                                },
                            ));
                        }
                    });

                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("New Project:")
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.new_project_name)
                                .desired_width(180.0),
                        );
                        if ui.button("+ Create .plmb & Open in Modeler").clicked() {
                            do_create_new = true;
                        }
                    });

                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new("Recent & Shared .plmb Projects")
                            .strong()
                            .size(14.0)
                            .color(egui::Color32::WHITE),
                    );
                    ui.add_space(6.0);

                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(22, 25, 32))
                        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(45, 52, 66)))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                                if self.projects.is_empty() {
                                    ui.label(
                                        egui::RichText::new(
                                            "No .plmb files found yet. Create one above or click Browse .plmb...",
                                        )
                                        .color(egui::Color32::from_rgb(140, 150, 170)),
                                    );
                                } else {
                                    for path in &self.projects {
                                        let selected = self.selected_project.as_ref() == Some(path);
                                        let name = path
                                            .file_name()
                                            .and_then(|s| s.to_str())
                                            .unwrap_or("project.plmb");
                                        ui.horizontal(|ui| {
                                            if ui.selectable_label(selected, name).clicked() {
                                                self.selected_project = Some(path.clone());
                                            }
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("CAD").clicked() {
                                                        launch_target =
                                                            Some(("plumb-cad", Some(path.clone())));
                                                    }
                                                    if ui.small_button("Sculpt").clicked() {
                                                        launch_target =
                                                            Some(("plumb-sculptor", Some(path.clone())));
                                                    }
                                                    if ui.small_button("Model").clicked() {
                                                        launch_target =
                                                            Some(("plumb-modeler", Some(path.clone())));
                                                    }
                                                },
                                            );
                                        });
                                    }
                                }
                            });
                        });

                    ui.add_space(14.0);
                    ui.label(
                        egui::RichText::new("Plumb Studio Suite — Coming Soon (15 Specialized Apps)")
                            .strong()
                            .size(14.0)
                            .color(egui::Color32::from_rgb(226, 179, 87)),
                    );
                    ui.add_space(6.0);

                    const COMING_SOON_APPS: &[(&str, &str, (u8, u8, u8))] = &[
                        ("Plumb Print", "Additive Manufacturing, Supports, Hollowing, Wall-Thickness & Slicer", (120, 220, 170)),
                        ("Plumb Painter", "3D PBR Brush Painting, Layer Stacks, Smart Masks & Map Baking", (255, 165, 100)),
                        ("Plumb Materials", "2D Procedural Texture & MaterialX / WGSL Shader Graph", (245, 130, 165)),
                        ("Plumb Animator", "Rigging, Weights, Keyframes, F-Curves, Blendshapes & Lip-Sync", (165, 145, 255)),
                        ("Plumb Motion", "Mocap Cleanup, Skeleton Retargeting, Motion Matching & Crowds", (135, 175, 255)),
                        ("Plumb Simulator", "Rigid Body Dynamics, Voronoi Fracture, Fluids, Smoke & Particles", (255, 120, 120)),
                        ("Plumb Tailor", "2D-Pattern Garment Design, Sewing Seams & Cloth Draping", (235, 160, 220)),
                        ("Plumb Groom", "Hair, Fur & Feather Grooming, Guide Curves & Strand Physics", (215, 185, 125)),
                        ("Plumb Nodes", "Procedural Geometry Nodes, Scattering & MoGraph Effectors", (110, 225, 210)),
                        ("Plumb Terrain", "Hydraulic/Thermal Erosion, Biomes, Splatmaps, Roads & Foliage", (130, 215, 120)),
                        ("Plumb Stage", "World Layout, Lighting, Cameras, Path Tracer & Web Configurator", (255, 205, 95)),
                        ("Plumb Scan", "Photogrammetry, LiDAR Point-Cloud Cleanup, Delighting & Splats", (140, 210, 240)),
                        ("Plumb Compositor", "Render-Pass Node Compositing, Color Grading, Matchmove & Sequencer", (195, 155, 245)),
                        ("Plumb Grease", "2D-in-3D Grease Pencil Sketching, Storyboarding & Animatics", (255, 185, 150)),
                        ("Plumb XR", "6-DoF VR Sculpting, Posing & Tracked Virtual Camera Scouting", (120, 235, 235)),
                    ];

                    for row in COMING_SOON_APPS.chunks(4) {
                        ui.columns(4, |cols| {
                            for (idx, &(title, desc, (r, g, b))) in row.iter().enumerate() {
                                if render_coming_soon_card(
                                    &mut cols[idx],
                                    title,
                                    desc,
                                    egui::Color32::from_rgb(r, g, b),
                                ) {
                                    self.status_message = format!(
                                        "{} is in active development (stubbed in workspace) — Coming Soon!",
                                        title
                                    );
                                }
                            }
                        });
                        ui.add_space(6.0);
                    }

                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(&self.status_message)
                            .small()
                            .color(egui::Color32::from_rgb(160, 175, 195)),
                    );
                    });
                });
        });

        if do_refresh {
            self.projects = scan_plmb_projects();
            self.status_message = format!("Found {} .plmb project(s).", self.projects.len());
        }
        if do_browse {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Plumb 3D Project (*.plmb)", &["plmb"])
                .pick_file()
            {
                if !self.projects.contains(&path) {
                    self.projects.insert(0, path.clone());
                }
                self.selected_project = Some(path);
            }
        }
        if do_create_new {
            if let Some(created) = create_starter_plmb(&self.new_project_name) {
                if !self.projects.contains(&created) {
                    self.projects.insert(0, created.clone());
                }
                self.selected_project = Some(created.clone());
                launch_target = Some(("plumb-modeler", Some(created)));
            } else {
                self.status_message = "Failed to create starter .plmb file.".to_string();
            }
        }
        if do_open_docs {
            open_url("https://plumb3d.tnhc.dev/docs.html");
            self.status_message = "Opened Plumb 3D Docs Portal in browser.".to_string();
        }
        if let Some((bin, proj)) = launch_target {
            self.status_message = launch_studio_app(bin, proj.as_deref());
        }

        self.egui_state
            .handle_platform_output(&self.window, full_output.platform_output);
        if full_output
            .viewport_output
            .values()
            .any(|v| v.repaint_delay.is_zero())
        {
            self.window.request_redraw();
        }

        let paint_jobs = self
            .egui_ctx
            .tessellate(full_output.shapes, full_output.pixels_per_point);

        let Ok(frame) = self.surface.get_current_texture() else {
            return;
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("plumb_hub_encoder"),
            });
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: self.window.scale_factor() as f32,
        };
        for (id, delta) in &full_output.textures_delta.set {
            self.egui_renderer
                .update_texture(&self.device, &self.queue, *id, delta);
        }
        self.egui_renderer.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &paint_jobs,
            &screen_descriptor,
        );
        {
            let mut rpass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("plumb_hub_pass"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: 0.06,
                                g: 0.07,
                                b: 0.09,
                                a: 1.0,
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            self.egui_renderer
                .render(&mut rpass, &paint_jobs, &screen_descriptor);
        }
        for id in &full_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }
        self.queue.submit(Some(encoder.finish()));
        frame.present();
    }
}

fn render_app_card(
    ui: &mut egui::Ui,
    title: &str,
    version: &str,
    desc: &str,
    accent: egui::Color32,
    selected_project: Option<&Path>,
) -> Option<bool> {
    let mut action = None;
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(24, 28, 36))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(52, 60, 76)))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::same(14.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(16.0).strong().color(accent));
                ui.label(
                    egui::RichText::new(version)
                        .small()
                        .color(egui::Color32::from_rgb(160, 170, 190)),
                );
            });
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(desc)
                    .size(12.0)
                    .color(egui::Color32::from_rgb(205, 215, 230)),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new(
                        egui::RichText::new("Launch App").strong().color(accent),
                    ))
                    .clicked()
                {
                    action = Some(false);
                }
                if let Some(proj) = selected_project {
                    let name = proj
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Selected");
                    if ui.button(format!("Open {}", name)).clicked() {
                        action = Some(true);
                    }
                }
            });
        });
    action
}

fn render_coming_soon_card(
    ui: &mut egui::Ui,
    title: &str,
    desc: &str,
    accent: egui::Color32,
) -> bool {
    let mut clicked = false;
    egui::Frame::none()
        .fill(egui::Color32::from_rgb(20, 23, 30))
        .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 48, 62)))
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(10.0))
        .show(ui, |ui| {
            ui.set_min_height(92.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).size(13.5).strong().color(accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(
                            egui::RichText::new("COMING SOON")
                                .size(9.5)
                                .color(egui::Color32::from_rgb(200, 210, 225)),
                        )
                        .clicked()
                    {
                        clicked = true;
                    }
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(desc)
                    .size(11.0)
                    .color(egui::Color32::from_rgb(155, 165, 185)),
            );
        });
    clicked
}

fn create_starter_plmb(raw_name: &str) -> Option<PathBuf> {
    let clean: String = raw_name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let stem = if clean.is_empty() { "MyScene" } else { &clean };
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let dir = PathBuf::from(home).join("Documents").join("Plumb3D");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join(format!("{}.plmb", stem));
    let mesh = geo_kernel::Primitives::create_cube(2.0);
    std::fs::write(&path, mesh.to_plmb(stem)).ok()?;
    Some(path)
}

fn scan_plmb_projects() -> Vec<PathBuf> {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let home_path = PathBuf::from(home);
    let dirs = [
        home_path.join("Documents").join("Plumb3D"),
        home_path.join(".plumb3d").join("handoff"),
        home_path.join(".plumb3d").join("autosave"),
    ];
    let mut found = Vec::new();
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("plmb") {
                    found.push(p);
                }
            }
        }
    }
    found
}

fn launch_studio_app(bin_name: &str, project: Option<&Path>) -> String {
    let sibling_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(bin_name)))
        .filter(|p| p.exists());
    let program = sibling_exe
        .as_deref()
        .unwrap_or_else(|| Path::new(bin_name));

    let mut cmd = std::process::Command::new(program);
    if let Some(p) = project {
        cmd.arg("--open").arg(p);
    }
    match cmd.spawn() {
        Ok(_) => format!("Launched {}!", bin_name),
        Err(e) => format!("Failed to launch {}: {}", bin_name, e),
    }
}

fn open_url(url: &str) {
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

impl ApplicationHandler for HubApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title(concat!("Plumb Studio Hub v", env!("CARGO_PKG_VERSION")))
                .with_inner_size(winit::dpi::LogicalSize::new(920, 720));
            let window = match event_loop.create_window(window_attributes) {
                Ok(w) => Arc::new(w),
                Err(err) => {
                    eprintln!("Failed to create hub window: {err}");
                    event_loop.exit();
                    return;
                }
            };
            window.request_redraw();
            match HubState::new(window) {
                Ok(state) => self.state = Some(state),
                Err(err) => {
                    eprintln!("Failed to initialize Plumb Hub: {err}");
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };
        let resp = state.egui_state.on_window_event(&state.window, &event);
        if resp.repaint {
            state.window.request_redraw();
        }
        if resp.consumed {
            return;
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(sz) => {
                state.resize(sz);
                state.window.request_redraw();
            }
            WindowEvent::CursorMoved { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::Focused(true) => {
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => state.render(),
            _ => {}
        }
    }
}
