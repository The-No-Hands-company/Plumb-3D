//! Universal Multi-Kernel Geometry Bridge & Cross-Representation Conversion Engine
//!
//! Provides bidirectional 1-click conversion between all 7 modeling kernels in Plumb 3D:
//! BMesh Half-Edge, Corner-Table, Weiler Radial-Edge, Baumgart Winged-Edge,
//! Half-Face Polyhedral Cells, OpenVDB/NanoVDB Level Sets, and Nanite Meshlet DAGs.

use super::types::{BridgeAuditReport, BridgeOptions, KernelRepresentation};
use crate::corner_table::CornerTable;
use crate::half_face::{
    HalfFaceMesh, VolumetricBoundaryExtractor, VoronoiFractureConfig, VoronoiFractureEngine,
};
use crate::mesh::{Mesh, VertexKey};
use crate::meshlet::{MeshletDag, MeshletDagBuilder, MeshletDagConfig};
use crate::openvdb::{mesh_to_level_set, LevelSetConfig, NanoGridBuffer, VdbGrid};
use crate::radial_edge::{RadialEdgeMesh, WingedEdgeMesh};
use crate::subd_nurbs::{convert_mesh_to_nurbs_patches, BicubicNurbsPatch};

/// Unified container storing any of the 7 supported geometric representations
#[derive(Debug, Clone)]
pub enum BridgeContainer {
    BMesh(Mesh),
    CornerTable(CornerTable),
    WeilerRadialEdge(RadialEdgeMesh),
    BaumgartWingedEdge(WingedEdgeMesh),
    HalfFacePolyhedral(HalfFaceMesh),
    OpenVdb(VdbGrid),
    NanoVdb(NanoGridBuffer),
    MeshletDag(MeshletDag),
    NurbsPatches(Vec<BicubicNurbsPatch>),
}

impl BridgeContainer {
    pub fn representation(&self) -> KernelRepresentation {
        match self {
            Self::BMesh(_) => KernelRepresentation::BMeshHalfEdge,
            Self::CornerTable(_) => KernelRepresentation::CornerTable,
            Self::WeilerRadialEdge(_) => KernelRepresentation::WeilerRadialEdge,
            Self::BaumgartWingedEdge(_) => KernelRepresentation::BaumgartWingedEdge,
            Self::HalfFacePolyhedral(_) => KernelRepresentation::HalfFacePolyhedral,
            Self::OpenVdb(_) => KernelRepresentation::OpenVdbLevelSet,
            Self::NanoVdb(_) => KernelRepresentation::NanoVdbBuffer,
            Self::MeshletDag(_) => KernelRepresentation::MeshletDag,
            Self::NurbsPatches(_) => KernelRepresentation::TrimmedNurbs,
        }
    }
}

/// Central Universal Geometry Bridge conversion engine
pub struct UniversalGeometryBridge;

impl UniversalGeometryBridge {
    /// Convert an incoming 2-manifold BMesh into a target representation container
    #[must_use = "handle or propagate the result"]
    pub fn convert_bmesh_to_container(
        mesh: &Mesh,
        target_rep: KernelRepresentation,
        options: &BridgeOptions,
    ) -> Result<BridgeContainer, String> {
        if mesh.vertices.is_empty() || mesh.faces.is_empty() {
            return Err("Cannot convert empty mesh with zero vertices or faces".to_string());
        }

        match target_rep {
            KernelRepresentation::BMeshHalfEdge => Ok(BridgeContainer::BMesh(mesh.clone())),
            KernelRepresentation::CornerTable => {
                let ct = CornerTable::from_mesh(mesh);
                Ok(BridgeContainer::CornerTable(ct))
            }
            KernelRepresentation::WeilerRadialEdge => {
                let radial = RadialEdgeMesh::from_mesh(mesh);
                Ok(BridgeContainer::WeilerRadialEdge(radial))
            }
            KernelRepresentation::BaumgartWingedEdge => {
                let winged = WingedEdgeMesh::from_mesh(mesh);
                Ok(BridgeContainer::BaumgartWingedEdge(winged))
            }
            KernelRepresentation::HalfFacePolyhedral => {
                let config = VoronoiFractureConfig {
                    cell_count: 6,
                    distribution: crate::half_face::SeedDistribution::Uniform,
                    random_seed: 42,
                    explosion_distance: 0.0,
                };
                let half_face = VoronoiFractureEngine::fracture_mesh(mesh, config);
                Ok(BridgeContainer::HalfFacePolyhedral(half_face))
            }
            KernelRepresentation::OpenVdbLevelSet => {
                let config = LevelSetConfig {
                    voxel_size: options.voxel_size,
                    half_width_voxels: options.narrow_band_voxels,
                };
                let grid = mesh_to_level_set(mesh, config);
                Ok(BridgeContainer::OpenVdb(grid))
            }
            KernelRepresentation::NanoVdbBuffer => {
                let config = LevelSetConfig {
                    voxel_size: options.voxel_size,
                    half_width_voxels: options.narrow_band_voxels,
                };
                let grid = mesh_to_level_set(mesh, config);
                let nano = NanoGridBuffer::from_vdb_grid(&grid);
                Ok(BridgeContainer::NanoVdb(nano))
            }
            KernelRepresentation::MeshletDag => {
                let config = MeshletDagConfig::default();
                let dag = MeshletDagBuilder::build_from_mesh(mesh, config);
                Ok(BridgeContainer::MeshletDag(dag))
            }
            KernelRepresentation::TrimmedNurbs => {
                let patches = convert_mesh_to_nurbs_patches(mesh);
                Ok(BridgeContainer::NurbsPatches(patches))
            }
        }
    }

    /// Convert any concrete representation container back into a standard 2-manifold BMesh
    #[must_use = "handle or propagate the result"]
    pub fn convert_container_to_bmesh(
        container: &BridgeContainer,
        options: &BridgeOptions,
    ) -> Result<Mesh, String> {
        match container {
            BridgeContainer::BMesh(m) => Ok(m.clone()),
            BridgeContainer::CornerTable(ct) => Ok(ct.to_mesh()),
            BridgeContainer::WeilerRadialEdge(radial) => {
                if options.unzip_non_manifold {
                    let shells = radial.split_to_manifold_shells();
                    if shells.is_empty() {
                        radial.to_mesh()
                    } else {
                        // Merge first or all shells
                        let mut merged = shells[0].clone();
                        for shell in &shells[1..] {
                            let mut vk_map = std::collections::HashMap::new();
                            for (vk, v) in &shell.vertices {
                                let new_vk = merged.add_vertex(v.position);
                                vk_map.insert(vk, new_vk);
                            }
                            for fk in shell.faces.keys() {
                                let f_verts = shell.face_vertices(fk);
                                let mapped: Vec<VertexKey> =
                                    f_verts.iter().map(|k| vk_map[k]).collect();
                                let _ = merged.add_face(&mapped);
                            }
                        }
                        merged.update_normals();
                        Ok(merged)
                    }
                } else {
                    radial.to_mesh()
                }
            }
            BridgeContainer::BaumgartWingedEdge(winged) => winged.to_mesh(),
            BridgeContainer::HalfFacePolyhedral(hf) => {
                let boundary = VolumetricBoundaryExtractor::extract_boundary_bmesh(hf);
                Ok(boundary)
            }
            BridgeContainer::OpenVdb(grid) => {
                let remeshed = grid.extract_isosurface(0.0);
                if remeshed.faces.is_empty() {
                    return Err("OpenVDB isosurface extraction produced zero faces".to_string());
                }
                Ok(remeshed)
            }
            BridgeContainer::NanoVdb(nano) => {
                let grid = nano.to_vdb_grid();
                let remeshed = grid.extract_isosurface(0.0);
                if remeshed.faces.is_empty() {
                    return Err("NanoVDB isosurface extraction produced zero faces".to_string());
                }
                Ok(remeshed)
            }
            BridgeContainer::MeshletDag(dag) => {
                if dag.positions.is_empty() {
                    return Err("Meshlet DAG does not contain vertex position data for boundary reconstruction".to_string());
                }
                let mut mesh = Mesh::new();
                let mut idx_to_vk = std::collections::HashMap::new();

                if let Some(level0) = dag.levels.first() {
                    for &node_id in &level0.node_ids {
                        let meshlet = &dag.nodes[node_id as usize].meshlet;
                        for tri in &meshlet.triangles {
                            let g0 = meshlet.vertices[tri[0] as usize] as usize;
                            let g1 = meshlet.vertices[tri[1] as usize] as usize;
                            let g2 = meshlet.vertices[tri[2] as usize] as usize;

                            if g0 < dag.positions.len()
                                && g1 < dag.positions.len()
                                && g2 < dag.positions.len()
                            {
                                let v0 = *idx_to_vk
                                    .entry(g0)
                                    .or_insert_with(|| mesh.add_vertex(dag.positions[g0]));
                                let v1 = *idx_to_vk
                                    .entry(g1)
                                    .or_insert_with(|| mesh.add_vertex(dag.positions[g1]));
                                let v2 = *idx_to_vk
                                    .entry(g2)
                                    .or_insert_with(|| mesh.add_vertex(dag.positions[g2]));

                                if v0 != v1 && v1 != v2 && v2 != v0 {
                                    let _ = mesh.add_face(&[v0, v1, v2]);
                                }
                            }
                        }
                    }
                }
                mesh.update_normals();
                Ok(mesh)
            }
            BridgeContainer::NurbsPatches(patches) => {
                let mut mesh = Mesh::new();
                let subs = options.nurbs_tessellation_subdivisions.clamp(2, 32);

                for patch in patches {
                    let mut grid_vks = vec![vec![None; subs + 1]; subs + 1];
                    for i in 0..=subs {
                        let u = i as f32 / subs as f32;
                        for j in 0..=subs {
                            let v = j as f32 / subs as f32;
                            let pt = patch.evaluate(u, v);
                            let vk = mesh.add_vertex(pt);
                            grid_vks[i][j] = Some(vk);
                        }
                    }

                    for i in 0..subs {
                        for j in 0..subs {
                            if let (Some(v00), Some(v10), Some(v11), Some(v01)) = (
                                grid_vks[i][j],
                                grid_vks[i + 1][j],
                                grid_vks[i + 1][j + 1],
                                grid_vks[i][j + 1],
                            ) {
                                let _ = mesh.add_face(&[v00, v10, v11, v01]);
                            }
                        }
                    }
                }

                mesh.update_normals();
                Ok(mesh)
            }
        }
    }

    /// End-to-end conversion between ANY two representations, returning the target mesh and an audit report
    #[must_use = "handle or propagate the result"]
    pub fn convert_and_audit(
        source_mesh: &Mesh,
        source_rep: KernelRepresentation,
        target_rep: KernelRepresentation,
        options: &BridgeOptions,
    ) -> Result<(Mesh, BridgeAuditReport), String> {
        let container = Self::convert_bmesh_to_container(source_mesh, target_rep, options)?;
        let target_mesh = Self::convert_container_to_bmesh(&container, options)?;
        let audit = Self::audit_conversion(source_mesh, &target_mesh, source_rep, target_rep);
        Ok((target_mesh, audit))
    }

    /// Compute verification audit report between pre-conversion and post-conversion meshes
    pub fn audit_conversion(
        before: &Mesh,
        after: &Mesh,
        src: KernelRepresentation,
        dst: KernelRepresentation,
    ) -> BridgeAuditReport {
        let v_src = before.vertices.len();
        let f_src = before.faces.len();
        let _e_src = before.edges.len();

        let v_dst = after.vertices.len();
        let f_dst = after.faces.len();
        let e_dst = after.edges.len();

        let euler = v_dst as i32 - e_dst as i32 + f_dst as i32;
        let is_manifold = after.check_manifold().is_2_manifold;

        let vertex_ratio = if v_src > 0 {
            (v_dst as f32 / v_src as f32).min(1.0)
        } else {
            1.0
        };

        let fidelity = if is_manifold && f_dst > 0 {
            0.8 + 0.2 * vertex_ratio
        } else if f_dst > 0 {
            0.7
        } else {
            0.0
        };

        let src_bytes = src.memory_bytes_per_triangle();
        let dst_bytes = dst.memory_bytes_per_triangle();
        let mem_reduction = if src_bytes > dst_bytes {
            ((src_bytes - dst_bytes) as f32 / src_bytes as f32) * 100.0
        } else {
            -(((dst_bytes - src_bytes) as f32 / src_bytes as f32) * 100.0)
        };

        BridgeAuditReport {
            source_rep: src,
            target_rep: dst,
            source_vertex_count: v_src,
            target_vertex_count: v_dst,
            source_face_count: f_src,
            target_face_count: f_dst,
            euler_characteristic: euler,
            is_manifold,
            topological_fidelity: fidelity,
            memory_reduction_percent: mem_reduction,
        }
    }
}
