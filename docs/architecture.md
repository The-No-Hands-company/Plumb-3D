# Plumb 3D — System Architecture & Topology

## 1. System Overview

Plumb 3D is engineered as a decoupled, multi-crate workspace in 100% Safe Pure Rust. The system strictly isolates domain algorithms from UI presentation and graphics rendering.

```
                    ┌───────────────────────────┐
                    │       crates/app          │  Application shell & UI
                    └──────┬─────────────┬──────┘
                           │             │
              ┌────────────▼──┐       ┌──▼────────────────┐
              │ graph-engine  │       │  render-viewport  │  Viewport & WGPU
              └──────┬────────┘       └──┬────────────────┘
                     │                   │
         ┌───────────▼─────────┐         │
         │     geo-kernel      │◄────────┘  2-Manifold BMesh & Math
         └───────────┬─────────┘
                     │
         ┌───────────▼─────────┐
         │     core-math       │  Vector math, Rays, Transforms
         └─────────────────────┘
```

## 2. Workspace Crates & Responsibilities

| Crate | Responsibility | Dependencies |
| :--- | :--- | :--- |
| `crates/core-math` | Primitive types (`Vec2`, `Vec3`, `Quat`, `Mat4`, `Ray`, `Aabb`). | `glam` |
| `crates/geo-kernel` | 2-Manifold Half-Edge BMesh data structure, Euler operators, BSP CSG booleans, subdivision, bevel, and file I/O (STL, OBJ, PLY, glTF). | `core-math` |
| `crates/graph-engine` | Maya-style DAG scene hierarchy, transforms, modifier evaluation stack, animation tracks, and rigid body dynamics. | `core-math`, `geo-kernel` |
| `crates/geo-nodes` | Procedural node graph with type-checked sockets (Geometry, Float, Vector, Matrix). | `core-math`, `geo-kernel` |
| `crates/render-viewport` | Hardware-accelerated viewport rendering with WGPU (forward pass, depth-stencil, grid, gizmos, wireframe). | `core-math`, `wgpu` |
| `crates/render-pathtracer` | Multi-threaded CPU Monte Carlo path tracer with SAH BVH trees, thin-lens optics, and Principled BSDF. | `core-math`, `geo-kernel`, `rayon` |
| `crates/app` | Desktop entry point, egui user interface, interaction modals, autosave, and native dialogs. | All workspace crates |

## 3. Core Architectural Guarantees

1. **Topological Invariant ($V - E + F = 2$)**: All half-edges maintain reciprocal twins. Non-manifold configurations are rejected at the kernel boundary.
2. **Zero Ambient Files**: All build, test, and package workflows are orchestrated via `scripts/`.
3. **Deterministic Memory Safety**: Zero `unsafe` blocks. Memory allocations use RAII and pre-allocated buffers.
4. **Mechanical Guardrails**: Workspace builds enforce zero warnings under `cargo clippy -- -D warnings`.

## 4. Geometric Kernel Subsystem Architecture (`crates/geo-kernel`)

The geometric kernel is organized into modular mathematical engines:

| Module | Responsibility & Core Algorithms |
| :--- | :--- |
| `mesh/` | 2-Manifold BMesh Half-Edge core (`Vertex`, `Edge`, `HalfEdge`, `Face`), Euler operators, edge flips, and quad/ngon tessellation. |
| `sketch/` | 2D parametric constraint sketcher on 3D workplanes (Points, Lines, Circles, Arcs) with geometric distance and angular constraint solver. |
| `trimmed_nurbs/` | Analytic Rational B-Spline surfaces, 2D UV trimming curve loops, and marching Surface-Surface Intersection (SSI) engine. |
| `diagnostics/` | Class-A surface inspection: screen-space Gaussian & Mean curvature heatmaps, dynamic Zebra reflection striping, $G^0/G^1/G^2$ seam analysis, and porcupine curvature combs. |
| `operators/` | Advanced B-Rep operations: variable-radius rolling-ball & chordal fillets, Coons/Gordon $N$-sided boundary patch filler, solid shell hollowing & thickening, push-pull carving, and coplanar polygon inscriber. |
| `assembly/` | Multi-body CAD kinematics: `MateConnector` coordinate frames, 7 kinematic joint types (Revolute, Prismatic, Concentric, Cylindrical, Gear, Fixed), Separating Axis Theorem (SAT) 3D interference clash detection, and exploded view sequencer. |
| `drafting/` | Technical 2D drafting: First & Third angle orthographic camera projections, analytical vector Hidden Line Removal (HLR), ASME Y14.5 GD&T feature control frames, and DXF / SVG sheet exporters. |
| `sheet_metal/` | DIN 6935 K-factor bend deduction engine, parametric base & edge flanges, 1-click flat pattern unfolding, and multi-layer CNC DXF (`OUTER_CUT`, `BEND_UP`, `BEND_DOWN`) + SVG export. |
| `mechanical/` | Parametric ANSI/ISO Fasteners (M2-M30 bolts, SHCS, nuts, washers), Involute Gears (Spur, Helical with twist, Bevel with taper), and ANSI roller chain sprockets (#25-#60). |
| `fea/` | Finite element linear elasticity solver, 4-node tetrahedral (Tet4) formulation, material models, Cauchy stress recovery, Von Mises yield criteria, and Factor of Safety (FoS). |
| `cam/` | CAM & CNC toolpath generation: Flat/Ball/Bull/Chamfer/Drill tooling, speeds & feeds physics ($V_c, f_z$), 2.5D facing, adaptive clearing, 3D contoured surfacing, peck drilling canned cycles, and RS-274 / Fanuc / Haas / LinuxCNC / GRBL post-processor. |
| `design_table/` | Parametric design tables & expression variables: Recursive descent formula parser, unit conversions, topological dependency evaluation, cycle detection, configuration families, and CSV/TSV interchange. |
| `generative/` | Generative design & SIMP topology optimization: Compliance minimization, volume fraction constraints, spatial sensitivity convolution filtering, organic boundary reconstruction, and load-path lattice infill. |
| `cad_audit/` | Universal CAD solid certification & quality audit: 2-manifold watertightness verification, 3-tier grading, exact physical mass properties & inertia tensors via Divergence Theorem, spatial Grübler-Kutzbach mechanism mobility solver, and geometric kernel performance telemetry benchmark suite. |
| `mold/` | Injection mold & die tooling design: Draft angle diagnostics with false-color heatmaps (positive/zero/undercut), silhouette parting line loop extraction, thermoplastic thermal shrinkage compensation (ABS, PP, PC, Nylon, HDPE, POM), and automated Core & Cavity mold block generation with ejection parting strokes. |
| `sdf/` | Implicit Signed Distance Fields & Dual Contouring: Exact mathematical primitives (Sphere, Box, Cylinder, Torus, Capsule, Plane), $C^1$ smooth CSG booleans, domain warping (twist, bend, elongation), Quadric Error Function (QEF) solver, and sharp-feature-preserving Adaptive Dual Contouring. |
| `corner_table/` | Pointerless Corner-Table topology (Szymczak & Rossignac): Flat integer arrays ($V, O, G$), 24 bytes/tri memory footprint, $O(1)$ edge split/flip/collapse, local DynTopo adaptive refinement, and direct digital clay sculpting. |
| `half_face/` | Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh): 3D cellular topology (tetrahedra, hexahedra, Voronoi polyhedra), strongly typed handle arenas, 3D Voronoi Solid Fracture engine (Uniform, Poisson disk, Impact Center), 2-manifold boundary extraction, and SoA `IndexedFaceSet` with on-demand lazy adjacency cache. |
| `radial_edge/` | Kevin Weiler's Non-Manifold Radial-Edge structure (1986) & Baumgart's Winged-Edge (1975): Arbitrary $N \ge 0$ faces per edge via circular radial cycles, wire edges, manifold shell unzipping, and classic winged adjacency. |
| `openvdb/` | OpenVDB sparse volumetric tree (8x8x8 leaf bricks), narrow-band level set signed distance fields, trilinear sampling, volumetric CSG booleans, morphological dilation/erosion/Laplacian filters, Ken Museth's NanoVDB contiguous buffer `.nvdb` serialization, and zero-crossing isosurface extraction. |
| `differential/` | Discrete Differential Geometry (DDG): Cotangent-Laplacian operator $L$, lumped Voronoi mass matrix $M$, Keenan Crane's Geodesic Heat Method, harmonic scalar fields, and Mean Curvature Flow smoothing. |
| `meshlet/` | GPU-driven meshlet clustering & Hierarchical DAG: 64v/128t spatial partitioning, bounding spheres & normal cones, Gribb-Hartmann frustum culling, cone backface culling, boundary-locked group decimation, and screen-space projective error continuous LOD traversal. |
| `io/` | Universal CAD and DCC interop: ISO 10303-21 STEP, ANSI/USAF IGES 5.3, native glTF 2.0 / GLB, USDA, native binary `.plmb` container, OBJ, STL, and PLY. |
| `modifiers/` | Non-destructive 16-modifier stack: Bevel, Solidify, Mirror, Array, Boolean (BSP), Subdivide, Displace, Shrinkwrap, Curve, Lattice, Remesh, and Weighted Normals. |

## 5. Hybrid Multi-Representation & Multi-Kernel Paradigm

Legacy 3D DCCs from the 1990s and 2000s were architected around a single, monolithic, heap-pointer-chasing mesh structure (e.g., raw C-pointer BMesh or heavy DAG objects). Plumb 3D rejects this monolithic legacy. Modern hardware (SIMD, cache hierarchies, GPU compute) and contemporary workflows require separating representations by functional domain, while unifying exact analytical CAD, arena-backed polygon topology, implicit fields (SDFs), and radiance fields under a single engine.

### 5.1 The Universal Topology & Representation Matrix

In Plumb 3D, no single mesh representation is forced onto every subsystem. All 6 core topological structures known to geometric modeling are supported natively:

| DCC Pipeline Role | Optimal Data Structure | Memory & Invariant Characteristics |
| :--- | :--- | :--- |
| **Interactive Edit Mode** | **Arena-Backed Half-Edge / Surface Mesh** (Typed 32-bit generational indices) | $O(1)$ local Euler operators, Catmull-Clark subdivision stencils, semi-sharp creases, zero pointer fixups across Undo/Redo. |
| **Non-Manifold & Complex B-Rep** | **Weiler Radial-Edge Structure** (1986) | Arbitrary $N \ge 0$ faces sharing an edge via circular radial cycles. Wire edges, book bindings, and automatic unzipping to manifold shells. |
| **Historical & Classical Traversal** | **Baumgart Winged-Edge** (1975) | Edge-centric topological navigation with left/right face and predecessor/successor pointers. |
| **Digital Sculpting & Dense Remesh** | **Corner-Table** ($V$ and $O$ arrays) & BVH Spatial Clusters | Minimal RAM footprint (24 bytes/tri). Flat arrays mapping vertex indices and opposing corners. Eliminates all struct/pointer overhead for 10M+ dynamic topology. |
| **Modifier & Node Evaluation (`geo-nodes`)** | **Indexed Face Set (IFS)** with Lazy Adjacency Caches | Structure-of-Arrays (SoA) layout. High-throughput streaming for deformation, transforms, and array operations at memory bandwidth limits without constructing unused half-edges. |
| **Volumetric Physics & Solid Fracture** | **Half-Face Mesh (OpenVolumeMesh)** | 3D volumetric polyhedral cells (tetrahedra, hexahedra, Voronoi shards). Directional half-face pairing ($2f, 2f+1$) for cellular topology, solid physics, and destructive cutting. |
| **Volumetric Modeling & Level Set CSG** | **OpenVDB Sparse Grids & NanoVDB** | Hierarchical 8×8×8 leaf bricks, narrow-band level set Signed Distance Fields ($-\gamma \le \phi \le +\gamma$), failure-proof volumetric CSG Booleans, and contiguous 32-byte aligned `.nvdb` GPU layouts. |
| **Curvature & Geodesic Analysis** | **Discrete Differential Geometry (DDG)** | Cotangent weights $w_{ij}$, positive-definite Voronoi lumped mass $M$, heat diffusion $(M - t L)u = \delta$, and Poisson divergence geodesic reconstruction. |
| **Cross-Paradigm Conversion & Auditing** | **Universal Multi-Kernel Geometry Bridge** | Bidirectional 1-click cross-conversion matrix across all 7 representations, topological invariant certification ($\chi = V - E + F$, 2-manifold status), and live RAM telemetry. |
| **Viewport & Path Tracing (`render-viewport`, `render-pathtracer`)** | **Contiguous Flat Interleaved Buffers & Meshlets** | Direct Vulkan/WGPU GPU uploads, hardware ray tracing TLAS/BLAS descriptor packing, and cluster/cone culling. |
 
### 5.2 Beyond Polygons: Multi-Kernel Convergence
 
Future-generation 3D creation is moving beyond vertex-pushing polygon modeling into a multi-kernel continuum:
 
1. **Exact Analytical CAD (B-Rep / Trimmed NURBS)**: Continuous mathematical surfaces without tessellation artifacts, providing certified watertight solids, exact STEP/IGES interop, and industrial mold/CAM toolpath generation.
2. **Implicit Fields & Signed Distance Fields (SDFs)**: Continuous volumetric distance functions ($f(\mathbf{p}) \le 0$) evaluated via sphere tracing and converted to polygons via Dual Contouring / Marching Cubes. Guarantees failure-proof booleans and organic blending without topological slivers.
3. **3D Gaussian Splatting (3DGS) & Radiance Fields**: Fully implemented in v1.20.0 with real-time WGPU viewport rasterization, EWA projective covariance math, and unified depth-buffer occlusion directly alongside CAD solids and BMesh polygons.
4. **GPU-Driven Meshlet Cluster Pipeline & Hierarchical DAG (Nanite-style Virtualized Geometry)**: Fully implemented in v1.21.0 & v1.22.0 with runtime 64v/128t cluster generation, bounding spheres, cluster normal cones, camera frustum extraction, GPU-driven culling, multi-level boundary-locked group decimation, projective screen-space error metric ($\rho \le \tau_{\text{target}}$), and active crack-free LOD DAG cuts in `render-viewport`.
5. **Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh) & 3D Voronoi Solid Fracture**: Fully implemented in v1.23.0 with 3D cellular decomposition, uniform/Poisson/impact seed distributions, bisector clipping, exploded shard extraction, and SoA Indexed Face Sets with lazy adjacency acceleration.
6. **Weiler Non-Manifold Radial-Edge & Baumgart Winged-Edge Kernel**: Fully implemented in v1.24.0 completing all 6 fundamental mesh data structures in geometric modeling history, with circular radial cycles for arbitrary $N$-face edges, wire topology, and automated manifold shell decomposition.
7. **OpenVDB Sparse Volumetric Grid Modeling, NanoVDB GPU Layout & Level Set CSG**: Fully implemented in v1.25.0 with hierarchical 8×8×8 leaf bricks, narrow-band level set Signed Distance Fields ($-\gamma \le \phi \le +\gamma$), continuous trilinear sampling, central-difference gradient evaluation, failure-proof volumetric Booleans (Union, Intersection, Difference, Smooth Union), morphological dilation/erosion/Laplacian smoothing filters, and Ken Museth's NanoVDB `.nvdb` contiguous linear memory layout for GPU ray marching and isosurface evaluation.
8. **Discrete Differential Geometry (DDG) & Keenan Crane Geodesic Heat Method**: Fully implemented in v1.26.0 with Cotangent-Laplacian operator $L$, lumped Voronoi mass matrix $M$, Crane's 3-step heat method for exact curved-surface geodesic distances, 3D geodesic contour isolines, Dirichlet harmonic scalar fields, and volume-preserving Mean Curvature Flow surface smoothing.
9. **Universal Multi-Kernel Geometry Bridge & Cross-Representation Matrix (v1.x Modeler LTS Grand Finale)**: Fully implemented in v1.27.0 with unified bidirectional 1-click conversion across all 7 geometric modeling paradigms (BMesh Half-Edge, Corner-Table DynTopo, Weiler Radial-Edge, Baumgart Winged-Edge, Volumetric Polyhedral Half-Face, OpenVDB/NanoVDB Level Sets, and Nanite-style Meshlet DAGs, plus Trimmed NURBS), rigorous topological invariant certification ($\chi = V - E + F$, 2-manifold verification, fidelity scoring), and cross-kernel memory delta comparison.
10. **AI-Native & Agent Integration (Deferred / Long-Term Evaluation)**: Intentionally deferred to the final roadmap phase pending design evaluation. The engine core remains 100% deterministic, human-directed, and algorithmically pure. Rhai scripting serves as the primary automation engine.

## 6. Generational Product Roadmap

Plumb 3D strictly enforces separation of concerns across major product generations:

- **v1.x: The Modeler (LTS)** — Hard-surface modeling, exact analytical B-Rep CAD, 7-paradigm kernels, discrete topology, CAM, FEA, Sheet Metal, Technical Drafting, and the Universal Geometry Bridge.
- **v2.0: The Sculptor (Next Major Milestone)** — Dedicated from-the-ground-up Digital Clay Sculpting Suite:
  - Multi-Resolution Subdivision Engine (Levels 1–8 with bidirectional detail propagation).
  - Non-Destructive Sculpt Layers with opacity sliders.
  - 16-bit Alpha Stencil displacement stamps.
  - LazyMouse spring-damper stroke stabilizer.
  - Sculpt Masking & dynamic shell extraction.
  - High-to-Low 32-bit Displacement & Tangent Normal Map Baker.
- **v3.0: The Animator** — Armature skeletal hierarchies, 2-Bone/CCD IK solvers, vertex skinning & harmonic weight painting, NLA clip mixing, dope sheet, timeline transport, and direct MP4/H.264 video container export.
- **v4.0: The Renderer** — Procedural material shading DAG node network (OpenPBR standard) and hardware GPU ray tracing pipeline (Vulkan RT / DXR).
- **v5.0: The Simulator** — XPBD cloth & soft-body tearing, rigid-body fracturing, and FLIP liquid solvers.
- **v6.0: The Studio Suite** — Pixar OpenUSD Stage referencing, Alembic point cache streaming, and multi-user collaborative networking.

