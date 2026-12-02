use crate::camera::ViewportCamera;
use crate::gizmo::{GizmoAxis, GizmoMode};
use crate::renderer::{ModelUniform, ViewportRenderer};
use bytemuck;
use core_math::{Mat4, Quat, Vec3};
use geo_kernel::GpuVertex;
use wgpu::util::DeviceExt;

/// Holds the solid shaded triangle geometry and crisp accent line geometry for a 3D gizmo.
struct GizmoGeometry {
    solid: Vec<GpuVertex>,
    lines: Vec<GpuVertex>,
}

fn push_tri(verts: &mut Vec<GpuVertex>, p0: Vec3, p1: Vec3, p2: Vec3, n: Vec3, color: [f32; 4]) {
    let normal = n.to_array();
    for p in [p0, p1, p2] {
        verts.push(GpuVertex {
            position: p.to_array(),
            normal,
            uv: [0.0; 2],
            color,
        });
    }
}

fn push_line(verts: &mut Vec<GpuVertex>, p0: Vec3, p1: Vec3, color: [f32; 4]) {
    for p in [p0, p1] {
        verts.push(GpuVertex {
            position: p.to_array(),
            normal: [0.0; 3],
            uv: [0.0; 2],
            color,
        });
    }
}

fn build_gizmo_geometry(
    camera: &ViewportCamera,
    origin: Vec3,
    orientation: Quat,
    mode: GizmoMode,
    active_axis: Option<GizmoAxis>,
) -> GizmoGeometry {
    let dist = (camera.eye_position() - origin).length().max(0.1);
    let scale = (dist * 0.16).clamp(0.4, 30.0);
    let len = scale;

    let c_active = [1.0_f32, 0.92, 0.23, 1.0];
    let c_x = if active_axis == Some(GizmoAxis::X) {
        c_active
    } else {
        [0.96, 0.26, 0.21, 1.0]
    };
    let c_y = if active_axis == Some(GizmoAxis::Y) {
        c_active
    } else {
        [0.24, 0.84, 0.38, 1.0]
    };
    let c_z = if active_axis == Some(GizmoAxis::Z) {
        c_active
    } else {
        [0.18, 0.52, 0.98, 1.0]
    };
    let c_xy = if active_axis == Some(GizmoAxis::XY) {
        [1.0, 0.92, 0.23, 0.72]
    } else {
        [0.18, 0.52, 0.98, 0.38]
    };
    let c_xz = if active_axis == Some(GizmoAxis::XZ) {
        [1.0, 0.92, 0.23, 0.72]
    } else {
        [0.24, 0.84, 0.38, 0.38]
    };
    let c_yz = if active_axis == Some(GizmoAxis::YZ) {
        [1.0, 0.92, 0.23, 0.72]
    } else {
        [0.96, 0.26, 0.21, 0.38]
    };
    let c_screen = if active_axis == Some(GizmoAxis::Screen) {
        c_active
    } else {
        [0.92, 0.94, 0.97, 0.95]
    };

    let mut solid = Vec::with_capacity(2048);
    let mut lines = Vec::with_capacity(256);

    // Center screen-space drag ring + subtle center hub
    let center_radius = 0.095 * scale;
    append_circle_ring(
        &mut lines,
        origin,
        camera.right(),
        camera.up(),
        center_radius,
        24,
        c_screen,
    );

    let ax_x = orientation * Vec3::X;
    let ax_y = orientation * Vec3::Y;
    let ax_z = orientation * Vec3::Z;

    match mode {
        GizmoMode::Translate => {
            let shaft_r = 0.022 * scale;
            let cone_r = 0.072 * scale;
            let shaft_end = 0.78 * len;
            let tip_end = 1.05 * len;

            for (dir, u, v, col) in [
                (ax_x, ax_y, ax_z, c_x),
                (ax_y, ax_z, ax_x, c_y),
                (ax_z, ax_x, ax_y, c_z),
            ] {
                append_solid_cylinder(
                    &mut solid,
                    origin + dir * (0.08 * len),
                    origin + dir * shaft_end,
                    u,
                    v,
                    shaft_r,
                    12,
                    col,
                );
                append_solid_cone(
                    &mut solid,
                    origin + dir * shaft_end,
                    origin + dir * tip_end,
                    u,
                    v,
                    cone_r,
                    16,
                    col,
                );
            }

            // Solid center hub
            append_solid_cube(&mut solid, origin, orientation, 0.042 * scale, c_screen);

            // Translucent shaded planar handle quads + crisp border outlines
            let p_off = 0.30 * len;
            let p_sz = 0.18 * len;
            for (u_axis, v_axis, fill_col, border_col) in [
                (ax_x, ax_y, c_xy, c_z),
                (ax_x, ax_z, c_xz, c_y),
                (ax_y, ax_z, c_yz, c_x),
            ] {
                let p0 = origin + u_axis * p_off + v_axis * p_off;
                let p1 = p0 + u_axis * p_sz;
                let p2 = p1 + v_axis * p_sz;
                let p3 = p0 + v_axis * p_sz;
                let n = u_axis.cross(v_axis).normalize_or_zero();
                append_solid_quad(&mut solid, p0, p1, p2, p3, n, fill_col);
                let mut edge_col = border_col;
                edge_col[3] = 0.9;
                push_line(&mut lines, p0, p1, edge_col);
                push_line(&mut lines, p1, p2, edge_col);
                push_line(&mut lines, p2, p3, edge_col);
                push_line(&mut lines, p3, p0, edge_col);
            }
        }
        GizmoMode::Rotate => {
            let major_r = len * 0.95;
            let tube_r = 0.020 * scale;
            let major_segs = 48;
            let minor_segs = 8;

            append_solid_torus(
                &mut solid,
                origin,
                ax_y,
                ax_z,
                major_r,
                tube_r,
                major_segs,
                minor_segs,
                c_x,
            );
            append_solid_torus(
                &mut solid,
                origin,
                ax_x,
                ax_z,
                major_r,
                tube_r,
                major_segs,
                minor_segs,
                c_y,
            );
            append_solid_torus(
                &mut solid,
                origin,
                ax_x,
                ax_y,
                major_r,
                tube_r,
                major_segs,
                minor_segs,
                c_z,
            );

            // Outer camera-facing screen rotation ring
            append_circle_ring(
                &mut lines,
                origin,
                camera.right(),
                camera.up(),
                major_r * 1.15,
                56,
                if active_axis == Some(GizmoAxis::Screen) {
                    c_active
                } else {
                    [0.85, 0.88, 0.94, 0.7]
                },
            );
        }
        GizmoMode::Scale => {
            let shaft_r = 0.020 * scale;
            let box_half = 0.062 * scale;
            let shaft_end = 0.86 * len;
            let tip_center = 0.92 * len;

            for (dir, u, v, col) in [
                (ax_x, ax_y, ax_z, c_x),
                (ax_y, ax_z, ax_x, c_y),
                (ax_z, ax_x, ax_y, c_z),
            ] {
                append_solid_cylinder(
                    &mut solid,
                    origin + dir * (0.08 * len),
                    origin + dir * shaft_end,
                    u,
                    v,
                    shaft_r,
                    12,
                    col,
                );
                append_solid_cube(&mut solid, origin + dir * tip_center, orientation, box_half, col);
            }

            // Center uniform scale cube
            append_solid_cube(&mut solid, origin, orientation, box_half * 0.95, c_screen);
        }
    }

    GizmoGeometry { solid, lines }
}

impl ViewportRenderer {
    /// Render 3D Coordinate Axis Transform Gizmo with solid shaded 3D cones, shafts,
    /// rotation torus rings, scale cubes, and translucent planar handle quads.
    pub fn render_gizmo(
        &self,
        target_view: &wgpu::TextureView,
        depth_view: &wgpu::TextureView,
        camera: &ViewportCamera,
        origin: Vec3,
        orientation: Quat,
        mode: GizmoMode,
        active_axis: Option<GizmoAxis>,
    ) {
        let geom = build_gizmo_geometry(camera, origin, orientation, mode, active_axis);
        if geom.solid.is_empty() && geom.lines.is_empty() {
            return;
        }

        let solid_buf = (!geom.solid.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Solid Gizmo Vertices"),
                    contents: bytemuck::cast_slice(&geom.solid),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let line_buf = (!geom.lines.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Line Gizmo Vertices"),
                    contents: bytemuck::cast_slice(&geom.lines),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });

        let model_data = ModelUniform {
            model: Mat4::IDENTITY.to_cols_array(),
            color: [1.0, 1.0, 1.0, 1.0],
            material: [0.0, 1.0, 0.0, 0.0],
        };
        let m_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Gizmo Model Buffer"),
                contents: bytemuck::bytes_of(&model_data),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let m_bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Gizmo Model Bind Group"),
            layout: &self.model_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: m_buf.as_entire_binding(),
            }],
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Gizmo Encoder"),
            });

        {
            // Clear depth at the start of the gizmo pass so the gizmo renders on top of scene
            // geometry while its own 3D cones/shafts/rings depth-sort cleanly against each other.
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Gizmo Pass"),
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
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            if let Some(ref s_buf) = solid_buf {
                pass.set_pipeline(&self.gizmo_solid_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &m_bind, &[]);
                pass.set_vertex_buffer(0, s_buf.slice(..));
                pass.draw(0..geom.solid.len() as u32, 0..1);
            }

            if let Some(ref l_buf) = line_buf {
                pass.set_pipeline(&self.gizmo_pipeline);
                pass.set_bind_group(0, &self.camera_bind_group, &[]);
                pass.set_bind_group(1, &m_bind, &[]);
                pass.set_vertex_buffer(0, l_buf.slice(..));
                pass.draw(0..geom.lines.len() as u32, 0..1);
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
    }
}

fn append_solid_cylinder(
    verts: &mut Vec<GpuVertex>,
    start: Vec3,
    end: Vec3,
    u: Vec3,
    v: Vec3,
    radius: f32,
    segs: usize,
    color: [f32; 4],
) {
    for i in 0..segs {
        let th0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let th1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let n0 = (u * th0.cos() + v * th0.sin()).normalize_or_zero();
        let n1 = (u * th1.cos() + v * th1.sin()).normalize_or_zero();
        let n_avg = (n0 + n1).normalize_or_zero();

        let a0 = start + n0 * radius;
        let a1 = start + n1 * radius;
        let b0 = end + n0 * radius;
        let b1 = end + n1 * radius;
        push_tri(verts, a0, a1, b1, n_avg, color);
        push_tri(verts, a0, b1, b0, n_avg, color);
    }
}

fn append_solid_cone(
    verts: &mut Vec<GpuVertex>,
    base_center: Vec3,
    tip: Vec3,
    u: Vec3,
    v: Vec3,
    radius: f32,
    segs: usize,
    color: [f32; 4],
) {
    let axis = (tip - base_center).normalize_or_zero();
    for i in 0..segs {
        let th0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let th1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let p0 = base_center + (u * th0.cos() + v * th0.sin()) * radius;
        let p1 = base_center + (u * th1.cos() + v * th1.sin()) * radius;

        let side_n = (p1 - p0).cross(tip - p0).normalize_or_zero();
        push_tri(verts, p0, p1, tip, side_n, color);
        push_tri(verts, base_center, p1, p0, -axis, color);
    }
}

#[allow(clippy::too_many_arguments)]
fn append_solid_torus(
    verts: &mut Vec<GpuVertex>,
    center: Vec3,
    u_axis: Vec3,
    v_axis: Vec3,
    major_r: f32,
    tube_r: f32,
    major_segs: usize,
    minor_segs: usize,
    color: [f32; 4],
) {
    let ring_normal = u_axis.cross(v_axis).normalize_or_zero();
    for i in 0..major_segs {
        let a0 = (i as f32 / major_segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / major_segs as f32) * std::f32::consts::TAU;
        let rad0 = u_axis * a0.cos() + v_axis * a0.sin();
        let rad1 = u_axis * a1.cos() + v_axis * a1.sin();
        let c0 = center + rad0 * major_r;
        let c1 = center + rad1 * major_r;

        for j in 0..minor_segs {
            let b0 = (j as f32 / minor_segs as f32) * std::f32::consts::TAU;
            let b1 = ((j + 1) as f32 / minor_segs as f32) * std::f32::consts::TAU;

            let off00 = rad0 * b0.cos() + ring_normal * b0.sin();
            let off01 = rad0 * b1.cos() + ring_normal * b1.sin();
            let off10 = rad1 * b0.cos() + ring_normal * b0.sin();
            let off11 = rad1 * b1.cos() + ring_normal * b1.sin();

            let p00 = c0 + off00 * tube_r;
            let p01 = c0 + off01 * tube_r;
            let p10 = c1 + off10 * tube_r;
            let p11 = c1 + off11 * tube_r;
            let n = (off00 + off11).normalize_or_zero();
            push_tri(verts, p00, p10, p11, n, color);
            push_tri(verts, p00, p11, p01, n, color);
        }
    }
}

fn append_solid_quad(
    verts: &mut Vec<GpuVertex>,
    p0: Vec3,
    p1: Vec3,
    p2: Vec3,
    p3: Vec3,
    normal: Vec3,
    color: [f32; 4],
) {
    push_tri(verts, p0, p1, p2, normal, color);
    push_tri(verts, p0, p2, p3, normal, color);
}

fn append_solid_cube(
    verts: &mut Vec<GpuVertex>,
    center: Vec3,
    orientation: Quat,
    half: f32,
    color: [f32; 4],
) {
    let corners = [
        center + orientation * Vec3::new(-half, -half, -half),
        center + orientation * Vec3::new(half, -half, -half),
        center + orientation * Vec3::new(half, half, -half),
        center + orientation * Vec3::new(-half, half, -half),
        center + orientation * Vec3::new(-half, -half, half),
        center + orientation * Vec3::new(half, -half, half),
        center + orientation * Vec3::new(half, half, half),
        center + orientation * Vec3::new(-half, half, half),
    ];
    let faces = [
        ([0, 3, 2, 1], -Vec3::Z),
        ([4, 5, 6, 7], Vec3::Z),
        ([0, 1, 5, 4], -Vec3::Y),
        ([3, 7, 6, 2], Vec3::Y),
        ([0, 4, 7, 3], -Vec3::X),
        ([1, 2, 6, 5], Vec3::X),
    ];
    for (idx, local_n) in faces {
        let n = orientation * local_n;
        append_solid_quad(
            verts,
            corners[idx[0]],
            corners[idx[1]],
            corners[idx[2]],
            corners[idx[3]],
            n,
            color,
        );
    }
}

fn append_circle_ring(
    verts: &mut Vec<GpuVertex>,
    center: Vec3,
    u_axis: Vec3,
    v_axis: Vec3,
    radius: f32,
    segments: usize,
    color: [f32; 4],
) {
    for i in 0..segments {
        let th0 = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let th1 = ((i + 1) as f32 / segments as f32) * std::f32::consts::TAU;
        let p0 = center + u_axis * (th0.cos() * radius) + v_axis * (th0.sin() * radius);
        let p1 = center + u_axis * (th1.cos() * radius) + v_axis * (th1.sin() * radius);
        push_line(verts, p0, p1, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solid_3d_gizmo_geometry_has_triangles_and_normals_for_all_modes() {
        let cam = ViewportCamera::default();
        for mode in [GizmoMode::Translate, GizmoMode::Rotate, GizmoMode::Scale] {
            let geom = build_gizmo_geometry(&cam, Vec3::ZERO, Quat::IDENTITY, mode, Some(GizmoAxis::X));
            assert!(
                geom.solid.len() >= 100 && geom.solid.len() % 3 == 0,
                "{:?} should produce non-empty TriangleList vertices",
                mode
            );
            assert!(
                geom.solid
                    .iter()
                    .all(|v| Vec3::from_array(v.normal).length_squared() > 0.1),
                "{:?} solid gizmo vertices should have non-zero shading normals",
                mode
            );
            assert_eq!(geom.lines.len() % 2, 0);
        }
    }
}
