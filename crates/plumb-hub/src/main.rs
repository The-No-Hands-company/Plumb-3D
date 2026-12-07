//! Plumb Studio Hub — Central Project Browser & Studio Launcher.

mod launcher;
mod projects;
mod ui;

use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

use launcher::{
    launch_studio_app, open_url, primary_studio_apps, resolve_app_executable,
};
use projects::{
    create_starter_plmb, delete_project, open_containing_folder, rename_project,
    save_recent_project, scan_projects,
};
use ui::{draw_hub_ui, HubUiAction, HubUiState};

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
    ui_state: HubUiState,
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
        let fallback_format = caps
            .formats
            .first()
            .copied()
            .ok_or_else(|| "No supported surface formats available".to_string())?;
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(fallback_format);
        let alpha_mode = caps
            .alpha_modes
            .first()
            .copied()
            .ok_or_else(|| "No supported surface alpha modes available".to_string())?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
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
        let projects = scan_projects();
        let apps = primary_studio_apps();
        let installed_flags = [
            resolve_app_executable(apps[0].bin_name).is_some(),
            resolve_app_executable(apps[1].bin_name).is_some(),
            resolve_app_executable(apps[2].bin_name).is_some(),
        ];

        Ok(Self {
            window,
            device,
            queue,
            surface,
            config,
            egui_ctx,
            egui_state,
            egui_renderer,
            ui_state: HubUiState::new(projects, installed_flags),
        })
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    fn refresh_projects(&mut self) {
        self.ui_state.projects = scan_projects();
        if let Some(sel) = &self.ui_state.selected_project {
            if !self.ui_state.projects.iter().any(|p| &p.path == sel) {
                self.ui_state.selected_project = self.ui_state.projects.first().map(|p| p.path.clone());
            }
        }
    }

    fn handle_action(&mut self, action: HubUiAction) {
        match action {
            HubUiAction::Refresh => {
                self.refresh_projects();
                self.ui_state.status_message =
                    format!("Found {} .plmb project(s).", self.ui_state.projects.len());
            }
            HubUiAction::Browse => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Plumb 3D Project (*.plmb)", &["plmb"])
                    .pick_file()
                {
                    save_recent_project(&path);
                    self.refresh_projects();
                    self.ui_state.selected_project = Some(path);
                }
            }
            HubUiAction::CreateAndOpen(bin_name) => {
                if let Some(created) = create_starter_plmb(&self.ui_state.new_project_name) {
                    self.refresh_projects();
                    self.ui_state.selected_project = Some(created.clone());
                    self.ui_state.status_message = launch_studio_app(bin_name, Some(&created));
                } else {
                    self.ui_state.status_message =
                        "Failed to create starter .plmb file.".to_string();
                }
            }
            HubUiAction::OpenDocs => {
                open_url("https://plumb3d.tnhc.dev/docs.html");
                self.ui_state.status_message =
                    "Opened Plumb 3D Docs Portal in browser.".to_string();
            }
            HubUiAction::Launch(bin_name, proj) => {
                if let Some(p) = &proj {
                    save_recent_project(p);
                }
                self.ui_state.status_message = launch_studio_app(bin_name, proj.as_deref());
            }
            HubUiAction::OpenFolder(path) => {
                open_containing_folder(&path);
                self.ui_state.status_message = "Opened project folder.".to_string();
            }
            HubUiAction::RenameProject(path, new_name) => match rename_project(&path, &new_name) {
                Ok(new_path) => {
                    self.refresh_projects();
                    self.ui_state.selected_project = Some(new_path);
                    self.ui_state.status_message = "Renamed project.".to_string();
                }
                Err(err) => self.ui_state.status_message = err,
            },
            HubUiAction::DeleteProject(path) => match delete_project(&path) {
                Ok(()) => {
                    self.refresh_projects();
                    self.ui_state.status_message = "Deleted project.".to_string();
                }
                Err(err) => self.ui_state.status_message = err,
            },
        }
    }

    fn render(&mut self) {
        let raw_input = self.egui_state.take_egui_input(&self.window);
        let mut emitted: Option<HubUiAction> = None;

        let full_output = self.egui_ctx.run(raw_input, |ctx| {
            emitted = draw_hub_ui(ctx, &mut self.ui_state);
        });

        if let Some(action) = emitted {
            self.handle_action(action);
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

        self.queue.submit(std::iter::once(encoder.finish()));
        frame.present();
    }
}

impl ApplicationHandler for HubApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_some() {
            return;
        }
        let window_attributes = Window::default_attributes()
            .with_title(concat!("Plumb Studio Hub v", env!("CARGO_PKG_VERSION")))
            .with_inner_size(winit::dpi::LogicalSize::new(960, 760));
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
