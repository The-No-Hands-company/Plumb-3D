use crate::camera::ViewportCamera;
use crate::gaussian_pipeline::{GaussianParamsUniform, GaussianPipeline, GpuGaussianCloud};
use crate::renderer::ViewportRenderer;

impl ViewportRenderer {
    /// Creates the Gaussian Splat rendering pipeline configured for the current device and surface format
    pub fn create_gaussian_pipeline(
        &self,
        surface_format: wgpu::TextureFormat,
    ) -> GaussianPipeline {
        GaussianPipeline::new(&self.device, surface_format, &self.camera_bind_group_layout)
    }

    /// Renders 3D Gaussian Splatting clouds directly into the viewport
    ///
    /// Performs depth testing against opaque geometry from the main geometry pass
    /// (so CAD solids and BMesh polygons occlude splats behind them)
    /// and accumulates radiance with back-to-front alpha compositing.
    pub fn render_gaussian_splats(
        &self,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        gaussian_pipeline: &GaussianPipeline,
        camera: &ViewportCamera,
        clouds: &[&GpuGaussianCloud],
        splat_scale: f32,
        opacity_scale: f32,
        viewport_width: f32,
        viewport_height: f32,
    ) {
        if clouds.is_empty() {
            return;
        }

        let w = viewport_width.max(1.0);
        let h = viewport_height.max(1.0);

        // Focal length calculation from camera vertical field of view
        let half_fovy = camera.fov_y * 0.5;
        let fy = (h * 0.5) / half_fovy.tan().max(1e-4);
        let fx = fy; // Square pixel aspect ratio

        let params = GaussianParamsUniform {
            viewport_size: [w, h],
            focal_length: [fx, fy],
            splat_scale: splat_scale.clamp(0.01, 10.0),
            opacity_scale: opacity_scale.clamp(0.01, 10.0),
            pad: [0.0; 2],
        };

        self.queue.write_buffer(
            &gaussian_pipeline.params_buffer,
            0,
            bytemuck::bytes_of(&params),
        );

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Gaussian Splats Encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Gaussian Splats Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            pass.set_pipeline(&gaussian_pipeline.pipeline);
            pass.set_bind_group(0, &self.camera_bind_group, &[]);
            pass.set_bind_group(1, &gaussian_pipeline.params_bind_group, &[]);
            pass.set_vertex_buffer(0, gaussian_pipeline.quad_vertex_buffer.slice(..));
            pass.set_index_buffer(
                gaussian_pipeline.quad_index_buffer.slice(..),
                wgpu::IndexFormat::Uint32,
            );

            for cloud in clouds {
                if cloud.splat_count > 0 {
                    pass.set_vertex_buffer(1, cloud.instance_buffer.slice(..));
                    pass.draw_indexed(0..6, 0, 0..cloud.splat_count);
                }
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
    }
}
