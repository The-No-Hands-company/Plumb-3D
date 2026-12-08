# Plumb Modeler (`plumb-modeler`) — Deep Technical Research & World-Class Roadmap

> **Scope & Methodology:** Exhaustive empirical audit of `crates/plumb-modeler`, `crates/app`, `crates/render-viewport`, `crates/render-pathtracer` (**85,873 Rust LOC**) and `crates/geo-kernel`, `crates/geo-nodes`, `crates/core-math`, `crates/graph-engine` (**103,756 Rust LOC**) — **189,629 LOC total** as of `plumb-modeler v1.100.0` (`e8e6583`). Every file path, symbol, line number, and gap below is directly verified from the workspace source.

---

## 1. Executive Summary & Scorecard

Plumb Modeler already has a remarkably broad pure-Rust foundation: half-edge + radial-edge topology, Catmull-Clark with Hoppe fractional creases, 40+ sculpt brushes, `GeoNodeGraph` DAG evaluation, Rhai scripting with overloaded CSG syntax, `wgpu` viewport with PBR/MatCap/Zebra/Curvature/Meshlet pipelines, and `plumb-cli` headless CI checks.

However, **breadth currently outpaces depth and wiring**. To make every competing DCC (Blender, Maya, Modo, 3ds Max, Cinema 4D) look like an MVP, Plumb Modeler must close **three structural divides**:

1. **The "Defined-but-Unwired" Divide:** Critical subsystems exist in `geo-kernel`, `render-viewport`, or `app/src/types.rs`, yet are **never connected** to the interactive viewport or tool loops (`TransformPivotMode`, `FloatingOriginScratch`, `ID_PICK_WGSL`, `UdimPackConfig`, `ProvenanceTable`).
2. **The "One-Shot Button vs. Interactive Modal" Divide:** Poly modeling tools (`BridgeEdgeLoops`, `GridFill`, `OffsetEdgeLoop`, `QuadDraw`) either run as one-shot buttons or lack surface-snapped modal interactivity, while `NumericTransformState` (`G`/`R`/`S`) is locked to Object Mode and contains a keybind bug on `R`.
3. **The "Per-Frame Allocation & Sequential Kernel" Divide:** `ViewportRenderer::render_scene` allocates GPU buffers and bind groups **for every mesh/submesh every frame**, `MeshBvh` is rebuilt on every raycast, `BspVertex` strips edge/face provenance during Booleans, and heavy kernel passes (`voxel_remesh`, `ambient_occlusion`, `attribute_transfer`, `subdivision`, `boolean`) run single-threaded.

---

## 2. Missing & Partial Features (Exhaustive Gap Analysis)

### 2.1 Viewport, Display & Diagnostics

| Feature | Current State in Codebase | World-Class Target |
| :--- | :--- | :--- |
| **Quad View (`Ctrl+Alt+Q`)** | **Missing.** 0 references to `QuadView` / `quad_view`. `render_frame` (`crates/app/src/render/frame.rs:449-461`) renders a single `state.camera` into one full-surface viewport. | Simultaneous 4-pane split (`Top / Front / Side / Perspective`) with independent ortho cameras, synchronized cursor/selection, and `Ctrl+Alt+Q` toggle. |
| **Viewport Clipping Region (`Alt+B`)** | **Missing.** `Alt+B` is bound to `SelectionToolMode::Lasso` (`crates/app/src/types.rs:400`) and `"model.bridge"` (`crates/app/src/ui/preferences.rs:52`). Zero frustum clipping box in `ViewportRenderer` or `ViewportCamera`. | Interactive screen-space marquee defining 4/6 world-space clipping planes passed via uniform buffer to `mesh.rs` WGSL fragment/vertex discard. |
| **On-Cage SubD Display** | **Partial.** `state.show_subd_cage` draws an egui screen-space cage (`crates/app/src/ui/overlays/mesh_features.rs:112-220`) and `optimal_display` hides interior wireframe (`render/frame.rs:243-250`), but vertices/handles are not projected onto the evaluated limit surface. | Optional On-Cage toggle projecting Edit-Mode vertices, edges, and gizmos onto the Catmull-Clark limit surface while editing control-cage coordinates. |
| **Mesh Diagnostics Viewport Overlay** | **Missing.** `crates/app/src/ui/overlays/mesh_features.rs` (613 LOC) draws UV seams, creases, SubD cage, and 3-vertex angle/dimension badges, but has **0** overlays for non-manifold edges, flipped winding, zero-area faces, N-gons, or high-valence poles. | Live GPU/overlay diagnostic mode tinting flipped faces, non-manifold edges, N-gons (`>4`), and poles (`>4`), plus vertex/face normal needles. |
| **MatCap Library & Per-Object Wireframe** | **Partial.** Only 3 procedural MatCaps exist (`MatCapRedWax`, `MatCapClay`, `MatCapChrome` in `crates/render-viewport/src/types.rs:9-11`, `shaders/mesh.rs:430-470`). `MeshDrawCall.show_wireframe` (`types.rs:149`) is driven globally by `state.show_wireframe` (`render/frame.rs:246-250`), not per `SceneNode`. | Image-based spherical MatCap texture loader (custom `.png`/`.exr` MatCap library) + per-object wireframe opacity/color/display-mode overrides on `SceneNode`. |
| **Grease Pencil / 3D Annotations** | **Missing in Modeler.** Only 2D drafting/GD&T annotations exist (`drafting_sheet_overlay.rs:164`, `inspector/drafting.rs:217`). `plumb-grease` is isolated as a separate crate. | Lightweight freehand 3D/screen-space stroke annotation layer directly in `plumb-modeler` for proportions, topology flow planning, and review notes. |
| **Turntable & Camera Bookmarks** | **Basic.** `CameraBookmark` (`types.rs:487-495`, `reference_images.rs:168-212`) and offline PNG turntable export (`render_dialog/sidebar.rs:375-412`) exist. | Continuous live interactive viewport turntable toggle + hotkeyed bookmark cycling with smooth camera interpolation. |

### 2.2 Selection, Pivot, Snapping & Precision Transform

| Feature | Current State in Codebase | World-Class Target |
| :--- | :--- | :--- |
| **`TransformPivotMode` Execution** | **Broken / Unwired.** `TransformPivotMode::{Median, ActiveElement, IndividualOrigins, Cursor3D}` (`crates/app/src/types.rs:408-426`) has UI buttons (`reference_images.rs:12-21`) and state (`definition.rs:786`), but **neither** `AppState::get_gizmo_world_position` (`input/picker/gizmo_coords.rs:15-127`) nor `handle_gizmo_drag` (`input/mouse/gizmo_drag.rs:9-499`) reads `transform_pivot_mode`. Both hardcode median/centroid math. | Wire all 4 pivot modes into both `get_gizmo_world_position` and `handle_gizmo_drag` (including connected-island BFS decomposition for `IndividualOrigins` in Edit Mode). |
| **Modal Axis-Locked Numeric Transform (`G`/`R`/`S` + `X`/`Y`/`Z` + `Shift+Axis`)** | **Object-Only + Keybind Bug.** `NumericTransformState` (`input/keyboard/transform_gizmo.rs:82-150`) is gated to `InteractionMode::Object`. In Edit Mode, `G` fires `SlideEdgesCommand` (`151-168`) and `R`/`S` do nothing. **Bug (`transform_gizmo.rs:81-88`)**: `KeyCode::KeyR` sets `state.gizmo.mode = GizmoMode::Scale` while setting `numeric_transform.mode = GizmoMode::Rotate`. | Fix `KeyR -> GizmoMode::Rotate`; enable `G`/`R`/`S` -> `X`/`Y`/`Z` / `Shift+X`/`Y`/`Z` (planar lock) -> live numeric typing in **both** Object Mode and Edit Mode. |
| **Custom Transform Orientations** | **Missing.** `AppState::get_gizmo_orientation` (`gizmo_coords.rs:129-218`) only handles `Global`, `Local`, `View`, and `Normal`. | Create/name/save custom `Mat3` orientations from selected face, edge, or 3 vertices, plus `Gimbal` orientation mode. |
| **Face Project Snapping** | **Missing.** `handle_gizmo_drag` (`gizmo_drag.rs:39-101`) and `snapping.rs` (153 LOC) support `Grid`, `Vertex`, `EdgeMidpoint`, `FaceCenter`, `Perpendicular`, `Tangent`, and `ObjectCenter`—no raycast Face Project / Surface Normal alignment. | BVH-accelerated raycast Face Project snapping onto target surface with optional rotation alignment to hit normal + adaptive zoom-level grid subdivisions. |
| **Interactive Ruler / Protractor** | **Partial.** `tools.rs:311-345` measures point-to-point distance only; `mesh_features.rs:368-463` shows a passive angle badge only when 3 Edit-Mode vertices are selected. | Interactive 3-point viewport Protractor tool + multi-segment Ruler with live edge/angle/area HUD. |
| **Extended Selection Queries** | **Partial.** Loop/Ring/Shortest-Path exist; `SelectSimilar`, `SelectNonManifold`, `SelectBoundary`, `SelectN-Gons`, `SelectPoles`, `SelectInteriorFaces`, `SelectLinkedFlat`, `CheckerDeselect` need direct viewport hotkeys (`Alt+Click`, `Ctrl+Alt+Click`, `Ctrl+Click`) and full predicate coverage. | Direct mesh click modifiers (`Alt+Click` loop, `Ctrl+Alt+Click` ring, `Ctrl+Click` shortest path) + Checker Deselect (`every Nth`) + Select Linked Flat by dihedral angle. |

### 2.3 Polygon, SubD & Retopology Modeling

- **Offset Edge Loop Cut (`Ctrl+Shift+R`)**: **Missing.** `crates/geo-kernel/src/operators/topology/loop_cut.rs` only provides `Mesh::loop_cut` (L10) and `Mesh::loop_cut_multi` (L73).
- **Single-Vertex Slide (`G, G` on Vertex)**: **Missing.** `crates/geo-kernel/src/edge_flow.rs` has `slide_loop` (L122), `even_space_loop` (L38), `straighten_loop` (L71), `relax_loop` (L100), but no single-vertex slide constrained along incident half-edges, and `ModalEditKind::EdgeSlide` (`modal_edit_overlay.rs:55`) lacks `Even` (`E`) and `Clamp` (`C`) toggles.
- **Interactive Modal HUDs for Bridge & Grid Fill**: `BridgeEdgeLoopsCommand` and `GridFillCommand` (`inspector/mesh_tools.rs:390-440`, `tool_strip_edit.rs:475, 644`) are one-shot actions with post-hoc `LastOperatorInfo` redo (`operator_panel/panel.rs:258-283`), not live modal viewport HUDs with interactive Segments, Twist, Smoothness, Profile, Span, and Offset scrubbing.
- **Manual Retopology (`PolyBuild` / `Quad Draw`)**: **Missing.** No surface-snapped quad-drawing, click-to-place vertex, drag-to-extrude edge strip, or relax-on-high-res-target tool exists.
- **Field-Aligned / QuadriFlow Retopology Depth**:
  - `Mesh::retopologize_quadriflow` (`crates/geo-kernel/src/quadriflow.rs:42-177`) relaxes a 4-RoSy field, then stamps one disconnected `quad_size × quad_size` quad per face centroid and welds by distance (`L132-174`) rather than solving an integer-grid / MIB global parameterization.
  - `Mesh::remesh_field_aligned` (`crates/geo-kernel/src/operators/field_remesh.rs:53-100`) projects a 6-sided AABB quad grid onto the mesh (`generate_projected_quad_patch`) rather than tracing curvature streamlines.
- **Catmull-Clark SubD Completeness**: `CatmullClarkModifier::subdivide_once` (`crates/geo-kernel/src/subdivision.rs:35-297`) interpolates `position`, per-vertex `uv`, and `crease_weight`, but lacks per-loop UV seam preservation, OpenSubdiv boundary rules (`EDGE_AND_CORNER` vs `EDGE_ONLY`), and feature-adaptive patch evaluation.

### 2.4 Curves, NURBS Surfaces, UVs & Custom Normals

- **True Rational NURBS Surfaces**: `BicubicNurbsPatch` (`crates/geo-kernel/src/subd_nurbs.rs:15-18`) is a fixed 4×4 non-rational bicubic Bézier patch (no rational weights $w_i$, no arbitrary $(p, q)$ degree, no knot vectors). `TrimmedNurbsPatch::intersect_surface` (`crates/geo-kernel/src/trimmed_nurbs.rs:108-146`) uses brute-force $N^2$ grid sampling ($n \le 64$, `dist < 0.08`) instead of predictor-corrector SSI marching, and `tessellate_to_mesh` (L150) omits trimming-loop boundary edge snapping/stitching. `crates/geo-kernel/src/spline/surface.rs` (`lathe`, `sweep`, `two_rail_sweep`, `loft`) emits polygon `Mesh` directly rather than NURBS surfaces.
- **Per-Loop (Face-Corner) UVs & Custom Split Normals**: `Mesh` (`crates/geo-kernel/src/mesh/types.rs:80-197`) stores `uv: Vec2` and `normal: Vec3` on `Vertex` rather than on `HalfEdge`/face-corner. Shared seam vertices cannot hold split UVs across islands without duplicating geometry, and `stashed_normals: Option<Vec<(Vec3, Vec3)>>` (`mesh/types.rs:196`) is only a flat stash for `auto_smooth`, not an editable per-corner custom split normal buffer (normal transfer / radial foliage normals).
- **LSCM / ABF++ UV Unwrapping**: `Mesh::unwrap_chart` (`crates/geo-kernel/src/uv/unwrap.rs:71-180`) only implements Tutte harmonic disk parameterization (circular boundary) and planar tangent projection fallback—no angle-preserving LSCM or ABF++.
- **UDIM UI Wiring**: `Mesh::pack_uv_islands_udim` (`crates/geo-kernel/src/uv/udim.rs:98`) is implemented in `geo-kernel`, but `crates/app/src/ui/uv_editor.rs` (416 LOC) has **0** UDIM tile grid rendering, multi-tile packing button, or tile-offset display.

### 2.5 Deformers, Topology Symmetry, Provenance & GeoNodes

- **Topological X/Y/Z Symmetry**: `Mesh::sculpt_symmetrize` (`crates/geo-kernel/src/symmetrize.rs:36-90`) uses $O(V^2)$ geometric nearest-neighbor matching across `Axis3D`; no topological half-edge mirror traversal exists for intact symmetrical meshes.
- **Deformer Fidelity**:
  - `CageBinding::bind` (`crates/geo-kernel/src/cage_deform.rs:45-74`) uses nearest-triangle projection + signed normal height instead of Mean Value / Harmonic / Green coordinates, and is not exposed as a `Modifier`.
  - `CurveModifier::apply` (`crates/geo-kernel/src/modifiers/deform/curve.rs:45-100`) uses a fixed `world_up = Vec3::Y` cross-product frame (gimbal flip when tangent $\parallel Y$), maps `u` by bbox-axis rather than arc-length, and lacks curve tilt/radius.
  - `LatticeModifier` (`crates/geo-kernel/src/modifiers/deform/lattice.rs`) uses global Bernstein FFD without B-spline local support.
- **Attribute Provenance Across Booleans & Splits**: `BspVertex` (`crates/geo-kernel/src/boolean.rs:15-19`) only carries `(pos, normal, uv)`, dropping `vertex.color`, `sculpt_mask`, `crease_weight`, `edge.is_sharp`, `edge.is_seam`, `face.material_id`, and `vertex_groups`. `ProvenanceTable` (`crates/geo-kernel/src/tnp.rs:64-121`) is not yet wired into `boolean.rs`, `planar_split.rs`, or `mesh_bisect.rs`.
- **`geo-nodes` Field Evaluation & Node Coverage**: `CaptureAttributeNode` (`crates/geo-nodes/src/nodes/attributes.rs:44-72`) writes a constant `Float` into a `VertexGroup` instead of evaluating per-element `Field`s across `Point`/`Vertex`/`Face` domains. Missing: solver/repeat zones, UV unwrap/pack nodes, volume/SDF nodes, and curve resample/tilt/radius nodes.

### 2.6 Sculpt, Paint & Plugin Ecosystem

- **Sculpt / Paint Parity**: `uv_editor.rs` and `painting_drag.rs` lack layered paint masks/blend-mode stacks and unified brush-curve/alpha stencil management inside `plumb-modeler`.
- **Wasmtime Plugin Sandbox & Scripting Stubs**: Zero `wasmtime` / WASM plugin runtime exists anywhere in `crates/`. Worse, `crates/app/src/scripting/multi_engine.rs` (304 LOC) implements `execute_python_script` (lines 37-115) and `execute_lua_script` (lines 117-196) as line-by-line regex/string-matching stub interpreters rather than real runtimes or clear Rhai/WASM tiers.

---

## 3. Structural Hardening, Safety & Reliability Gaps

1. **Monolithic Files (`> 500 LOC` ceiling in `AGENTS.md`) — 68 Files Total:**
   - **43 files** in `plumb-modeler` / `app` / `render-viewport` / `render-pathtracer`, led by:
     - `crates/app/src/ui/actions/io_ops.rs` (**919 LOC**)
     - `crates/render-pathtracer/src/scene.rs` (**878 LOC**)
     - `crates/app/src/state/definition.rs` (**807 LOC**) & `init.rs` (**775 LOC**)
     - `crates/app/src/ui/command_palette/items_scene.rs` (**799 LOC**) & `items.rs` (**704 LOC**)
     - `crates/app/src/ui/overlays/sketch_overlay.rs` (**788 LOC**)
     - `crates/app/src/commands/modeling/curves.rs` (**710 LOC**) & `mesh_ops.rs` (**656 LOC**)
     - `crates/app/src/ui/inspector/modifiers.rs` (**693 LOC**)
     - `crates/render-viewport/src/glyph_render.rs` (**674 LOC**) & `renderer.rs` (**673 LOC**)
     - `crates/app/src/ui/overlays/tool_strip_edit.rs` (**669 LOC**) & `crates/plumb-modeler/src/ui/top_menu/menus_file_edit.rs` (**657 LOC**)
   - **25 files** in `geo-kernel` / `core-math` / `graph-engine` (20 prod + 5 test), led by `io/plmb.rs` (**664 LOC**), `cad_features/advanced_drives.rs` (**660 LOC**), `sculpt_advanced.rs` (**622 LOC**), `sculpt.rs` (**620 LOC**), `boolean.rs` (**618 LOC**).
2. **Silent Error Swallowing & Missing User Toast/Status Surfacing:**
   - Non-test `.unwrap()` is **0** across all 8 audited crates (enforced by `unwrap_used = "deny"` in `Cargo.toml:67`).
   - However, `let _ = state.history.execute(cmd, &mut state.scene);` silently discards command failures across `ui/actions/{uv_ops,modifiers,scene_ops}.rs`, `input/mouse/buttons.rs`, `input/keyboard/modeling_ops.rs`, `modals/*.rs`, and `plumb-modeler/src/ui/align_dialog.rs:53`. `SurfaceError` in `render/frame.rs:86,90` and topology errors in `cad_ops.rs:37,52` log via `eprintln!` without surfacing to the UI status bar.
   - `61` `Result<..., String>` signatures remain in `geo-kernel` and `graph-engine` instead of typed `thiserror` enums (`thiserror` is used in only 3 files).
3. **Input Validation & `#[must_use]` Coverage:**
   - Pure math constructors (`core-math/src/lib.rs` `Transform::to_matrix`/`inverse`, `Aabb::merge`) and many mesh/modifier/node entrypoints lack `#[must_use]` and `is_finite()`/`is_nan()` guards.
4. **Property-Based & Fuzz Testing Deficit:**
   - Only **1** proptest file exists (`crates/geo-kernel/tests/proptest_invariants.rs`, 99 LOC, 5 tests). `core-math`, `geo-nodes`, and `graph-engine` have **0** `proptest` suites, and the entire workspace has **0** `cargo-fuzz` / `arbitrary` targets for parsers (`.obj`, `.stl`, `.step`, `.glb`, `.plmb`) and CSG/Boolean kernels.

---

## 4. Performance & Optimization Roadmap

### 4.1 GPU Rendering & Viewport Picking (`render-viewport` + `app/src/render`)

1. **Eliminate Per-Frame Buffer & BindGroup Allocation (`ViewportRenderer::render_scene`):**
   - `crates/render-viewport/src/renderer.rs:404-418, 496-500+` calls `device.create_buffer_init` and `device.create_bind_group` **for every mesh and submesh on every single frame** across shadow, main, and wireframe passes.
   - **Fix:** Cache persistent `GpuMesh` + bind groups keyed by `(NodeId, geometry_version)` and stream updates via [`stream_dirty_slice`](file:///run/media/zajferx/Data2/dev/The-No-hands-Company/3dmodeling/crates/render-viewport/src/floating_origin.rs).
2. **Eliminate Per-Frame CPU Allocations in `render_frame` & `execute_passes`:**
   - `crates/app/src/render/frame.rs:131-176, 225-231, 283-289, 425-430` allocates `HashMap<NodeId, Vec<SubMeshMaterial>>`, two `format!` cache-key `String`s per material, 7 draw `Vec`s, and `spline.sample(16)` every frame.
   - `crates/app/src/render/passes.rs:47-74, 171-200` re-runs `base_mesh.to_render_mesh(ShadingMode::Flat)` + `GpuMeshletMesh::from_dag_cut` every frame when `meshlet_dag_cache` is populated, and reallocates Edit-Mode overlay buffers every frame.
   - **Fix:** Move these into a persistent `RenderFrameScratchpad` cleared via `.clear()` each frame; hash material keys with `u64` instead of `format!`.
3. **Wire `FloatingOriginScratch` & `ID_PICK_WGSL`:**
   - [`FloatingOriginScratch`](file:///run/media/zajferx/Data2/dev/The-No-hands-Company/3dmodeling/crates/render-viewport/src/floating_origin.rs) and [`ID_PICK_WGSL`](file:///run/media/zajferx/Data2/dev/The-No-hands-Company/3dmodeling/crates/render-viewport/src/id_pick.rs) have **0** callers in `ViewportRenderer`. Wiring them eliminates `f32` vertex swimming far from origin and replaces $O(V + E + F)$ CPU raycasting (`element.rs:8-311`, `box_select.rs`, `lasso_select.rs`, `circle_select.rs`, `painting_drag.rs:27-54`) with $O(1)$ GPU `R32Uint` readback on dense meshes.
4. **GPU Instancing & Async Progressive Path Tracer:**
   - Add GPU instanced draw calls for `LinkedDuplicate` / `Array` / scattered instances instead of per-instance draw calls.
   - `run_progressive_viewport_pass` (`crates/app/src/render/snapshot.rs:128-174`) currently clones `base_mesh` and re-evaluates `modifier_stack` **every frame** (`snapshot.rs:46-51`) and runs the CPU BVH fallback (`snapshot.rs:157`) **synchronously on the UI thread**. Cache scene snapshots by dirty hash and offload progressive CPU rendering to a background worker thread.

### 4.2 Geometry Kernel, BVH Caching, Memory & Parallelism (`geo-kernel`)

1. **Cache `MeshBvh` & Accelerate $O(N^2)$ Kernel Passes:**
   - `MeshBvh` (`crates/geo-kernel/src/mesh_bvh.rs`) is only used in `shrinkwrap.rs` and `raycast.rs:82-85`—where it is **rebuilt from scratch on every raycast** when `faces.len() > 256`.
   - **High-impact BVH targets:**
     - `voxel_remesh.rs::mesh_sdf` (`22-66`): currently $O(\text{res}^3 \times F)$ and allocates a `Vec` per face per voxel sample.
     - `ambient_occlusion.rs::bake_ambient_occlusion`: currently $O(V \times \text{rays} \times F)$.
     - `attribute_transfer.rs::transfer_attributes_from`: currently $O(V_{\text{dst}} \times V_{\text{src}})$.
     - `cage_deform.rs::CageBinding::bind`: currently $O(V \times F_{\text{cage}})$.
     - `symmetrize.rs::sculpt_symmetrize`: currently $O(V^2)$.
2. **Parallelize Heavy Single-Threaded Passes (`rayon`):**
   - `rayon` is currently used in only 7 files (`rigging_parallel.rs`, `geometry_payload.rs`, `mandelbulb.rs`, `micro_detail.rs`, `skin.rs`, `operators/remesh.rs`, `simple_deform.rs`). Parallelize `voxel_remesh`, `ambient_occlusion`, `texture_bake`, `subdivision`, `xpbd_cloth`, `sculpt`, and `attribute_transfer`.
3. **Eliminate Full-Mesh Cloning in Modifiers & Undo:**
   - `crates/geo-kernel/src/modifiers/` has **34** `input.clone()` calls, and only 6 modifier files override `Modifier::evaluate_payload` (`basic.rs`, `curve.rs`, `lattice.rs`, `shrinkwrap.rs`, `simple_deform.rs`, `micro_detail.rs`); all others fall back to `to_half_edge_cow()` + full `Mesh` clone (`modifiers/stack.rs:50-54`).
   - `HistoryManager` (`graph-engine/src/history.rs`) lacks a generic topological/attribute delta command, forcing `app/src/commands/` to store full `Mesh` snapshots per undo step (outside `delta_vertex.rs`).

---

## 5. Prioritized Execution Roadmap

| Wave | Focus | Concrete Deliverables |
| :--- | :--- | :--- |
| **Wave 1: Quick Wins & Correctness** | Fix existing bugs & wire built primitives | Fix `KeyCode::KeyR` gizmo bug in `transform_gizmo.rs:81-88`; wire `TransformPivotMode` into `gizmo_coords.rs` & `gizmo_drag.rs`; enable `G`/`R`/`S` numeric input in Edit Mode; surface `history.execute` errors to status bar/toasts; wire `UDIM` packing into `uv_editor.rs`. |
| **Wave 2: Modeler Parity** | Close remaining Maya/Blender/Modo gaps | `Quad View (Ctrl+Alt+Q)`; `Viewport Clipping Region (Alt+B)`; `On-Cage SubD` display; `Mesh Diagnostics` viewport overlay; `Modal Bridge / GridFill` HUDs; `Offset Edge Loop Cut`; `Vertex Slide`; `Face Project` snapping; `Custom Transform Orientations`; `PolyBuild / Quad Draw`. |
| **Wave 3: Kernel & GPU Acceleration** | Eliminate per-frame allocations & $O(N^2)$ bottlenecks | Persistent `GpuMesh` cache + `FloatingOriginScratch` + `ID_PICK_WGSL` in `ViewportRenderer`; `RenderFrameScratchpad` in `render/frame.rs`; cached `MeshBvh` on `Mesh` + BVH-accelerated `mesh_sdf`/`bake_ao`/`transfer_attributes`; async worker thread for CPU progressive path tracer; `rayon` on `voxel_remesh`/`subdivision`/`xpbd_cloth`. |
| **Wave 4: Architectural & Kernel Depth** | World-class foundation & zero-tech-debt | Split the 68 `>500 LOC` files into `<=500 LOC` modules; move UVs & custom normals to per-loop (`HalfEdge`) storage; LSCM/ABF++ UV unwrapping; full NURBS rational weights/SSI; wire `ProvenanceTable` + full attributes through `BspVertex`; add `wasmtime` sandboxed plugins & `cargo-fuzz` + `proptest` suites across `core-math`/`geo-nodes`/`graph-engine`. |

---

## 6. Studio-Wide Procedural, Shader & Modifier Gaps (Blender Parity Addendum)

### 6.1 Shader System (Single Largest Studio-Wide Gap)
- `graph-engine/material.rs` is a flat PBR struct (`base_color`, `metallic`, `roughness`, `emissive`, texture paths + presets). There is **no visual Shader Node Editor** (Cycles/EEVEE-style `Principled BSDF`, `Mix/Add Shader`, `ColorRamp`, `Mapping`, `Texture Coordinate`, `Fresnel`, `Light Path`, `Bump`/`Displacement`, `World Shader` nodes).

### 6.2 Geometry Nodes Depth (`geo-nodes`)
- **Partial:** `Position`, `Normal`, `Index`, `FaceArea`, `CaptureAttributeNode`, `SetPosition`, `CurveToMesh`, `Clamp`, `MapRange`, `Compare`, `BooleanMath`, `Switch`, `VoronoiTexture`, and `WaveTexture` exist, **but** `CaptureAttributeNode` writes a constant float into a `VertexGroup` rather than evaluating per-element `Field`s.
- **Missing Topology & Spatial Fields:** `EdgeAngle`, `MeshIsland`, `ShortestEdgePaths`, `BlurAttribute`, `SampleNearestSurface`, `Raycast`, `GeometryProximity`.
- **Missing Curve & Volume Nodes:** `ResampleCurve`, `TrimCurve`, `FillCurve`, `SetCurveTilt`, `SetCurveRadius`, `MeshToVolume`, `VolumeToMesh`, `DistributePointsInVolume`.
- **Missing Control & Context Nodes:** `Simulation Zone`, `Repeat Zone`, `Foreach Element Zone`, `ObjectInfo`, `CollectionInfo`, `SceneTime`, `Frame`, `RandomValue` field, `ColorRamp`, `FloatCurve`, `Matrix`/`Rotation` nodes, `Musgrave`/`WhiteNoise`/`ImageTexture`, and `Viewer` node.

### 6.3 Object Modifiers & Studio Systems
- **Missing Modifiers:** `Cast`, `Hook`, `LaplacianDeform`, `MeshDeform`, `SurfaceDeform`, `Wave`, `EdgeSplit`, `Multiresolution` (layered sculpt displacement), `Build`, `Mask`, `Ocean`, `DynamicPaint`, `SoftBody`.
- **Stubbed / Missing Studio Systems:** `plumb-compositor` and `plumb-grease` (`stub main.rs`), `Drivers`, `Asset Library`, `Line Art / Freestyle`, `Motion Paths`, `Light Linking / Light Groups`, `Cryptomatte / Caustics`, AI denoiser (currently bilateral A-Trous in `denoiser.rs`), and grid-based fluid/smoke (`fluid_sph.rs` is SPH particle-only).

