//! Geometric Kernel Benchmark Suite & Telemetry
//!
//! Evaluates computational execution speed, throughput, and latency
//! across core CAD modeling engines:
//! - BMesh Half-Edge Mesh Synthesis
//! - FEA Linear Elasticity Solvers
//! - CAM Toolpath Motion Planning
//! - SIMP Topology Optimization Iterations

use core_math::Vec3;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::cam::{generate_facing_toolpath, CamOpSettings, CncTool};
use crate::fea::{FeaConfig, FeaSolver, TetMesh};
use crate::generative::{SimpOptimizer, TopologyOptimizationConfig};
use crate::primitives::create_cube;

/// Performance Benchmark Metrics for a CAD subsystem
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubsystemBenchmarkMetric {
    /// Name of the subsystem
    pub name: String,
    /// Execution time in microseconds
    pub duration_us: u64,
    /// Operations or elements per second
    pub throughput: f64,
    /// Human-readable throughput unit (e.g. "elements/sec", "polygons/sec")
    pub throughput_unit: String,
    /// Passed performance threshold (e.g. < 500ms)
    pub passed_sla: bool,
}

/// Comprehensive CAD Kernel Benchmark Suite Result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CadBenchmarkReport {
    /// Benchmark execution timestamp or run ID
    pub run_id: usize,
    /// Individual subsystem benchmarks
    pub metrics: Vec<SubsystemBenchmarkMetric>,
    /// Overall composite score (higher is better)
    pub composite_score: u32,
    /// Total benchmark execution duration in milliseconds
    pub total_duration_ms: f32,
}

/// Run full telemetry benchmark suite across all geometric kernel domains
pub fn run_kernel_benchmarks() -> CadBenchmarkReport {
    let start_total = Instant::now();
    let mut metrics = Vec::new();

    // 1. Benchmark: Mesh Primitive & BMesh Half-Edge Generation
    let t0 = Instant::now();
    let cube = create_cube(1.0);
    let prim_us = t0.elapsed().as_micros() as u64;
    let prim_tp = if prim_us > 0 {
        6.0 / (prim_us as f64 * 1e-6)
    } else {
        1e6
    };
    metrics.push(SubsystemBenchmarkMetric {
        name: "BMesh Mesh Synthesis".into(),
        duration_us: prim_us,
        throughput: prim_tp,
        throughput_unit: "faces/sec".into(),
        passed_sla: prim_us < 10_000,
    });

    // 2. Benchmark: FEA Linear Elasticity Sparse PCG Solver
    let t0 = Instant::now();
    let tet_mesh = TetMesh::from_surface_mesh(&cube);
    let fea_cfg = FeaConfig::default();
    let _fea_res = FeaSolver::solve(&tet_mesh, &fea_cfg);
    let fea_us = t0.elapsed().as_micros() as u64;
    let fea_tp = if fea_us > 0 {
        tet_mesh.elements.len() as f64 / (fea_us as f64 * 1e-6)
    } else {
        1e5
    };
    metrics.push(SubsystemBenchmarkMetric {
        name: "FEA PCG Linear Elasticity".into(),
        duration_us: fea_us,
        throughput: fea_tp,
        throughput_unit: "tets/sec".into(),
        passed_sla: fea_us < 100_000,
    });

    // 3. Benchmark: CAM 3-Axis Toolpath Motion Planning
    let t0 = Instant::now();
    let tool = CncTool::flat_endmill(1, 6.0, 2, 10000.0, 800.0);
    let op = CamOpSettings::facing(0.0, -2.0, 6.0);
    let stock_min = Vec3::new(-10.0, -10.0, -2.0);
    let stock_max = Vec3::new(10.0, 10.0, 0.0);
    let tp = generate_facing_toolpath(stock_min, stock_max, -2.0, &tool, &op);
    let cam_us = t0.elapsed().as_micros() as u64;
    let cam_tp = if cam_us > 0 {
        tp.points.len() as f64 / (cam_us as f64 * 1e-6)
    } else {
        1e6
    };
    metrics.push(SubsystemBenchmarkMetric {
        name: "CAM 3-Axis Toolpath Planner".into(),
        duration_us: cam_us,
        throughput: cam_tp,
        throughput_unit: "moves/sec".into(),
        passed_sla: cam_us < 50_000,
    });

    // 4. Benchmark: SIMP Topology Optimization Filter & OC Step
    let t0 = Instant::now();
    let simp_cfg = TopologyOptimizationConfig {
        target_volume_fraction: 0.5,
        penalization_power: 3.0,
        filter_radius_mm: 0.3,
        max_iterations: 2,
        move_limit: 0.2,
        ..Default::default()
    };
    let _simp_res = SimpOptimizer::optimize(&tet_mesh, &fea_cfg, &simp_cfg);
    let simp_us = t0.elapsed().as_micros() as u64;
    let simp_tp = if simp_us > 0 {
        tet_mesh.elements.len() as f64 / (simp_us as f64 * 1e-6)
    } else {
        1e5
    };
    metrics.push(SubsystemBenchmarkMetric {
        name: "SIMP Topology Optimization".into(),
        duration_us: simp_us,
        throughput: simp_tp,
        throughput_unit: "elements/sec".into(),
        passed_sla: simp_us < 150_000,
    });

    let total_duration_ms = start_total.elapsed().as_secs_f32() * 1000.0;

    // Composite performance score calculation
    let mut composite = 1000u32;
    for m in &metrics {
        if !m.passed_sla {
            composite = composite.saturating_sub(150);
        }
    }
    composite = composite.saturating_add((1000.0 / total_duration_ms.max(1.0)) as u32 * 10);

    CadBenchmarkReport {
        run_id: 1,
        metrics,
        composite_score: composite,
        total_duration_ms,
    }
}
