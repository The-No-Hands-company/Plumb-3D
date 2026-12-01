# Changelog

All notable changes to the Plumb 3D DCC Suite are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.35.0] - 2026-12-01 - Generation 2: "Planar Face Inset, Surface Jitter & Polygroup Filter"
### Added
- **Planar Face Inset & Cap Generator (`crates/geo-kernel/src/face_inset.rs`)**:
  - Added `Mesh::inset_faces_region` to inset unmasked or group-filtered faces toward their centroid, extrude recessed/raised inner caps along face normals, and stitch connecting border quads.
- **Deterministic Organic Surface Jitter (`crates/geo-kernel/src/surface_jitter.rs`)**:
  - Added `Mesh::apply_surface_jitter` for multi-frequency normal micro-displacement respecting `sculpt_mask`.
- **Polygroup Isolate, Delete-Hidden & Mask-Delete (`crates/geo-kernel/src/polygroup_filter.rs`)**:
  - Added `Mesh::keep_only_polygroup`, `Mesh::delete_masked_faces`, and `Mesh::extract_polygroup_mesh`.
- **Inset / Jitter / Group Filter HUD (`crates/app/src/ui/overlays/sculpt_inset_jitter_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Inset/Jitter`).

## [2.34.0] - 2026-12-01 - Generation 2: "Auto-Polygroups, Vertex AO Mask & Align / Ground-Snap"
### Added
- **Polygroup Auto-Grouping Operations (`crates/geo-kernel/src/polygroup_ops.rs`)**:
  - Added `Mesh::auto_assign_polygroups` supporting `ByNormals` (6-axis directional polygroups), `ByIslands` (connected shell flood-fill), and `Checkerboard`, plus `Mesh::polygroup_centroid`.
- **Vertex Ambient Occlusion & Crevice Mask Generator (`crates/geo-kernel/src/vertex_ao_mask.rs`)**:
  - Added `Mesh::compute_vertex_ao` casting Fibonacci hemisphere rays around each vertex normal to compute per-vertex AO and write crevice masks (`1.0 - ao`) and/or grayscale AO polypaint.
- **Mesh Centering, Ground-Snap & Unit Normalization (`crates/geo-kernel/src/mesh_align.rs`)**:
  - Added `Mesh::align_bounding_box` supporting `CenterOrigin`, `GroundY0`, `CenterXZGroundY0`, and `NormalizeUnitBox`.
- **Polygroups / AO / Align HUD (`crates/app/src/ui/overlays/sculpt_polygroups_ao_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Groups/AO`) with 1-click controls for Auto-Polygroups, Vertex AO computation, and bounding-box alignment.

## [2.33.0] - 2026-12-01 - Generation 2: "UV Laplacian Relax, Attribute Transfer & Flat Hard-Surface Subdivide"
### Added
- **UV-Space Laplacian Relax & Pin-Border Smooth (`crates/geo-kernel/src/uv_smooth.rs`)**:
  - Added `Mesh::smooth_uv_coordinates` to relax 2D `Vertex::uv` coordinates across 1-ring neighborhoods while pinning open UV borders/seams and respecting `sculpt_mask`.
- **Polypaint & Sculpt Mask Attribute Transfer (`crates/geo-kernel/src/attribute_transfer.rs`)**:
  - Added `Mesh::transfer_attributes_from` to transfer vertex `color` (Polypaint RGBA), `sculpt_mask`, and/or UVs from a source mesh onto a retopologized target mesh.
- **Sharp-Silhouette Flat Subdivide (`crates/geo-kernel/src/edge_subdivide.rs`)**:
  - Added `Mesh::flat_subdivide_once` to subdivide polygon meshes into quads without Catmull-Clark smoothing, preserving hard-surface silhouettes, UVs, masks, and polypaint colors.
- **UV Relax / Transfer / Flat Subdiv HUD (`crates/app/src/ui/overlays/sculpt_uv_transfer_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ UV/Transfer`) with 1-click controls for `Relax UV Coordinates`, `Transfer From Prev Node`, and `Flat Subdivide Once`.

## [2.32.0] - 2026-12-01 - Generation 2: "Mesh Poke, Mask Blur/Sharpen/Grow & Wall Thickness Diagnostics"
### Added
- **Mesh Poke & Star-Split (`crates/geo-kernel/src/mesh_poke.rs`)**:
  - Added `Mesh::poke_faces` to split faces into radial triangles around an inserted centroid vertex with configurable normal spike/quilt offset and `sculpt_mask` respect.
- **Topological Mask Blur, Sharpen, Grow & Shrink (`crates/geo-kernel/src/mask_blur_sharpen.rs`)**:
  - Added `Mesh::filter_sculpt_mask` supporting 1-ring `Blur`, `Sharpen`, `Grow`, and `Shrink` operations on `Vertex::sculpt_mask`.
- **Wall Thickness & Thin-Wall Diagnostics (`crates/geo-kernel/src/wall_thickness.rs`)**:
  - Added `Mesh::analyze_wall_thickness` casting inward normal rays against mesh triangles to measure per-vertex wall thickness, flag thin walls below threshold, and bake a Red/Yellow/Green diagnostic heatmap into vertex `color`.
- **Poke / Mask Filter / Wall Check HUD (`crates/app/src/ui/overlays/sculpt_poke_mask_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Poke/Mask`) with 1-click controls for `Poke Unmasked Faces`, `Blur`/`Sharpen`/`Grow`/`Shrink` mask filters, and `Analyze & Bake Heatmap`.

## [2.31.0] - 2026-12-01 - Generation 2: "Panel Loops, Polypaint Curvature Baker & Mirror & Weld"
### Added
- **Polygroup Panel Loops Extruder (`crates/geo-kernel/src/panel_loops.rs`)**:
  - Added `Mesh::apply_panel_loops` to inset and extrude faces grouped by `material_id` polygroup, generating beveled panel caps and recessed seam quads.
- **Polypaint Curvature & Cavity Color Baker (`crates/geo-kernel/src/polypaint_generators.rs`)**:
  - Added `Mesh::bake_polypaint_from_curvature` to evaluate 1-ring discrete curvature/cavity energy and bake a 3-stop gradient (Cavity -> Base -> Ridge) into vertex `color` RGBA while respecting `sculpt_mask`.
- **Mirror & Weld Across Symmetry Plane (`crates/geo-kernel/src/mirror_weld.rs`)**:
  - Added `Mesh::mirror_and_weld` to bisect a mesh along `X`, `Y`, or `Z`, mirror the kept side with reversed face winding, and snap/weld seam vertices within `weld_tolerance`.
- **Panel Loops / Curvature Paint / Mirror & Weld HUD (`crates/app/src/ui/overlays/sculpt_panel_paint_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Panels/Paint`) with 1-click controls for `Extrude Panel Loops`, `Bake Cavity/Ridge Paint`, and `Mirror & Weld`.

## [2.30.0] - 2026-12-01 - Generation 2: "Shell Solidify, Non-Linear Deformers & Shrinkwrap Conform"
### Added
- **Shell / Solidify Thickness Generator (`crates/geo-kernel/src/mesh_solidify.rs`)**:
  - Added `Mesh::solidify_shell` to extrude open surface shells into watertight solids with configurable thickness, offset bias (`-1.0..=1.0`), reversed inner shell winding, and automatic boundary loop rim stitching.
- **Non-Linear Parametric Deformers (`crates/geo-kernel/src/nonlinear_deform.rs`)**:
  - Added `Mesh::apply_nonlinear_deform` supporting `Twist`, `Bend`, `Taper`, and `Spherize` deformations along `X`, `Y`, or `Z` axes, centered on the bounding box and respecting `sculpt_mask`.
- **Shrinkwrap & Surface Conform (`crates/geo-kernel/src/mesh_shrinkwrap.rs`)**:
  - Added `Mesh::shrinkwrap_to_target` using exact triangle closest-point projection with blend strength, normal offset, optional max distance, and `sculpt_mask` protection.
- **Solidify / Deform / Shrinkwrap HUD (`crates/app/src/ui/overlays/sculpt_solidify_deform_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Solidify/Deform`) for 1-click shell solidification, Twist/Bend/Taper/Spherize deformation, and Shrinkwrap surface conforming.

## [2.29.0] - 2026-12-01 - Generation 2: "Mesh Slice, ArrayMesh & Ridge Sharpen / Auto-Crease"
### Added
- **Mesh Slice & Polygroup Split (`crates/geo-kernel/src/mesh_slice.rs`)**:
  - Added `Mesh::slice_plane` to slice any mesh along an arbitrary 3D plane without discarding either half, creating shared watertight boundary vertices along straddling edges and partitioning positive/negative faces into distinct material groups.
  - Added `Mesh::split_into_halves` to split a mesh into two independent capped halves.
- **ArrayMesh Instance Generator (`crates/geo-kernel/src/array_mesh.rs`)**:
  - Added `Mesh::build_array_mesh` and `Mesh::apply_array_mesh` supporting `Linear`, `Radial`, and `Grid` instancing with progressive translation, Euler rotation, and per-step scaling while preserving UVs, sculpt masks, polypaint colors, and material IDs.
- **Curvature-Driven Ridge Sharpen & Auto-Crease (`crates/geo-kernel/src/ridge_sharpen.rs`)**:
  - Added `Mesh::sharpen_ridges_and_auto_crease` evaluating dihedral angles across manifold edges to tag subdivision creases and applying normal-projected Laplacian unsharp-mask displacement to sharpen ridges while respecting `sculpt_mask`.
- **Slice / Array / Ridge Sharpen HUD (`crates/app/src/ui/overlays/sculpt_slice_array_hud.rs`)**:
  - Added floating HUD accessible from the Sculpt Radial HUD (`⬡ Slice/Array`) with 1-click `Slice Y=0`, `Slice X=0`, `Apply ArrayMesh`, `Sharpen + Crease`, and `Auto-Crease Only` controls.

## [2.4.0] - 2026-11-30 - Generation 2: "Screen-Space Stencils, Face Sets Polygrouping & 3D VDM Engine"
### Added
- **Screen-Space Viewport Stencil Projection HUD (`crates/app/src/ui/overlays/sculpt_stencil_overlay.rs`)**:
  - Implemented interactive 2D stencil projection mask (ZBrush / Mudbox Stencil paradigm) allowing surface details to be stroked directly through screen-space into 3D digital clay geometry.
  - Floating compass controller with real-time sliders for Stencil **Scale** (`50..600px`), **Angle / Rotation** (`-π..π`), and **Opacity** (`0.1..0.8`).
  - Procedural alpha pattern selection (`Leather`, `ChippedStone`, `Knurl`, `Pores`, `Noise`, `Scales`).
  - Stencil boundary frame and crosshair guidelines rendered live across the viewport canvas.
  - Fast keyboard toggle `Shift+S` and dedicated Left Shelf Tile for 1-click stencil activation.
- **Face Sets (Polygroups) Topological Visualizer & Mask Conversion (`crates/app/src/ui/overlays/sculpt_facesets_overlay.rs`)**:
  - Implemented viewport overlay rendering distinct translucent pastel color coding for each defined FaceSet / Polygroup (`Shift+F`).
  - **Convert Mask to Face Set (`Ctrl+W`)**: Automatically assigns all faces with painted mask weights to a brand new FaceSet with an auto-assigned palette color, immediately clearing the mask for high-velocity topological segmentation.
  - **Clear Mask (`Alt+M`)**: 1-click unmasking across all vertices in the active mesh.
  - Direct FaceSet isolation and visibility filtering for high-performance localized sculpting.
- **3D Vector Displacement Mesh (VDM) Stamping Engine (`crates/geo-kernel/src/stroke.rs`)**:
  - Implemented `Mesh::apply_vdm_stamp` delivering true 3D vector displacements $\Delta \mathbf{p} = \mathbf{T} \cdot dx + \mathbf{B} \cdot dy + \mathbf{N} \cdot dz$ in tangent space.
  - Native support for geometric undercuts, overhangs, horns, and scales that scalar normal displacement cannot physically produce.
  - Added unit test suite verifying both positive normal ($Z$) and lateral undercut ($X$) displacements.

## [2.3.0] - 2026-11-30 - Generation 2: "Sculpt Magic: Multiresolution HUD, Quick Radial Palette & LazyMouse Leash"
### Added
- **Floating Multiresolution Level HUD (`crates/app/src/ui/overlays/sculpt_multires_hud.rs`)**:
  - Implemented an unobtrusive floating HUD card anchored in the top-right of the viewport for real-time Catmull-Clark multi-resolution level tracking.
  - Interactive level pips (`[1] [2] [3] [4] [5]`) allowing 1-click jumps between subdivision levels with live polycount telemetry (`X/Y Levels | Verts | Quads`).
  - Seamless non-destructive level navigation shortcuts:
    - `Ctrl+D`: Subdivide mesh to the next Catmull-Clark limit level (up to level 5).
    - `D`: Step up to a finer subdivision level.
    - `Shift+D`: Step down to a coarser subdivision level for rapid large-scale anatomical blocking.
- **Spacebar & Right-Click Quick Radial HUD (`crates/app/src/ui/overlays/sculpt_radial_hud.rs`)**:
  - Implemented an instantaneous floating radial control palette summoned right under the artist's stylus with `Spacebar` or `Right-Click` without moving off the model.
  - Integrated 2x6 tactile brush palette (`Draw`, `Clay`, `Buildup`, `Smooth`, `Inflate`, `Flatten`, `Scrape`, `Polish`, `Grab`, `Pinch`, `Snake`, `Mask`) with active terracotta glows.
  - Interactive continuous sliders for **Brush Radius** and **Brush Strength**.
  - 1-click procedural alpha stencil selector (`None`, `Leather`, `Stone`, `Knurl`, `Pores`, `Noise`, `Scales`).
  - Quick toggles for `Invert (+/-)`, `Symmetry X`, and `LazyMouse [ON/OFF]`.
- **LazyMouse Trailing Leash Cord & Stabilizer (`crates/app/src/ui/overlays/tools.rs`, `painting_drag.rs`)**:
  - Integrated elastic drag leash stabilization inspired by ZBrush LazyMouse and Blender Smooth Stroke.
  - Real-time viewport overlay rendering:
    - Glowing terracotta elastic tether cord connecting the cursor position and the trailing stabilizer tip.
    - Active anchor bead indicating the precise point of digital clay displacement.
    - Slack damping prevents accidental localized divoting when positioning the stylus.
  - Fast keyboard toggle `Shift+L` for instant leash enable/disable with status HUD feedback.

## [2.2.3] - 2026-11-30 - Generation 2: "Clean Sculptor Ribbon & Sculpting Workspace Architecture"
### Fixed
- **Top Ribbon Scrollbar Elimination in Sculpt Mode (`crates/app/src/ui/top_menu/quick_controls.rs`)**:
  - Identified and removed CAD-specific surfacing and snapping tools (`Combs`, `Plane`, `Mirror`, `Snap`, `Grid Increment`, `Surf Snap`) when in `InteractionMode::Sculpt`.
  - Reclaimed >380px of horizontal ribbon width, permanently preventing horizontal layout overflow and eliminating the horizontal scrollbar in digital sculpting mode.
  - Compacted `Wire` and `Grid` viewport toggle buttons into streamlined icon buttons with rich tooltips.
- **Dedicated Sculpting Workspace Tab Integration (`crates/app/src/ui/workspaces.rs`)**:
  - Added `Self::Sculpting` to `WorkspaceTemplate::ALL`, surfacing "Sculpting" directly into the top workspace switcher ribbon alongside `General`, `Hard-Surface`, `CAD Precision`, `UV & Retopo`, and `LookDev`.
  - Updated workspace template metadata unit test suite to assert full 6-template array consistency.

## [2.2.2] - 2026-11-30 - Generation 2: "SculptForge-Style Dedicated Shelf Architecture & Quick Dock"
### Added
- **Iconic Left Shelf Sculpt Tiles (`crates/app/src/ui/overlays/sculpt_tiles.rs`)**:
  - Implemented the 4 tactile square sculptor preview tiles inspired by ZBrush and SculptForge:
    - **Active Brush Tile**: Displays active brush symbol (`DRAW`, `CLAY`, `BLD`, `SMTH`, `INFL`, `FLAT`, `SCRP`, `POL`, `GRAB`, `SNK`, `CLTH`, `MASK`) and name with click-to-cycle navigation.
    - **Stroke Mode Tile**: Direct tile for `Dots`, `DragRect`, `DragDot`, `Airbrush`, and `Anchored` stroke deposition.
    - **Alpha Texture Tile**: Direct tile displaying current procedural alpha stencil (`None`, `Leather`, `Stone`, `Knurl`, `Pores`, `Noise`, `Scales`).
    - **MatCap LookDev Tile**: Direct tile for 1-click cycling between `MatCap Clay`, `Red Wax`, `Chrome`, `Normal`, and `Studio` shaders.
- **Floating Horizontal Sculpt Brush Dock (`crates/app/src/ui/overlays/sculpt_dock.rs`)**:
  - Implemented a sleek horizontal brush dock floating at the bottom center of the canvas containing tactile pill buttons for all 14 sculpting brushes with vibrant terracotta selection glows and hotkey badges.
- **Live Polycount HUD Badge (`crates/app/src/ui/top_menu/quick_controls.rs`)**:
  - Added live vertex and face count telemetry (`6.1kV | 6.1kF`) right in the sculpt context header for real-time density monitoring.

## [2.2.1] - 2026-11-30 - Generation 2: "Dedicated Sculptor UI/UX & Digital Clay Canvas"
### Added
- **Digital Clay Quad-Sphere Primitive (`crates/geo-kernel/src/primitives/curved.rs`)**:
  - Implemented `create_clay_sphere(radius, subdivisions)`: an all-quad normalized cube projection sphere with uniform quad distribution, zero polar pinching, seamless manifold welding, and analytical smooth spherical normals. Default 4 subdivision levels yields 6,144 quads and 6,146 silky-smooth vertices.
- **Dedicated Sculpt Brush Palette (`crates/app/src/ui/overlays/tool_strip.rs`)**:
  - Replaced generic CAD modeling tools in Sculpt Mode with a dedicated vertical Brush Palette providing 1-click access and active state highlighting for all 14 sculpting brushes: `Draw [D]`, `Clay [C]`, `Clay Buildup [B]`, `Smooth [Shift]`, `Inflate [I]`, `Flatten [F]`, `Scrape [S]`, `Polish [P]`, `Grab [G]`, `Pinch`, `Crease`, `Snake [K]`, `Cloth`, and `Mask [M]`.
  - Added live `DynTopo [ON/OFF]` and `Invert (+/-)` toggle controls with rich tooltips.
- **Sculpt Context Header (`crates/app/src/ui/top_menu/quick_controls.rs`)**:
  - Added `Sculpt` mode pill to top ribbon alongside `Object`, `Edit`, `Curve`, `Sketch`.
  - Replaced sub-element (Vert/Edge/Face) and CAD transform tools in Sculpt Mode with active Brush picker dropdown, real-time Radius and Strength sliders, Invert stroke toggle, X/Y/Z Mirror Symmetry pills, and Live DynTopo indicator.
- **Real-Time Sculpting Mouse Stroke & 3D Brush Ring Cursor (`crates/app/src/input/mouse/`)**:
  - Integrated live raycasted 3D circular brush cursor overlay projected directly onto the digital clay surface, dynamically color-coded by active brush type and invert state.
  - Connected Left Mouse Button drag in Sculpt Mode to real-time `sculpt_step` displacement with bilateral and radial symmetry reflection, GPU mesh syncing, and automatic normal recalculation.
  - Implemented ZBrush-style background orbiting: clicking empty canvas orbits view, while clicking clay begins sculpting stroke without accidental object deselection.
- **Dedicated Sculpting Hotkeys (`crates/app/src/input/keyboard/sculpt_mode.rs`)**:
  - Added fast brush switching shortcuts (`D`, `C`, `B`, `I`, `F`, `S`, `P`, `G`, `K`, `M`), symmetry toggle (`X`), brush radius adjustment (`[` and `]`), and strength adjustment (`-` and `+`).

## [2.2.0] - 2026-11-30 - Generation 2: "The Production Sculptor & Retopology Suite" Release

### Added
- **Sculpt Studio LookDev & Curated MatCap Switcher (`crates/app/src/ui/inspector/sculpt.rs`)**:
  - Integrated 1-click studio MatCap switcher directly into the Sculpt Inspector header: `MatCapClay` (earthy clay), `MatCapRedWax` (ZBrush classic), `MatCapChrome` (high-gloss specularity check), `NormalInspection` (surface curvature diagnostic), and `Studio`.
- **Integrated Auto-Retopology & Remeshing Suite (`crates/app/src/ui/inspector/sculpt.rs` & `actions/modeling/mesh_ops.rs`)**:
  - **DynaMesh Voxel Remesher**: 1-click volumetric union and remesh operator (`trigger_voxel_remesh`) fusing disjoint primitive blocks into a seamless, watertight manifold surface.
  - **QuadriFlow 4-RoSy Auto-Retopology**: Field-aligned quad generator (`trigger_quadriflow_retopo`) generating clean production all-quad edge loops with configurable target quad count.
  - **Silhouette-Preserving Fast Decimation**: High-poly QEM reduction operator (`trigger_decimate_mesh`) with adjustable ratio slider for lightweight cage generation.
- **Production Map Baking Integration (`crates/app/src/ui/inspector/sculpt.rs`)**:
  - Direct bridge to the PBR Texture Baker dialog for 1-click generation of 32-bit MikkTSpace Tangent Normal maps, EXR Displacement/Height maps, Ambient Occlusion, and Curvature maps from high-poly sculpts to low-poly cages.

## [2.1.0] - 2026-11-30 - Generation 2: "The Precision Sculptor" Release

### Added
- **Face Sets & Polygroups Engine (`crates/geo-kernel/src/face_sets.rs`)**:
  - Implemented high-performance per-face grouping (`FaceSetRegistry`, `FaceSet`) with high-contrast 12-color visual palette.
  - Topological region isolation: `grow_set`, `shrink_set`, `isolate_set`, `show_all`, `invert_visibility`, and automatic island detection `from_loose_parts`.
  - FaceSet Automasking (`allows_stroke`): restricts brush deformations to active FaceSet, preventing accidental bleeding into adjacent geometric lips, eyelids, and fingers.
- **Stroke Dynamics & 3D Vector Displacement (`crates/geo-kernel/src/stroke.rs`)**:
  - Added 5 stroke deposition modes (`StrokeMode`): `Dots` (continuous track), `DragRect` (interactive click-drag scaling/rotation), `DragDot` (single positioned stamp), `Airbrush` (continuous accumulation), and `Anchored`.
  - Native 3D Vector Displacement Mesh (VDM) stamping (`VdmStamp`) supporting true undercuts and overhangs with procedural presets: `Curved Horn (VDM)` and `Dragon Scale (VDM)`.
- **Radial Rotational Symmetry Engine (`crates/geo-kernel/src/stroke.rs` & `input/mouse/painting_drag.rs`)**:
  - Rotational symmetry around $X, Y, \text{or } Z$ axis with configurable multiplicity from 2 to 64 segments.
  - Real-time transformed stroke projection during live viewport drag sculpting.
- **Expanded Procedural Alpha Stencils (`crates/geo-kernel/src/sculpt.rs`)**:
  - Added 4 procedural alpha noise profiles: `Leather` (cellular pebble grain), `ChippedStone` (faceted crystalline relief), `Knurl` (diamond cross-hatch grip), and `Pores` (high-frequency organic micro-porosity).
- **Interactive Sculpt Inspector Panels (`crates/app/src/ui/inspector/sculpt.rs`)**:
  - Live Non-Destructive Sculpt Layers UI: `+ Add Layer`, real-time opacity slider ($0.0 \to 2.0$), blend mode dropdown, mute/solo toggles, and `Flatten All`.
  - Face Sets & Polygroups UI: `+ New FaceSet`, `Show All`, `Invert Vis`, per-set visibility & lock toggles.
  - Stroke mode picker and Radial Symmetry controls.
  - Expanded test suite to **552 passing unit and integration tests** with zero warnings under `-D warnings`.

## [2.0.0] - 2026-11-30 - Generation 2: "The Sculptor" Official Launch

### Added
- **Pillar I & II: Non-Destructive Sculpt Layers & Multi-Resolution Hierarchy (`crates/geo-kernel/src/sculpt_layers.rs` & `multires.rs`)**:
  - Mudbox/ZBrush-style non-destructive sculpt layer stack (`SculptLayerStack`, `SculptLayer`) enabling multi-layer detail sculpting (secondary forms, pores, wrinkles, facial expressions).
  - Per-layer real-time opacity scaling, mute, and solo controls.
  - 4 advanced composition blend modes: `Additive` (linear delta accumulation), `Subtractive` (inward carving), `Multiply` (surface relief amplification), and `Replace` (underlying displacement override).
  - In-place `merge_down` and `flatten_all` operations for consolidated baking without data loss.
  - Full Catmull-Clark Multi-Resolution hierarchy integration with automatic per-level layer stacks and differential stroke capture.
- **Pillar III: Expanded Master Brush Engine (`crates/geo-kernel/src/sculpt.rs`)**:
  - `ClayBuildup`: Layered clay buildup with sharp rectangular chisel borders mimicking physical oil clay.
  - `Scrape`: Aggressive angular faceting brush planing off surface peaks for hard-surface concept design.
  - `Polish`: Bilateral feature-preserving smoothing brush that polishes planar regions while maintaining sharp creases.
  - `Cloth`: Localized real-time cloth simulation brush synthesizing compression folds and natural drapery tension.
- **Pillar IV: Lazy-Mouse Trailing Stabilizer (`crates/geo-kernel/src/sculpt.rs`)**:
  - Spring-mass damping stabilizer (`LazyMouse`) with configurable trailing rope radius and tracking elasticity for pristine stroke precision.
- **Pillar V: Precision Automasking Engine (`crates/geo-kernel/src/sculpt.rs`)**:
  - `automask_backface`: Surface normal screening that shields back-facing geometry on thin meshes (ears, fingers, wings, cloth).
  - `automask_cavity`: High-concavity crevice detection damping brush displacement inside tight folds and seams.
- **Dedicated Sculpting Studio Workspace & Inspector (`crates/app/src/ui/inspector/sculpt.rs`, `workspaces.rs`, `welcome_hub.rs`)**:
  - Revamped Sculpt Inspector with categorized brush grids (`Clay & Form`, `Hard Surface & Polish`, `Detail, Deform & Cloth`), rich contextual tooltips, mask action triggers, and live DynTopo controls.
  - First-class "Organic Sculpting" project template in Welcome Hub loading the optimized sculpting workspace with MatCap Clay shading and 3D modeling sphere.

## [1.27.17] - 2026-11-30 - v1.x LTS Capstone & Community Health Patch

### Added
- **Community Health & Security Standards**:
  - Added [SECURITY.md](SECURITY.md) defining vulnerability disclosure policies, supported LTS versions, and private reporting channels.
  - Added [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) establishing inclusive community participation standards, enforcement scope, and reporting guidelines.
  - Formally sealed the `v1.27.x` series in [ROADMAP.md](ROADMAP.md) as the definitive Long-Term Stable (LTS) Pure Modeling & CAD milestone.

### Fixed
- **Repository Accuracy & Test Badge Synchronization**:
  - Updated the test suite badge in [README.md](README.md) to reflect the full 530 passing workspace unit, integration, and CAD pipeline tests.

## [1.27.16] - 2026-11-30 - Zero-Tofu Custom Vector Icon Engine & Universal Clean Typography Patch

### Added
- **Pure Vector Icon Engine (`crates/app/src/ui/icons.rs`)**:
  - Implemented crisp, DPI-independent vector icon rendering directly onto `egui::Painter` using lines, arcs, rectangles, and geometric shapes.
  - 13 custom-engineered CAD/3D modeling vector icons: `Translate` (4-way directional cross with arrowheads), `Rotate` (circular orbit arc with direction arrow), `Scale` (anchor box with bounding expansion), `Vertex` (connected wireframe edges with central vertex hub), `Edge` (polygon boundary with dual vertices), `Face` (isometric quad with shaded fill), `Wireframe` (isometric box wireframe), `Combs` (porcupine curvature comb arc), `Grid` (coordinate ground grid), `Workplane` (parametric CAD construction sheet with normal indicator), `Symmetrize` (mirror centerline with opposing triangles), `Snap` (precision horseshoe magnet), and `SurfaceSnap` (reference surface contour with drop projection).
  - Introduced `icon_button` (compact square icon toggle) and `icon_text_button` (hybrid vector icon with label) guaranteeing crisp vector display with 0 missing glyph tofu boxes on any platform or display DPI.

### Fixed
- **Complete Elimination of Font Tofu Square Glyphs (`[?]`) Across Entire UI**:
  - Replaced unsupported Plane 1 emojis and unicode symbols in `quick_controls.rs` with the custom vector icon engine and clean, elegant typography.
  - Eliminated emoji tofu prefixes across `Welcome Hub` (`welcome_hub.rs`), `Help & Tutorials` (`help_tutorials.rs`), `Inspector Tabs` (`assembly.rs`, `cam.rs`, `design_table.rs`, `drafting.rs`, `generative.rs`, `materials.rs`, `mechanical.rs`), and interactive `Walkthrough Overlays` (`walkthrough.rs`, `walkthrough_actions.rs`, `walkthrough_crate.rs`).
  - Standardized Left Tool Strip (`crates/app/src/ui/overlays/tools.rs`) with uniform 78px button sizing, zero truncation, and rich multi-line contextual tooltips.

## [1.27.15] - 2026-11-30 - Viewport Ribbon Iconization & Universal Rich Tooltips Patch

### Added
- **Compact Viewport Ribbon Iconization (`crates/app/src/ui/top_menu/quick_controls.rs`)**:
  - Iconized transform tools (`✢` Move, `↻` Rotate, `⤢` Scale) saving ~130px of horizontal space and completely eliminating the viewport ribbon horizontal scrollbar on standard displays.
  - Iconized sub-element levels (`• Vert`, `╱ Edge`, `■ Face`) with quick key indicators (`1`, `2`, `3`).
  - Added clean glyph identifiers to viewport options (`⬡ Wire`, `⑃ Combs`, `▦ Grid`, `▱ Plane`, `⧉ Mirror`, `🧲 Snap`, `◬ Surf`).
- **Comprehensive Multi-Line Beginner-Friendly Tooltips Across Entire UI**:
  - Every ribbon button, dropdown, and tool now provides multi-line explanations with shortcut keys and functional descriptions.
  - Iconized left vertical toolbar (`crates/app/src/ui/overlays/tools.rs`) with rich contextual tooltips: `⬚ Select`, `✢ Move`, `↻ Rotate`, `⤢ Scale`, `📏 Measure`, `⫾ Align`, `✂ Cutter`, `⮑ Push-Pull`, `🧰 Kitbash`, `✒ Curve`, `☊ Nodes`, `◧ UV`, `⌨ Console`.
  - Right-anchored toggle buttons now feature expressive icons and clear hover labels (`⚙ Inspector`, `📑 Outliner`, `📊 HUD`, `🔨 Tools`).

## [1.27.14] - 2026-11-30 - UI/UX Architecture & Beginner-Friendly Hierarchy Patch

### Added
- **Categorized Two-Row Inspector Tab Bar (`crates/app/src/ui/inspector/tabs.rs`)**:
  - Replaced the overwhelming 23-button flat word-cloud with 4 intuitive domain categories: `Object`, `CAD Design`, `Analyze & Make`, and `Advanced`.
  - Added plain-English contextual tooltips and descriptions for every tab.
  - Implemented beginner-friendly "Nothing selected" guidance cards explaining how to select, add geometry, and navigate tools.
  - Decomposed `crates/app/src/ui/inspector/mod.rs` from an oversized 633 lines down to a clean, cohesive 302 lines (under the 630-line ceiling).
  - Added comprehensive unit tests for tab uniqueness, categorization, and selection requirements.

### Fixed
- **Welcome Hub Modal Stacking & Viewport Bleed-Through**:
  - Suspended all 3D viewport calipers, dimensions, and floating HUDs during modal dialog display, preventing overlays from bleeding over the welcome screen.
  - Added an ambient dimmed backdrop (`egui::Order::Middle`) behind the Welcome Hub with `Order::Foreground` elevation.
  - Bound version string dynamically to `CARGO_PKG_VERSION` instead of static `v1.0.0`.
  - Balanced button widths and layouts for starter templates, tutorials, and command search.
- **Left Viewport Toolbar Clarity**:
  - Widened tool strip from 52px to 68px and replaced cryptic 3-letter abbreviations with clear names: `Rotate`, `Measure`, `Cutter`, `Push-Pull`, `Kitbash`, `Curve`, `Console`.
- **Top Quick Controls Polish**:
  - Replaced ambiguous labels (`Comb` -> `Combs`, `Plane` -> `Workplane`, `Sym` -> `Symmetrize`, `Hull` -> `Surface Snap`) with descriptive tooltips.
- **HUD Offset Protection**:
  - Adjusted Scene Statistics HUD default offset to 90px to prevent visual clipping with the left vertical toolbar.
- **Clean Modifier Stack Naming**:
  - Renamed third-party "3ds Max Modifier Stack" heading to clean, professional "Modifier Stack".

## [1.27.13] - 2026-11-30 - CAD Pipeline Verification, CI & Formatting Patch

### Added
- `cad_pipeline_tests.rs`: end-to-end tests of sketch -> extrude -> facing/drilling/roughing CAM -> validated G-code, plus failure and undo paths.
- CI step that builds `core-math` and `geo-kernel` standalone and runs the standalone example.

### Fixed
- Workspace formatted with `cargo fmt` so the CI formatting gate passes (it was failing on 513 diffs).
- README no longer claims every file is within the 630-line ceiling; 17 files exceed it and are listed as roadmap work.

## [1.27.12] - 2026-11-30 - Repository Health, Licensing & Documentation Accuracy Patch

### Added
- `LICENSE` (MIT) and `ROADMAP.md` separating implemented, partial, and planned work.
- `crates/geo-kernel/examples/standalone_mesh.rs` plus `examples/README.md`: kernel usage with no UI, wgpu, or path tracer.
- `.github` issue templates (bug, feature) and pull request template.
- README: plain one-sentence definition and quick start at the top, Contributing section.

### Fixed
- README wgpu version corrected to 22 (matches `Cargo.toml`).
- Test count synchronized to 524 in README and `docs/DEVELOPER_GUIDE.md`.
- README now states that Python/Lua runners are lightweight built-in interpreters, not embedded CPython/Lua.
- `docs/CONTRIBUTING.md` clone URL and directory corrected.

## [1.27.11] - 2026-11-30 - FEA Structural Stress & Von Mises False-Color Viewport Heatmap Patch

### Added
- **FEA Structural Stress Viewport Heatmap Overlay (`fea_overlay.rs`)**:
  - Implemented 3D false-color stress tensor heatmap rendering directly on deformed nodes via Jet/Rainbow gradient mapping (Blue = minimum stress $\to$ Cyan $\to$ Green $\to$ Yellow $\to$ Red = peak Von Mises equivalent stress).
  - High-stress glow halos on nodes with stress exceeding 80% of peak.
  - Floating Peak Stress Hot-Spot badge (`⚡ PEAK: {:.1} MPa`) with displacement readout and `[YIELD EXCEEDED]` plastic deformation warning with leader line connecting to the critical node.
  - Structural Engineering Telemetry HUD Card with Factor of Safety (FoS) rating pill (`SAFE`, `MARGINAL YIELD`, `CRITICAL FAILURE`), peak Von Mises stress, peak displacement (mm), and solved node count.
  - Viewport Stress Colormap Legend gradient bar with graduated MPa scale markers on the right sidebar.
- **FEA Inspector Live Binding & State Synchronization (`crates/app/src/ui/inspector/fea.rs`)**:
  - Wired simulation output directly to `state.fea_report`, `state.show_fea_heatmap`, and `state.fea_node_id`.
  - Added viewport heatmap display toggle checkbox and "Clear Heatmap" control for quick reset.

## [1.27.10] - 2026-11-30 - 2D Engineering Drawing Sheet & Orthographic Multi-View (HLR) Overlay Patch

### Added
- **2D Technical Drawing Sheet Viewport Overlay (`drafting_sheet_overlay.rs`)**:
  - Implemented 2D engineering blueprint sheet overlay (ISO A4/A3/A2, ANSI A/B/C) with standard outer border and inner margin frame.
  - Multi-view orthographic and isometric layout (Front, Top, Right, Isometric) generated via Hidden Line Removal (HLR).
  - Outlines rendered with dual line weights: visible boundary edges in solid high-contrast white (`#F8FAFC`), hidden internal features in dashed slate (`#64748B`).
  - Standard Title Block in bottom-right corner displaying part title, part number, projection standard (Third-Angle ANSI vs First-Angle ISO), and sheet format name.
  - Linear dimension calipers and extension line annotations.
- **Drafting Inspector Full State Persistence (`crates/app/src/ui/inspector/drafting.rs`)**:
  - Bound sheet format dropdown, projection standard radio buttons, scale selector, title, and part number fields to persistent `DraftingUiState`.
  - Wired live multi-view sheet generation directly to `state.active_drawing_sheet` with viewport display toggle and clear controls.

## [1.27.9] - 2026-11-30 - CAD Sheet Metal Flat Pattern 2D Projection & Press-Brake Bend Overlays Patch

### Added
- **2D CNC Flat Pattern Viewport Overlay (`sheet_metal_overlay.rs`)**:
  - Implemented 2D engineering blueprint canvas directly in the viewport for unfolded sheet metal parts:
    - Outer laser/punch cutting perimeter contour rendered in high-contrast cyan (`#22D3EE`).
    - Press-brake bend centerlines color-coded by direction: Bend UP in magenta (`#D8B4FE`) and Bend DOWN in amber (`#FBBF24`).
    - Floating press-brake operator callout tags showing bend sequence, direction, angle, and bend allowance (e.g. `BEND UP #1: 90° (BA=3.6)`).
    - Caliper dimension lines and millimeter readout tags along blank width and length axes.
  - Engineering title block header with blank dimensions ($W \times L$ mm), sheet thickness, bend count, and DIN 6935 neutral-axis indicator.
- **Sheet Metal Inspector State Persistence (`crates/app/src/ui/inspector/sheet_metal.rs`)**:
  - Persisted material presets (Mild Steel $K=0.44$, Aluminum $K=0.40$, Stainless $K=0.45$), thickness, and bend radius.
  - Bound 1-click CNC unfolding directly to `state.flat_pattern` with live viewport display toggle and pattern clearance controls.

## [1.27.8] - 2026-11-30 - Assembly Kinematic Mate Connector Triads & Exploded Trails Patch

### Added
- **CAD Kinematic Mate Connector Triad Overlays (`assembly_mate_overlay.rs`)**:
  - Implemented 3D RGB coordinate triad glyphs (Red = X tangent alignment axis, Green = Y binormal, Blue = Z mating axis) rendering at mate connector origins attached to parent and child bodies.
  - Connector origin anchor halo discs and component name identifiers.
  - Dashed kinematic joint relationship lines connecting mated bodies with floating constraint badges (`⚡ Revolute (Hinge)`, `⚡ Coincident (Planar)`, `⚡ Concentric (Axial)`, `⚡ Prismatic (Slider)`, `⚡ Cylindrical`, `⚡ Fixed Weld`) and alignment mode (`[Opposed]` / `[Flush]`).
- **3D Exploded View Disassembly Trail Lines (`assembly_mate_overlay.rs`)**:
  - Viewport visualization of 3D dashed trajectory lines connecting assembled origins to displaced component positions.
  - Live distance dimension tags (e.g. `50.0mm Trail`) and origin/destination target markers.
- **Assembly Inspector Full State Binding (`crates/app/src/ui/inspector/assembly.rs`)**:
  - Bound parent/child body selectors, joint type dropdown, alignment radio buttons, and offset fields to persistent `AssemblyUiState`.
  - Added live `active_mates` registry with dynamic constraint solving, viewport display toggle, and mate removal controls.
  - Connected interactive exploded view displacement scrubber with live trail line updates and "Reset Assembly" recovery.

## [1.27.7] - 2026-11-30 - CAD Mold Draft Angle Visual Heatmap Patch

### Added
- **CAD Mold Draft Angle Visual Heatmap Viewport Overlay (`mold_draft_overlay.rs`)**:
  - Implemented 3D false-color diagnostics overlay evaluating draft angles across injection-molded parts:
    - Positive draft surfaces ($\ge \theta_{\text{min}}$) rendered with green release markers.
    - Zero/near-vertical draft drag surfaces ($|\theta| \le \epsilon$) rendered with warning yellow caution markers.
    - Negative draft undercuts ($\theta < 0^\circ$) rendered with alert crimson indicators and floating dimension callouts (`∠ -X.X° Undercut`).
  - Interactive 3D Mold Draw Direction Vector glyph showing the tooling parting and ejection vector.
  - Floating Mold Tooling Telemetry HUD displaying minimum draft angle threshold, 2-plate demoldability verdict, positive/zero/undercut area percentages, and total surface area.
- **Mold Inspector Heatmap Integration (`crates/app/src/ui/inspector/mold.rs`)**:
  - Wired live `RunDraftAnalysisCommand` results directly to `state.draft_report` and `state.show_draft_heatmap`.
  - Added "Viewport Draft Heatmap" toggle checkbox and "Clear Heatmap" button.

## [1.27.6] - 2026-11-30 - CAD Precision Caliper & Angle Overlays Patch

### Added
- **3-Point Vertex Corner Angle Caliper (`mesh_features.rs`)**:
  - Implemented live corner angle measurement overlay when 3 vertices are selected in Edit Mode.
  - Automatically identifies the corner apex via topological edge adjacency or selection order, computing the exact interior angle in degrees ($\theta = \arccos(\hat{u} \cdot \hat{v})$).
  - Renders yellow angle arm guides, arc curves, and a floating badge (e.g. `∠ 90.0°`).
- **Selected Edge Length Calipers (`mesh_features.rs`)**:
  - Displays live 3D dimension badges at the midpoint of selected edges in Edge Selection Level (e.g. `1.500m`), giving instant dimensioning feedback while modeling.
- **Selected Face Total Surface Area Caliper (`mesh_features.rs`)**:
  - Computes the true 3D polygon surface area across all selected faces via cross-product summation.
  - Renders a floating area badge at the selection centroid (e.g. `Area: 1.4520 m²` or `Total Area: 3.2500 m² (4 Faces)`).

## [1.27.5] - 2026-11-30 - CAM 3D Toolpath & CNC Machining Viewport Overlay Patch

### Added
- **3D CAM CNC Toolpath Viewport Overlay (`cam_toolpath_overlay.rs`)**:
  - Implemented 3D toolpath visualization directly in the viewport:
    - Rapid traverse moves (G00) rendered in bright yellow (`#FACC15`) at clearance planes.
    - Retract moves to safe Z rendered in safety orange (`#FB923C`).
    - Z-axis vertical plunge cuts into raw stock rendered in crimson red (`#F43F5E`).
    - Linear (G01) and circular arc cutting passes rendered in vibrant cyan (`#22D3EE`).
    - Coordinate start marker (green halo labeled `START (WCS G54)`) and program end marker (red halo labeled `END (M30)`).
  - Floating CNC Machining Telemetry HUD badge in the viewport displaying active operation type, tool name/diameter, total trajectory points, cut distance (m), rapid distance (m), and estimated cycle time (min).
- **CAM State Synchronization**:
  - Added `cam_toolpath` and `show_cam_toolpath` fields to `AppState`.
  - Added "Show 3D Toolpath in Viewport" toggle and "Clear Toolpath" button to the CAM Inspector panel.

## [1.27.4] - 2026-11-29 - Modeler UI Connection & Inspector Restoration Patch

### Added
- **Top Menu "CAD & Tools" Master Dropdown**:
  - Added a dedicated top-level menu bar entry connecting all 28 modeling engines directly to the UI without requiring command palette searches:
    - *Solid & CAD B-Rep*: 2D CAD Sketcher, Sheet Metal & Edge Flange, Mechanical Fasteners & Gears, Kinematic Assembly Mates, 2D Orthographic Drafting Sheet.
    - *Mesh Topology & Surgery*: Voronoi Fracture & Shatter, Radial Ribs & Structural Webs, OpenVDB Level-Set & Remesh, Corner Table Topological Surgery, Differential Geometry (Laplace-Beltrami), Multi-Kernel Geometry Bridge, Meshlet Cluster DAG.
    - *Engineering & Quality Audit*: CAD Quality Audit & Mass Properties, Mold Draft Angle & Parting Line, FEA Structural Stress Simulation, CAM 3-Axis Toolpath & G-Code, Generative Design & Topology Optimization, Parametric Design Tables & Variables.
- **Inspector Tab Ribbon Restoration**:
  - Restored missing tab buttons for `Fracture`, `Radial`, and `OpenVDB` to the Inspector ribbon bar.
  - Renamed the "Clay" tab button to **"Corner Table"** to reflect its true manifold geometry representation.

### Fixed
- **Live FEA Solver Binding (`fea.rs`)**:
  - Connected the FEA inspection panel directly to the live `FeaReport` computed by `RunFeaSimulationCommand`, replacing hardcoded placeholder values with real peak Von Mises equivalent stress (MPa), true node displacements (mm), exact Factor of Safety (FoS), and elastic/plastic failure diagnostics.
- **Strict Line Limit Compliance**:
  - Cleaned out residual non-modeling blocks from `crates/app/src/ui/inspector/mesh_tools.rs`, reducing it from 767 lines down to 588 lines (strictly complying with $\le 630$ lines).

## [1.27.3] - 2026-11-29 - Animation & Rigging Separation Patch - Modeler Purity Phase 3 (Final)

### Removed
- **Animation & Rigging Decoupled from v1 Modeler UI**:
  - Quarantined `WorkspaceTemplate::Animation` out of `WorkspaceTemplate::ALL`, solidifying the studio workspace ribbon into 5 pure modeling environments (Layout, Hard-Surface, CAD Precision, UV & Retopo, LookDev).
  - Quarantined `StudioDomain::Animation` out of `StudioDomain::ALL`, focusing the domain selector strictly on Hard-Surface/CAD and Complete Suite.
  - Removed "Rigging" (`InspectorTab::Constraints`) and "Physics" (`InspectorTab::Physics`) tabs from the Inspector tab ribbon, reserving the inspector exclusively for geometry transformations, modifiers, materials, and CAD/mesh operations.
  - Removed `InteractionMode::Pose` (Rigging) and `InteractionMode::WeightPaint` from the View Menu mode switcher.
  - Removed `DockTab::Timeline` from the default dock area bottom tab group.
  - Gated animation keyboard hotkeys in `handle_animation_key` so that Spacebar playback and timeline frame scrubbing are suppressed unless the timeline is explicitly active.

### Changed
- **Modeler LTS Final Purity Certification**:
  - Decoupled kinematics, skeletal armatures, and XPBD simulation hooks, cleanly isolating them for the upcoming **v3.0: The Animator** and **v5.0: The Simulator** major releases.
  - Plumb 3D Modeler v1.x is now 100% pure modeling: discrete CAD B-Rep, 7-paradigm kernels, procedural geometry nodes, parametric design tables, and mechanical engineering tools.

## [1.27.2] - 2026-11-29 - Sculpting Separation Patch - Modeler Purity Phase 2

### Removed
- **Sculpting Contamination Decoupled from v1 Modeler UI**:
  - Removed `InteractionMode::Sculpt` from active selection cycling (`Tab` key strictly toggles between Object and Edit modeling modes).
  - Removed `WorkspaceTemplate::Sculpting` from the main studio workspace ribbon bar (`WorkspaceTemplate::ALL`), reserving the studio ribbon for pure modeling workflows (Layout, Hard-Surface, CAD Precision, UV & Retopo, LookDev).
  - Removed Sculpt Mode options from Top Ribbon Mode selector and Quick Controls bar.
  - Removed Sculpt Brush button from Viewport Left Overlay Toolbar.
  - Removed Sculpt Mode Context Menu from viewport right-click handler.
  - Removed Sculpt / Grooming panel sections from Inspector Tools tab and mesh tools.
  - Disconnected `is_sculpting` stroke hooks from mouse button and drag listeners, making mouse drag purely dedicated to modeling, transform gizmos, sketch drafting, and vertex/face selections.

### Changed
- **Modeler LTS Domain Purity**:
  - Isolated the 40 geometric modeling domains so that v1 strictly contains discrete CAD, B-Rep, and polygonal modeling tools, eliminating cross-domain coupling with the upcoming **v2.0: The Sculptor**.

## [1.27.1] - 2026-11-29 - Modeler LTS Hardening & Sculpting Decoupling Phase 1

### Changed
- **Generational Product Roadmap Realignment**:
  - Formally elevated **The Sculptor to Version 2.0** as its own dedicated ground-up major generation (ZBrush-class digital clay, Multi-Resolution Levels 1–8, Sculpt Layers, 16-bit Alpha Stencils, LazyMouse spring-damper stroke stabilizer, Sculpt Mask extraction, and High-to-Low Displacement & Normal Map baking).
  - Re-sequenced **The Animator to Version 3.0** (Armature skeletal hierarchies, 2-Bone/CCD IK solvers, vertex skinning & harmonic weight painting, NLA track mixing, and dopesheet).
  - Re-sequenced **The Renderer to Version 4.0** (OpenPBR procedural shading DAG, hardware DXR/Vulkan ray tracing) and **The Simulator to Version 5.0** (XPBD cloth/soft-body tearing, FLIP liquids).
- **Sculpting Engine Decoupling (Phase 1)**:
  - Formally demarcated the discrete BMesh / CAD modeling engine from organic clay sculpting.
  - Added LTS status notices and workspace telemetry in `crates/app/src/ui/inspector/sculpt.rs` and `workspaces.rs` preparing for v2.0 standalone digital clay engine extraction.

### Fixed
- **Universal Multi-Kernel Geometry Bridge Defensive Guards (`geo-kernel/src/kernel_bridge/`)**:
  - Guarded `convert_bmesh_to_container` against zero-vertex and zero-face degenerate mesh inputs across all 7 kernel representations.
  - Added vertex position telemetry check to Meshlet DAG boundary mesh reconstruction (`dag.positions.is_empty()` guard).

## [1.27.0] - 2026-11-29 - Universal Multi-Kernel Geometry Bridge & v1.x Modeler LTS Grand Finale

### Added
- **Universal Multi-Kernel Geometry Bridge Core (`geo-kernel/src/kernel_bridge/`)**:
  - `KernelRepresentation` unified enum indexing all 7 geometric modeling paradigms across Plumb 3D:
    - BMesh Generational Half-Edge Mesh (Euler operators, 2-manifold topological invariants).
    - Szymczak & Rossignac Pointerless Corner-Table (24B/tri, DynTopo dynamic topology clay sculpting).
    - Kevin Weiler Non-Manifold Radial-Edge (arbitrary multi-face junctions, wire curves, cellular topologies).
    - Bruce Baumgart Classic Winged-Edge (1975 edge-centric navigation and topological operators).
    - Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh & 3D Voronoi fracture cells).
    - OpenVDB Hierarchical Sparse Volumetric Grids (8×8×8 leaf bricks, level set signed distance fields).
    - Ken Museth NanoVDB Contiguous GPU Aligned Memory Buffers (`.nvdb`).
    - Meshlet Hierarchical Cluster DAG (Nanite-style virtualized continuous LOD with cluster cones & bounds).
    - Exact Trimmed Analytical CAD NURBS Patches (bicubic Bézier / B-spline surfaces with boundary trimming curves).
  - Bidirectional 1-Click Cross-Conversion Matrix (`UniversalGeometryBridge`):
    - `convert_bmesh_to_container` & `convert_container_to_bmesh` enabling continuous round-trip conversions across representations.
    - Lossless boundary mesh reconstruction from Meshlet DAGs via cluster vertex tracking.
    - Contiguous NanoVDB buffer unpacking back to sparse hierarchical `VdbGrid`s (`NanoGridBuffer::to_vdb_grid`).
    - Narrow-band Level Set dual contouring polygonization with trilinear gradient normals.
- **Topological Invariant Certification & Cross-Conversion Auditing (`BridgeAuditReport`)**:
  - Automatic comparison of source and target topologies:
    - Vertex count delta and face count delta.
    - Euler characteristic calculation $\chi = V - E + F$ and 2-manifold certification.
    - Topological fidelity score $\in [0.0, 1.0]$ measuring geometric boundary preservation.
    - Real-time memory footprint delta and reduction ratio % across representations.
- **Studio Application & UI Integration (`app`)**:
  - `ConvertRepresentationCommand` with full transactional undo/redo and scene graph synchronization.
  - Dedicated **Geometry Bridge** Inspector tab (`InspectorTab::Bridge`):
    - Source representation badge & Target representation selector dropdown.
    - Conversion options: Manifold cleanup toggle, NURBS tessellation subdivision slider, and OpenVDB voxel size slider.
    - One-click "Convert Representation" action button.
    - Live audit breakdown card: vertices, faces, Euler characteristic $\chi$, 2-manifold status badge, topological fidelity %, and memory delta.
    - Cross-Kernel Memory Comparison Grid: displays live RAM usage across all 7 representations for the active geometry.
  - Omnipresent Command Palette shortcuts:
    - `Bridge: Open Universal Multi-Kernel Geometry Inspector` (`Alt+U B`).
    - `Bridge: Convert Active Mesh to Corner-Table DynTopo` (`Shift+Alt+B C`).
    - `Bridge: Convert Active Mesh to OpenVDB / NanoVDB Level Set` (`Shift+Alt+B V`).
    - `Bridge: Convert Active Mesh to Meshlet DAG Hierarchy` (`Shift+Alt+B M`).
- **Milestone Achieved: The Modeler Complete & LTS Certification**:
  - Concludes Version 1.x (The Modeler), establishing the complete, hardened, production-ready foundation with 40 architectural domains and 514+ passing unit & integration tests under 100% pure safe Rust (`zero unsafe`).
  - Seamlessly prepares the ground for Version 2.0 (The Animator).

## [1.26.0] - 2026-11-29 - Discrete Differential Geometry, Cotangent-Laplacian & Keenan Crane Geodesic Heat Method

### Added
- **Discrete Differential Geometry (DDG) Mathematical Core (`geo-kernel/src/differential/`)**:
  - `CotangentWeights`: Accurate discrete Laplace-Beltrami operator evaluation with edge cotangent weights:
    $$w_{ij} = \frac{1}{2}(\cot \alpha_{ij} + \cot \beta_{ij})$$
  - Positive-definite lumped Voronoi / barycentric mass matrix $M_i = \frac{1}{3} \sum_{f \in \text{star}(i)} \text{Area}(f)$.
  - `SparseSymMatrix`: High-performance sparse symmetric matrix storage with built-in Jacobi Preconditioned Conjugate Gradient (PCG) linear solver.
- **Keenan Crane's Geodesic Heat Method (`GeodesicHeatSolver`)**:
  - Exact curved-surface geodesic distance computation (Crane, Weischedel, Wardetzky 2013) on arbitrary 2-manifold triangle meshes:
    - Heat diffusion step: $(M - t L) \mathbf{u} = \boldsymbol{\delta}_s$ with diffusion time step $t = m \cdot h^2$ (mean edge length $h$).
    - Vector field gradient step: evaluates $\nabla u = \frac{1}{2 A} \mathbf{n} \times \sum u_k \mathbf{e}_k$ on each face and normalizes $\mathbf{X} = -\frac{\nabla u}{\|\nabla u\|}$.
    - Divergence Poisson step: $-L \phi = \nabla \cdot \mathbf{X}$ recovering exact Euclidean surface distances $\phi(\mathbf{x})$.
  - Single-source and multi-source geodesic distance queries with automatic source zero-pinning.
  - 3D geodesic contour isoline extraction (`extract_isolines`) slicing equidistant distance intervals into 3D polyline segments.
- **Harmonic Field Parameterization & Mean Curvature Flow (`HarmonicFieldSolver`, `MeanCurvatureFlow`)**:
  - Dirichlet boundary problem solver: solves $\Delta \phi = 0$ between arbitrary boundary sets A and B, producing smooth harmonic coordinates $\phi \in [0.0, 1.0]$.
  - Discrete Mean Curvature Flow surface smoother: evaluates mean curvature normals $H \mathbf{n} = \frac{1}{2 M_i} \sum w_{ij} (\mathbf{p}_i - \mathbf{p}_j)$ and attenuates high-frequency surface noise while preserving mesh volume and centroid variance.
- **Studio Application & UI Integration (`app`)**:
  - `GeodesicHeatCommand` & `MeanCurvatureSmoothCommand` with full transactional undo/redo and scene graph integration.
  - Dedicated **Differential Geometry (DDG)** Inspector panel (`InspectorTab::Differential`):
    - Geodesic Heat Method controls: time factor slider, isoline spacing slider, "Compute Geodesic Distances" button.
    - Live geodesic telemetry: min distance, max distance, mean edge length, and isoline segment count.
    - Mean Curvature Flow smoothing controls: iteration count, lambda step size $\lambda$, volume preservation toggle, and 1-click smoothing button.
    - Harmonic scalar field solver button (Pole A to Pole B) with automatic DCC heatmap visualization.
  - Omnipresent Command Palette shortcuts:
    - `Differential: Open Differential Geometry & Geodesic Inspector` (`Alt+D G`).
    - `Differential: Compute Geodesic Distance from Active Selection` (`Shift+Alt+D`).
    - `Differential: Apply Mean Curvature Flow Smoothing`.

## [1.25.0] - 2026-11-29 - OpenVDB Sparse Volumetric Grid Modeling, NanoVDB GPU Layout & Level Set CSG

### Added
- **OpenVDB Dynamic Sparse Volumetric Tree Architecture (`geo-kernel`)**:
  - `VdbGrid` & `VdbLeafBrick`: High-performance sparse voxel grid engine utilizing hierarchical 8×8×8 leaf bricks (512 voxels per brick) storing only active/narrow-band voxels.
  - Voxel coordinate transforms: Bidirectional mapping between continuous world space ($\mathbb{R}^3$) and integer index space ($\mathbb{Z}^3$) via voxel size $s$ and transform origin.
  - Trilinear volume sampling (`sample_trilinear`): Continuous $C^0$ interpolation across voxel cells.
  - Analytical central-difference gradient computation (`compute_gradient`): Evaluates $\nabla \phi = (\frac{\partial \phi}{\partial x}, \frac{\partial \phi}{\partial y}, \frac{\partial \phi}{\partial z})$ for accurate surface normal evaluation.
  - Analytical signed distance volume generators: `VolumeGenerators::sphere`, `box`, `torus`, and `cylinder`.
- **Narrow-Band Level Set Signed Distance Field Engine**:
  - `mesh_to_level_set`: Fast voxelization of arbitrary triangle meshes into signed distance field level sets ($-\gamma \le \phi \le +\gamma$) with user-defined narrow-band half-width $\gamma = n \cdot s$.
  - Exact point-to-triangle distance evaluation: Clamps distances into narrow bands and tracks interior negative signs with clamped deep interior voxels.
  - Primitives: `create_level_set_sphere` and `create_level_set_box`.
- **Level Set CSG Booleans & Morphological Filtering**:
  - `vdb_csg_boolean`: Robust volumetric Boolean operations bypassing non-manifold B-Rep failure:
    - **Union**: $\phi_{A \cup B} = \min(\phi_A, \phi_B)$.
    - **Intersection**: $\phi_{A \cap B} = \max(\phi_A, \phi_B)$.
    - **Difference**: $\phi_{A \setminus B} = \max(\phi_A, -\phi_B)$.
    - **Polynomial Smooth Union**: $\phi_{\text{smooth}} = \text{smin}(\phi_A, \phi_B, k)$ using polynomial $C^1$ smooth blending parameter $k$.
  - Morphological surface filtering:
    - Dilation (`vdb_dilate`): Surface expansion $\phi' = \phi - r$.
    - Erosion (`vdb_erode`): Surface retraction $\phi' = \phi + r$.
    - Spatial Laplacian smoothing (`vdb_smooth_filter`): 6-neighbor spatial diffusion smoothing out high-frequency voxel noise.
- **Ken Museth's NanoVDB GPU Contiguous Buffer Architecture**:
  - `NanoGridBuffer`, `NanoGridHeader`, `NanoPackedBrick`: Flattened, self-contained, 32-byte aligned linear byte stream layout matching the industry-standard `.nvdb` specification.
  - Zero-copy binary serialization (`to_bytes`) and deserialization (`from_bytes`) with standard magic numbers (`0x30424456` "NVDB") and grid metadata.
  - Fast $O(\log N)$ binary search voxel sampling directly over packed memory buffers without dynamic pointer dereferencing or hash lookups.
- **High-Fidelity Isosurface Polygonization**:
  - `extract_isosurface`: Adaptive Marching Cubes extracting zero-crossing level set surfaces ($\phi = 0$) with linear edge interpolation and analytical gradient surface normals.
- **Studio Application & UI Integration (`app`)**:
  - `VdbBooleanCommand` & `VdbRemeshCommand`: Full undo/redo integration for level set remeshing and volumetric CSG.
  - Dedicated **OpenVDB** Inspector tab (`InspectorTab::OpenVdb`):
    - Real-time active voxel count, leaf brick memory usage, and memory efficiency telemetry.
    - CSG Boolean mode selector (Union, Intersection, Difference, Smooth Union) and blend radius $k$.
    - Level set remeshing controls with voxel size and narrow-band half-width controls.
    - Morphological filtering controls (Dilation, Erosion, Laplacian Smoothing).
    - NanoVDB `.nvdb` binary export action.
  - Omnipresent Command Palette shortcuts:
    - `OpenVDB: Open OpenVDB Volumetrics Inspector` (`Alt+V B`).
    - `OpenVDB: Level Set Remesh Selected Mesh` (`Shift+Alt+V`).
    - `OpenVDB: Volumetric CSG Union`.
    - `OpenVDB: Volumetric CSG Difference`.
    - `OpenVDB: Export to NanoVDB Contiguous Buffer (.nvdb)`.

## [1.24.0] - 2026-11-29 - Weiler Non-Manifold Radial-Edge & Winged-Edge Topological Kernel

### Added
- **Kevin Weiler's Generalized Non-Manifold Radial-Edge Kernel (1986) (`geo-kernel`)**:
  - `RadialEdgeMesh`: First-class topological mesh representation extending standard boundary representations to arbitrary non-manifold geometry without kernel crashes or topological corruption.
  - Strongly typed handle arenas: `RadialVertexHandle`, `RadialEdgeHandle`, `RadialEdgeUseHandle`, `RadialLoopHandle`, `RadialFaceHandle`.
  - Circular **radial cycles** around physical edges: Replaces the single twin half-edge pointer with a circular doubly linked list of directed edge-uses (`radial_next` and `radial_prev`), allowing an arbitrary number of faces ($N \ge 0$) to meet at any edge.
  - Circular face boundary loops: Chains directed edge-uses around polygon boundaries (`next_in_loop` and `prev_in_loop`) supporting arbitrary $N$-gons.
  - Native support for wire edges (edges with 0 faces) and isolated wire vertices.
- **Topological Auditing & Non-Manifold Decomposition**:
  - `RadialEdgeAudit`: Diagnostic classifier categorizing all physical edges into Manifold (2 faces), Boundary (1 face), Non-Manifold Junction (>2 faces), and Wire (0 faces).
  - `split_to_manifold_shells`: Automatically unstiches non-manifold junction edges and unzips shared vertices, decomposing complex non-manifold assemblies into clean, independent 2-manifold `Mesh` shells.
  - Bidirectional round-trip conversion between `Mesh` and `RadialEdgeMesh`.
- **Baumgart's Classic Winged-Edge Data Structure (1975)**:
  - `WingedEdgeMesh`: Complete implementation of Bruce Baumgart's 1975 winged-edge topology (`WingedVertex`, `WingedEdge`, `WingedFace`).
  - Stores endpoint vertices, left/right incident faces, and 4 predecessor/successor neighbor edges (`e_pred_left`, `e_succ_left`, `e_pred_right`, `e_succ_right`).
  - Face loop and vertex star traversal routines without pointer chasing.
  - Bidirectional conversion between `Mesh` and `WingedEdgeMesh`.
- **Studio Application & UI Integration (`app`)**:
  - `SplitNonManifoldCommand` & `AddRadialRibCommand` with full transactional undo/redo and scene graph hierarchy integration.
  - Dedicated **Radial-Edge** Inspector panel (`InspectorTab::Radial`):
    - Live breakdown of manifold, boundary, non-manifold junction, and wire edges.
    - 2-Manifold compliance badge (Strictly 2-Manifold vs Non-Manifold Active).
    - 1-click action buttons: "Split Non-Manifold Shells", "Add Non-Manifold Rib", "Validate Baumgart Winged-Edge".
  - Omnipresent Command Palette shortcuts:
    - `Topology: Open Radial-Edge & Non-Manifold Inspector` (`Alt+R E`).
    - `Topology: Audit Non-Manifold Radial Edges` (`Shift+Alt+R`).
    - `Topology: Split Non-Manifold Edges to Manifold Shells`.
    - `Topology: Add Non-Manifold Radial Rib`.

## [1.23.0] - 2026-11-29 - Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh) & 3D Voronoi Solid Fracture

### Added
- **Volumetric Polyhedral Cell Mesh (Half-Face / OpenVolumeMesh Kernel) (`geo-kernel`)**:
  - `HalfFaceMesh`: Extends topological boundary representation to 3D volumetric polyhedral cells (tetrahedra, hexahedra, prisms, Voronoi polyhedral cells, and arbitrary non-manifold cell complexes).
  - Strongly typed handle arenas: `CellHandle`, `HalfFaceHandle`, `FaceHandle`, `HalfEdgeHandle`, `VertexHandle` providing $O(1)$ topological traversals.
  - Directional half-face pairing: Internal polygonal faces between adjacent 3D cells are represented by two directed opposite half-faces ($2f$ and $2f+1$) with opposite orientations, while boundary half-faces have no adjacent cell (`None`).
  - `HalfFaceBuilder`: High-level volumetric construction primitives for single tetrahedra, hexahedral bricks, and multi-cell regular hexahedral grids.
  - Cyclic shift matching in `add_polygon_half_face`: Automatically detects shared internal faces regardless of vertex cyclic permutation or winding order.
- **Volumetric Boundary Surface & Shard Extraction**:
  - `VolumetricBoundaryExtractor`: Extracts outer 2-manifold boundary surfaces (`BMesh`) from 3D volumetric cell complexes by isolating boundary half-faces (where `hf.cell.is_none()`).
  - `extract_cells_as_bmeshes`: Converts individual volumetric cells into independent closed manifold boundary meshes.
  - Shard explosion displacement: Displaces disconnected fracture shards along radial centroid vectors ($\mathbf{p}' = \mathbf{p} + \hat{\mathbf{v}} \cdot d$) for physical fracture visualization and destruction simulation.
- **3D Voronoi Solid Fracture Engine (`VoronoiFractureEngine`)**:
  - 3D cellular decomposition using iterative half-space bisector plane clipping ($\mathbf{n}_{ij} = \hat{\mathbf{s}}_j - \hat{\mathbf{s}}_i$, plane midpoint $\mathbf{m} = \frac{\mathbf{s}_i + \mathbf{s}_j}{2}$).
  - Seed distribution modes:
    - **Uniform Random**: Homogeneous volumetric fragmentation with configurable random seed.
    - **Poisson Disk**: Minimum distance relaxation producing organic, uniform-sized structural fracture shards.
    - **Impact Center**: Clustered radial density concentration around a focal point $\mathbf{p}_{\text{impact}}$ (e.g. projectile, hammer, or collision point), generating high-density micro-fragments at the epicentre transitioning smoothly to large slabs at the exterior.
- **Structure-of-Arrays Indexed Face Set (`IndexedFaceSet`) & Lazy Adjacency Cache**:
  - High-throughput flat array geometry representation (`vertices`, `indices`, `face_offsets`, `normals`, `uvs`) for zero-copy GPU staging, serialization, and modifier evaluation.
  - `IfsAdjacencyCache`: On-demand lazy topological acceleration structure calculating half-edge connectivity, vertex-to-face fan maps, and face-to-face adjacency on demand without memory bloat.
  - Round-trip conversions between `BMesh` and `IndexedFaceSet`.
- **Studio Application & UI Integration (`app`)**:
  - `VoronoiFractureCommand`: Fully non-destructive, undoable/redoable solid fracture command generating exploded scene hierarchy shards while preserving the original solid.
  - Dedicated **Fracture** Inspector tab (`InspectorTab::Fracture`):
    - Shard count slider (2–64 cells).
    - Seed distribution selector (Uniform, Poisson Disk, Impact Center).
    - Explosion distance slider (0.0–2.0 units) with real-time radial shard offset.
    - Randomize seed button for instant procedural variation.
  - Omnipresent Command Palette shortcuts:
    - `Fracture: Open Voronoi Fracture Inspector` (`Alt+F R`).
    - `Fracture: 3D Voronoi Solid Fracture Active Mesh` (`Shift+Alt+F`).

## [1.22.0] - 2026-11-29 - Hierarchical Meshlet DAG & Continuous Virtualized LOD (Nanite Stage 2)

### Added
- **Hierarchical Meshlet Directed Acyclic Graph (DAG) Engine (`geo-kernel`)**:
  - `MeshletDagBuilder`: Multi-level hierarchical clustering engine grouping adjacent base clusters at level $L$ into meta-groups (2–4 clusters per group).
  - **Boundary-Locked Group Decimation**: Simplifies internal edges within each cluster group while strictly locking external group boundary vertices, guaranteeing zero T-junction cracks or seams between adjacent clusters across all levels of detail.
  - **Geometric Error Tracking**: Computes Hausdorff simplification displacement $\epsilon$ per cluster step, propagating maximum cumulative child error up the DAG to parent nodes.
  - Generates multi-level cluster hierarchies up to 8 levels deep, terminating at coarsened root clusters.
- **Projective Screen-Space Error Metric & Dynamic DAG Cut Traversal**:
  - `MeshletDagCutEvaluator`: Evaluates camera-dependent screen-space error in pixels: $\rho(c) = \frac{\epsilon_c \cdot h_{\text{viewport}}}{2 \cdot \max(d_c - r_c, 0.001) \cdot \tan(\text{fov} / 2)}$.
  - Dynamic DAG cut selection condition: selects clusters where $\rho(\text{parent}) > \tau_{\text{target}}$ and $\rho(\text{node}) \le \tau_{\text{target}}$, delivering continuous, smooth, crack-free geometric level of detail.
  - Active cut telemetry: active micro-triangles, base triangles, triangle reduction percentage (e.g. 85%+ reduction for distant geometry), and per-level cluster distribution histogram.
- **WGPU Multi-Mode Cluster Shading & LOD Level Tinting (`render-viewport`)**:
  - Extended `MESHLET_RASTER_SHADER` with 3 discrete visual modes:
    - Mode 0: Standard Studio / PBR 3-point shaded lighting.
    - Mode 1: Nanite golden-ratio false-color cluster ID hash ($h = \text{fract}(\text{cluster\_id} \times 0.61803398875)$).
    - Mode 2: **Hierarchical LOD Level Color Tinting** (Level 0: Cyan/Blue, Level 1: Green, Level 2: Yellow, Level 3: Orange, Level 4+: Magenta).
  - `GpuMeshletMesh::from_dag_cut`: Fast streaming buffer builder creating contiguous GPU descriptors and vertex/index slices for the dynamically selected DAG cut.
- **Studio UI & Command Palette Integration (`app`)**:
  - Enhanced `InspectorTab::Meshlet` with Hierarchical DAG builder controls, Max Levels slider (2–8), Screen Error Tolerance slider (0.2–5.0 px), and shading mode selector.
  - Live virtualized geometry telemetry: active vs total clusters, visible vs culled, active triangles, triangle reduction percentage, and active DAG levels.
  - Command palette actions: `Meshlets: Build Hierarchical Meshlet DAG (Nanite LOD)` (`Ctrl+Alt+M`) and `Meshlets: Cycle Display Mode (Shaded / Cluster ID / LOD Level)` (`Alt+M D`).

## [1.21.0] - 2026-11-29 - GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry

### Added
- **Meshlet Cluster Topological Partitioning (Nanite-Style Virtualized Geometry)**:
  - Runtime greedy topological clustering (`MeshletBuilder`) partitioning dense polygonal meshes into bounded clusters conforming to GPU mesh shader constraints ($V_{\max} = 64$ unique vertices, $T_{\max} = 128$ micro-triangles).
  - Packed 8-bit local micro-indices `[u8; 3]` referencing unique cluster vertex lists for optimal cache reuse and minimal GPU memory footprint.
  - Full cluster statistics engine: total clusters, min/max/average triangles per cluster, and vertex reuse metrics.
- **Hierarchical Bounding Volumes & Analytical Culling**:
  - **Cluster Bounding Spheres**: Centroid and minimal enclosing radius for $O(1)$ sphere-frustum intersection tests.
  - **Cluster Normal Cones (Backface Culling)**: Normalized average cluster normal axis $\mathbf{n}$ and cutoff angle $\cos(\theta)$ evaluating cluster-level backface visibility before drawing: $\mathbf{d} \cdot \mathbf{n} \ge \sin(\theta)$.
  - Eliminates drawing entire backside clusters with zero pixel fill rate waste.
  - **Camera Frustum Plane Extraction**: Analytical extraction of the 6 normalized viewing frustum clipping planes (Gribb & Hartmann formulation) from the view-projection matrix.
- **GPU Meshlet Rasterization & Compute Culling Pipeline (`render-viewport`)**:
  - `GpuMeshletMesh`: Contiguous GPU buffers packing global vertices, micro-indices, and `GpuMeshletDescriptor`s.
  - `MESHLET_RASTER_SHADER`: Hardware rasterizer with 3-point Studio/PBR lighting and **Nanite False-Color Cluster Visualization** (deterministic golden-ratio HSV-to-RGB hue mapping per cluster ID).
  - `MESHLET_CULL_SHADER`: Compute shader evaluating bounding sphere frustum and normal cone backface culling in GPU workgroups of 64 threads.
  - Real-time culling telemetry: Total clusters, visible clusters, frustum-culled clusters, cone-culled clusters, and culling percentage efficiency.
- **Dedicated Meshlet Inspector & Command Palette Integration**:
  - Interactive **Meshlet** tab in the Inspector panel with cluster culling telemetry, pipeline toggle, frustum culling toggle, normal cone culling toggle, and Nanite false-color display.
  - Configurable cluster limits: Max Vertices (16–128) and Max Triangles (32–256).
  - Command Palette actions: `Meshlets: Open Meshlet Inspector`, `Meshlets: Partition Active Mesh (64v / 128t)`, `Meshlets: Toggle Meshlet Pipeline`, `Meshlets: Toggle False-Color Cluster Display`, and `Meshlets: Toggle Normal Cone Backface Culling`.

## [1.20.0] - 2026-11-29 - Real-Time WGPU Viewport 3D Gaussian Splat Rasterizer & Depth-Sort Pass

### Added
- **Real-Time WGPU 3D Gaussian Splatting Rasterizer**:
  - Direct rendering of 3D Gaussian Radiance Clouds in the interactive WGPU viewport (`render-viewport`).
  - Elliptical Weighted Average (EWA) projective Jacobian approximation computing 2D screen covariance matrix $\mathbf{V}_{2D} = \mathbf{J} \mathbf{\Sigma}_{3D} \mathbf{J}^T + 0.3 \mathbf{I}$.
  - Analytical $2 \times 2$ inverse matrix evaluation yielding conic coefficients $(A, B, C)$ and quadratic Mahalanobis form $P = \frac{1}{2}(A \Delta x^2 + C \Delta y^2) + B \Delta x \Delta y$.
  - Exact anisotropic Gaussian exponential bell-curve alpha falloff: $\alpha = \alpha_0 \exp(-P)$ with hardware alpha blending (`SrcAlpha` / `OneMinusSrcAlpha`).
- **Unified Depth-Buffer Pass with CAD Solid Occlusion**:
  - Gaussian Splat rasterization pass runs with `depth_compare: LessEqual` and `depth_write_enabled: false` on the active scene depth texture.
  - Opaque CAD B-Rep solids, analytic NURBS patches, and polygonal BMesh geometry seamlessly occlude radiance splats behind them while allowing front splats to blend smoothly.
- **Dynamic Camera Depth-Sorting Pass**:
  - Parallel back-to-front depth sorting relative to camera eye distance and forward view vector: $d = (\mathbf{p} - \mathbf{E}) \cdot \mathbf{v}$.
  - Dynamic GPU instance buffer update guaranteeing strict order-dependent alpha compositing without halo artifacts.
- **Mesh-to-Splat Radiance Synthesis & PLY Interoperability**:
  - Procedural synthesis operator (`GaussianCloud::from_mesh`) generating normal-aligned anisotropic Gaussian ellipsoids over polygonal and CAD surfaces.
  - Standard 3DGS ASCII/Binary PLY importer and exporter with element vertex header parsing and color/scale/quaternion attribute recovery.
- **Dedicated Splat Inspector & Command Palette Integration**:
  - Interactive **Splat** tab in Inspector header providing real-time splat count telemetry, VRAM footprint calculation, and centroid bounding box dimensions.
  - Interactive controls: Splat Scale multiplier, Opacity Scale multiplier, Dynamic Depth Sorting toggle, and Mesh-to-Splat synthesis radius.
  - Command Palette actions: `3D Gaussian Splats: Open Splat Inspector`, `3D Gaussian Splats: Synthesize from Active Mesh`, and `3D Gaussian Splats: Toggle Viewport Visibility`.

## [1.19.0] - 2026-11-29 - Dedicated Corner-Table Topology & High-Density Sculpting Kernel

### Added
- **Pointerless Corner-Table Data Structure (Szymczak & Rossignac)**:
  - Flat integer array topology ($V$: corner-to-vertex index, $O$: opposite-corner adjacency, $G$: contiguous 3D vertex positions).
  - $O(1)$ corner navigation: next corner $n(c) = 3(c/3) + (c+1)\%3$, previous $p(c) = 3(c/3) + (c+2)\%3$, opposite $o(c) = O[c]$, and vertex swing cycles.
  - Ultra-compact memory footprint: 24 bytes per triangle for topology (75% RAM savings compared to Half-Edge's 96 bytes/tri), enabling fluid 10M+ dense triangle sculpting.
  - $O(N)$ opposite-corner table construction via hash-free directed edge pairing and area-weighted normal recalculation.
- **Dynamic Topology (DynTopo) Local Operators**:
  - $O(1)$ edge subdivision (`split_edge`) inserting new vertices at midpoints and transforming triangles into sub-triangles without global reallocation.
  - Edge flip (`flip_edge`) reorienting internal shared diagonals across incident triangle pairs.
  - Spherical brush region refinement (`refine_brush_region`) locally splitting edges exceeding target detail size during stroke motion.
- **Direct Flat-Array Digital Clay Sculpting Engine**:
  - Multi-brush deformation suite: Clay Strips, Surface Draw, Inflate/Bulge, Laplacian Smooth, Planar Flatten, and Crease Pinch.
  - Smooth cubic bell-curve radial falloff: $w = (1 - (d/R)^2)^3$.
- **Dedicated Corner-Table UI Inspector & Undoable Commands**:
  - Interactive **Clay** tab in the Inspector panel with real-time RAM footprint telemetry, brush parameters, DynTopo detail scaling, and uniform surface refinement.
  - Fully transactional undoable commands: `ApplyCornerTableSculptCommand` and `RemeshCornerTableCommand` with complete scene graph rollback.
  - Command Palette action: `Sculpt: Corner-Table DynTopo Clay`.

## [1.18.0] - 2026-11-29 - Interactive Signed Distance Fields (SDF) & Adaptive Dual Contouring

### Added
- **Exact Signed Distance Field Primitives**:
  - Continuous mathematical evaluation of exact distance functions $f(\mathbf{p}) \le 0$ for Sphere, Box, Cylinder, Torus, Capsule, and Plane.
  - Zero-tessellation analytical representation eliminating boundary faceting artifacts.
- **Failure-Proof Smooth $C^1$ CSG Booleans & Domain Warping**:
  - Polynomial $C^1$ smooth minimum blending (Quilez formulation) with configurable smoothing radius $k$.
  - Exact and smooth boolean operators: `SmoothUnion`, `SmoothDifference`, `SmoothIntersection`.
  - Continuous domain operations: affine spatial transforms, axis twist, bend, elongation, rounding offset, and solid shelling.
- **Adaptive Dual Contouring Isosurface Extractor**:
  - Real-time extraction of watertight 2-manifold polygon meshes from implicit SDF trees (Ju et al. 2002).
  - Quadric Error Function (QEF) solver minimizing $\sum_i (\mathbf{n}_i \cdot (\mathbf{x} - \mathbf{p}_i))^2$ with Tikhonov regularization toward mass points for sharp edges and corners.
  - Consistent outward-oriented dual quad/triangle face generation for intersected grid edges.
- **Dedicated SDF Inspector Panel & Undoable Scene Commands**:
  - Interactive **SDF** tab in the Inspector panel with primitive selector, dimension sliders, CSG boolean operator picker, and Dual Contouring resolution controls.
  - Undoable commands: `SpawnSdfPrimitiveCommand` and `ApplySdfBooleanCommand` with full scene graph rollback.
  - Command Palette shortcuts for implicit modeling and Dual Contouring extraction.

## [1.17.0] - 2026-11-29 - Injection Mold Tooling Design, Draft Diagnostics & Core/Cavity Mold Splitter

### Added
- **Draft Angle Analysis & False-Color Diagnostics Engine**:
  - Analytical face draft angle evaluation relative to draw vector: $\theta = \arcsin(\mathbf{n} \cdot \mathbf{d}_{pull})$.
  - Categorization into Positive Draft ($\theta \ge \theta_{min}$), Zero Draft Warning ($|\theta| \le \theta_{tol}$), and Undercut Negative Draft ($\theta < -\theta_{tol}$).
  - Real-time false-color RGB surface heatmap tints (Green: positive, Yellow: zero warning, Red: undercut).
  - Surface area and percentage metrics with direct demoldability determination.
- **Silhouette Parting Line & Loop Extraction**:
  - Detects silhouette horizon edges where adjacent surface normals cross the parting draw direction: $(\mathbf{n}_1 \cdot \mathbf{d}) \cdot (\mathbf{n}_2 \cdot \mathbf{d}) \le 0$.
  - Continuous topological chaining of silhouette edges into closed 3D parting loops with perimeter calculations.
- **Parametric Core & Cavity Mold Block Splitter**:
  - Generates A-Side Cavity Plate (cosmetic exterior) and B-Side Core Plate (structural ribs/bosses).
  - Thermoplastic volumetric thermal shrinkage compensation factors for ABS ($0.6\%$), PP ($1.8\%$), PC ($0.7\%$), PA66 ($1.5\%$), HDPE ($2.0\%$), POM ($2.0\%$), and custom rates.
  - Interactive parting stroke ejection spacing separating upper and lower mold blocks for internal cavity inspection.
- **Dedicated Mold Inspector Panel & Scene Commands**:
  - Interactive **Mold** tab in the Inspector panel with draw vector selector ($\pm Z, \pm X, \pm Y$), draft angle slider, 1-click silhouette parting line extractor, and 1-click mold plate generator.
  - Undoable commands: `RunDraftAnalysisCommand`, `ExtractPartingLineCommand`, and `SplitMoldCoreCavityCommand`.
  - Command Palette shortcuts for mold diagnostics, parting line extraction, and tooling block generation.

## [1.16.0] - 2026-11-29 - 100% CAD Modeler Feature Completeness, Universal Interop Certification & Performance Benchmarking

### Added
- **Universal CAD Model Quality & Watertightness Certification Engine**:
  - Analytical topological inspection verifying closed 2-manifold BMesh invariants, Euler-Poincaré formula ($\chi = V - E + F$), and topological genus ($g = 1 - \frac{\chi - B}{2}$).
  - Detection and classification of naked boundary edges, closed boundary loops, non-manifold edges/vertices, sliver faces, and collapsed zero-area degenerate elements.
  - Automated 3-tier CAD certification grading:
    - `Grade A`: Certified Watertight Solid (ready for 5-axis CNC machining, additive manufacturing, injection molding).
    - `Grade B`: Valid Open Surface Sheet (suitable for sheet metal and aerodynamic lofting).
    - `Grade F`: Defective / Non-Manifold Geometry (alerting user to non-manifold fans, bowties, or self-intersections).
- **Physical Mass Properties & Second-Order Inertia Tensor Calculator**:
  - Exact polyhedral volume, surface area, and center-of-mass (CoG) integration via the Divergence Theorem (Mirtich-Eberly formulation).
  - Material density presets for Structural Steel ($7850\text{ kg/m}^3$), Aluminum 6061-T6 ($2700\text{ kg/m}^3$), Titanium Ti-6Al-4V ($4430\text{ kg/m}^3$), Brass ($8500\text{ kg/m}^3$), Cast Iron ($7200\text{ kg/m}^3$), ABS ($1040\text{ kg/m}^3$), PLA ($1240\text{ kg/m}^3$), and Carbon Fiber ($1600\text{ kg/m}^3$).
  - Full $3 \times 3$ Inertia Tensor relative to local origin and center of mass via Steiner's Parallel Axis Theorem.
  - Analytical diagonalization of symmetric inertia matrices yielding Principal Moments of Inertia ($I_1 \le I_2 \le I_3$) and Radii of Gyration ($k_x, k_y, k_z$).
- **Multi-Body Kinematic Mobility & Spatial Grübler-Kutzbach Solver**:
  - Analytical Grübler-Kutzbach spatial criterion: $M = 6(N - N_g) - \sum (6 - f_i)$ computing global mechanism degrees of freedom.
  - Classification into Movable Mechanisms ($M > 0$), Statically Determinate Isostatic Structures ($M = 0$), and Over-Constrained Hyperstatic Assemblies ($M < 0$) with redundant constraint diagnosis.
  - Per-component translation and rotation degree-of-freedom tracker.
- **Geometric Kernel Telemetry Benchmark Suite**:
  - Standardized micro-benchmark harness measuring latency (microseconds) and throughput across BMesh synthesis, FEA linear elasticity PCG solves, CAM 3-axis toolpath motion planning, and SIMP topology optimization iterations.
  - Live composite benchmark performance score calculation.
- **Dedicated CAD Certification Inspector Panel & Scene Commands**:
  - Interactive **Audit** tab in the Inspector panel with 1-click audit execution, certification badge, mass properties grid, mobility diagnosis, and benchmark telemetry runner.
  - Undoable commands: `RunCadAuditCommand`, `ComputeMassPropertiesCommand`, and `AnalyzeAssemblyMobilityCommand`.
  - Command Palette shortcuts for instant CAD health audits, mass property queries, mobility analyses, and kernel telemetry.

## [1.15.0] - 2026-11-29 - Generative Design & SIMP Topology Optimization

### Added
- **SIMP (Solid Isotropic Material with Penalization) Engine**:
  - Compliance minimization optimizer $\min c(\boldsymbol{\rho}) = \mathbf{U}^T \mathbf{K} \mathbf{U}$ subject to global volume fraction constraints $V(\boldsymbol{\rho}) \le V_f$.
  - Continuous penalization power interpolation $E_e(\rho_e) = E_{min} + \rho_e^p (E_0 - E_{min})$ driving intermediate pseudo-densities towards binary $0$ (void) and $1$ (solid).
  - Optimality Criteria (OC) update scheme with move limits and bisection search for the Lagrange volume multiplier $\lambda$.
  - Preconditioned Conjugate Gradient (PCG) linear elasticity solver for large sparse finite element systems.
- **Mesh-Independent Spatial Sensitivity Convolution Filter**:
  - Spatial neighbor weighting $H_{ei} = \max(0, R_{min} - \|\mathbf{x}_e - \mathbf{x}_i\|)$ enforcing minimum geometric member size and eliminating numerical checkerboard instabilities.
- **Preserve Non-Design Keep-In Regions**:
  - Support for fixed mounting anchors, load introduction bosses, and non-design boundary zones clamped to 100% solid density ($\rho_e = 1.0$).
- **Organic Boundary Surface Reconstruction & Lattice Generator**:
  - Watertight 2-manifold BMesh HalfEdge boundary surface extraction from tetrahedral density fields.
  - Multi-iteration Laplacian surface smoothing rounding discrete tetrahedral faceting into organic, biomimetic cast/machined forms.
  - Porous organic lattice strut network generation within intermediate stress-transition density regimes ($\rho \in [\rho_{void}, \rho_{solid}]$).
- **Interactive Generative Design Inspector Panel & Commands**:
  - Dedicated **Generative** Inspector tab with target volume fraction slider ($10\% - 80\%$), SIMP power ($p$), filter radius ($R_{min}$), max iterations, and material presets.
  - Live convergence readouts: Initial vs Final Compliance, Achieved Volume Fraction, Mass Reduction percentage, and step count.
  - 1-click "Extract Optimized Solid Mesh" and "Extract Organic Lattice Struts" scene spawners.
  - Undoable commands: `RunTopologyOptimizationCommand` and `ExtractGenerativeMeshCommand`.
  - Command Palette actions for instant generative design workflows.

## [1.14.0] - 2026-11-28 - Parametric Design Tables & Global Expression Variables

### Added
- **Mathematical Expression Parser & AST Evaluator**:
  - Full recursive descent / precedence climbing expression parser for parametric CAD dimensions and formulas.
  - Supports arithmetic operators (`+`, `-`, `*`, `/`, `^`, `%`), parenthesized sub-expressions, unary negation, and built-in constants (`pi`, `e`).
  - Standard math functions: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sqrt`, `abs`, `floor`, `ceil`, `round`, `min`, `max`, `deg`, `rad`.
  - Automatic physical unit conversions: `mm`, `cm`, `m`, `in`, `ft`, `deg`, `rad` (e.g. `50mm + 2.5in`).
- **Topological Dependency Graph & Cycle Detection**:
  - Global `VariableEnvironment` managing dimension variables with dependency tracking.
  - Kahn's topological sorting algorithm resolving inter-variable reference hierarchies (`Thickness = 2.0`, `Width = Thickness * 10`).
  - Real-time cycle detection catching circular references (`A = B + 1`, `B = A * 2`) with descriptive diagnostic errors.
- **Parametric Design Tables & Part Family Configurations**:
  - Multi-configuration table manager (`DesignTable`) defining part families (e.g. `Small`, `Medium`, `Large`, `Heavy-Duty`).
  - Instant configuration switching: activating a variant updates and propagates all bound variables across the model.
  - Bidirectional RFC 4180 CSV / TSV table interchange for seamless spreadsheet workflows (Microsoft Excel, Google Sheets, PLM).
- **Interactive Variables & Design Tables Inspector Panel**:
  - Dedicated **Variables** Inspector tab with dual views: "Global Variables" & "Design Configurations".
  - Live formula editor with evaluated value badges and validity indicators (`✔` / `✖`).
  - Configuration variant grid with 1-click variant activation.
  - Fastener library and enclosure box table presets.
  - Undoable commands: `SetGlobalVariableCommand`, `ApplyConfigurationCommand`, `ImportDesignTableCsvCommand`.
  - Command Palette shortcuts for instant variable and configuration management.

## [1.13.0] - 2026-11-28 - CAM & CNC G-Code Toolpath Generator (3-Axis Machining Subsystem)

### Added
- **CNC Tooling Engine & Cutter Geometries**:
  - Parametric tooling definitions covering Flat End Mills, Ball End Mills, Bull Nose (Corner Radius), Chamfer Mills, and Twist Drills.
  - Machining physics calculation: Surface cutting speed ($V_c = \frac{\pi \cdot D \cdot S}{1000}\,\text{m/min}$) and chip load feed-per-tooth ($f_z = \frac{F}{S \cdot z}\,\text{mm/tooth}$).
  - ATC tool numbering, usable flute length, flute count ($z$), default spindle RPM, cutting feed, and vertical plunge feed rates.
- **2.5D & 3D Toolpath Generation Strategies**:
  - **Planar Facing**: High-efficiency top face flattening with bidirectional zigzag passes, stepover spacing ($a_e$), and stepdown depth of cut ($a_p$).
  - **2.5D Adaptive Clearing**: Multi-level Z roughing clearing raw stock volume around solid part boundaries with radial and axial stock-to-leave margins.
  - **3D Contoured Surfacing**: Parallel raster finishing with ball end mills, height-tracing raycast surface compensation, and fine scallop stepover control.
  - **Peck Drilling (Canned Cycles)**: Deep hole making with chip-breaking retractions ($Q$ peck depth) and clearance plane repositioning.
- **RS-274 CNC Post-Processor & Universal G-Code Exporter**:
  - Multi-dialect post-processing supporting Standard RS-274 / ISO 6983, Fanuc 0i / 31i, LinuxCNC, GRBL, and Haas Automation machining centers.
  - Header safety blocks (`G90 G17 G21 G94 G40 G49 G80`), WCS coordinate systems (`G54`), tool changes (`T.. M06`), spindle commands (`S.. M03`), and flood coolant (`M08`).
  - Modal coordinate compression for compact, noise-free numerical control instructions.
  - Footer safe retracts (`G00 Z..`), coolant off (`M09`), spindle stop (`M05`), and program end (`M30` / `%`).
  - Built-in G-Code syntax sanity validator.
- **CAM Inspector Panel & Interactive Workspace UI**:
  - Dedicated **CAM** Inspector tab with tool library presets, live cutting physics feedback ($V_c, f_z$), speeds/feeds controls, and dialect options.
  - Interactive "Generate Toolpath & G-Code" action button with cycle time estimation and travel distance metrics.
  - Monospace scrollable G-Code viewer with 1-click clipboard copy and `.nc` file export.
  - `GenerateToolpathCommand` with full scene graph undo/redo support.
  - Command Palette actions for instant CAM workflows.

## [1.12.0] - 2026-11-28 - Finite Element Analysis (FEA) Structural Simulation & Stress Tensor Heatmaps

### Added
- **Linear Elasticity Solver & Tet4 Finite Elements**:
  - Direct linear elasticity solver using 4-node tetrahedral elements (Tet4) with analytical volume evaluation, strain-displacement matrix $[B]$, and element stiffness $[k_e] = [B]^T [D] [B] V_e$.
  - Preconditioned Conjugate Gradient (PCG) solver for global linear systems $[K] \{U\} = \{F\}$.
- **Standard Structural Materials**:
  - Isotropic material models with Young's Modulus ($E$), Poisson's Ratio ($\nu$), Yield Strength ($\sigma_y$), and Density ($\rho$).
  - Built-in presets for ASTM A36 Structural Steel, Aluminum 6061-T6, Titanium Ti-6Al-4V Grade 5, PLA Plastic (3D print), and ABS Plastic.
- **Cauchy Stress Tensor Recovery & Failure Analysis**:
  - Recovers 3D Cauchy stress tensor $\boldsymbol{\sigma} = [\sigma_{xx}, \sigma_{yy}, \sigma_{zz}, \tau_{xy}, \tau_{yz}, \tau_{zx}]$ across elements and nodes.
  - Computes Von Mises equivalent stress $\sigma_v = \sqrt{\frac{1}{2}\left[(\sigma_{xx}-\sigma_{yy})^2 + (\sigma_{yy}-\sigma_{zz})^2 + (\sigma_{zz}-\sigma_{xx})^2 + 6(\tau_{xy}^2 + \tau_{yz}^2 + \tau_{zx}^2)\right]}$.
  - Evaluates structural Factor of Safety ($\text{FoS} = \sigma_y / \sigma_v$) and detects plastic yielding.
- **Structural Boundary Conditions & Body Loads**:
  - Fixed / pinned support constraints locking translational degrees of freedom.
  - Point and distributed mechanical load vectors (Newtons).
  - Gravitational body forces ($\vec{g} = [0, 0, -9.81]\,\text{m/s}^2$).
  - Exaggerated deformation displacement visualization ($1\times$ to $1000\times$).
- **Inspector UI & Commands**:
  - Dedicated **FEA** Inspector tab with live material presets, boundary condition setups, and safety factor evaluation.
  - `RunFeaSimulationCommand` with full undo/redo.
  - Command Palette shortcut for instant structural simulation execution.

## [1.11.0] - 2026-11-28 - Mechanical Part Generators & Fastener Library

### Added
- **ISO / ANSI Standard Fastener Library**:
  - Full parametric dimensional generator covering standard metric thread sizes from M2 through M30.
  - Supports ISO 4014 / DIN 931 Hex Head Bolts, ISO 4762 / DIN 912 Hexagon Socket Head Cap Screws (SHCS), ISO 4032 / DIN 934 Hex Nuts, ISO 7089 / DIN 125 Flat Washers, and DIN 127 Helical Spring Lock Washers.
  - Standard head width across flats ($s$), head heights ($k$), nominal diameters, and metric coarse pitches.
  - Cosmetic and physical thread rendering modes.
- **Involute Gear & Power Transmission Engine**:
  - Analytical involute tooth flank curve generator ($x(\phi), y(\phi)$) ensuring true meshing contact without undercut.
  - Supports Spur Gears (straight teeth), Helical Gears (axial helix angle $\beta$ with continuous tooth twist), and Bevel Gears (pitch cone angle taper for $90^\circ$ shaft drives).
  - Parametric Module $m$, teeth $Z$, pressure angle $\alpha$ ($20^\circ / 14.5^\circ$), face width $b$, and shaft bore diameter.
  - Automatic calculation of pitch diameter, base diameter, addendum, dedendum, and root fillet curves.
- **ANSI Roller Chain Sprockets**:
  - Conforms to ANSI B29.1 standard roller chain pitches: ANSI #25 ($1/4"$), ANSI #35 ($3/8"$), ANSI #40 ($1/2"$), ANSI #50 ($5/8"$), and ANSI #60 ($3/4"$).
  - Exact roller seat seating radius, tooth flank curve, outside diameter, and optional mounting hub boss collar.
- **Inspector UI & Commands**:
  - Dedicated **Mechanical** Inspector tab with 3 sub-categories (Fasteners, Involute Gears, Sprockets), live kinematic readouts, and 1-click scene spawners.
  - Undoable commands: `SpawnFastenerCommand`, `SpawnGearCommand`, and `SpawnSprocketCommand`.
  - Command Palette shortcuts for instant mechanical component creation.

## [1.10.0] - 2026-11-28 - Sheet Metal Engine & Flat-Pattern Unfolding (K-Factor CNC Manufacturing)

### Added
- **DIN 6935 K-Factor & Neutral Axis Analytical Mechanics**:
  - Exact neutral axis shift $y = K \cdot T$, Bend Allowance ($\text{BA} = \theta \cdot \frac{\pi}{180}(R + KT)$), Outside Setback ($\text{OSSB} = (R+T)\tan(\frac{\theta}{2})$), and Bend Deduction ($\text{BD} = 2 \cdot \text{OSSB} - \text{BA}$).
  - Built-in material presets for Mild Steel ($K=0.44$), Aluminum ($K=0.40$), and Stainless/High-Strength Steel ($K=0.50$).
  - Corner relief notch configurations: Rectangular, Tear (slit), and Round.
- **Parametric Sheet Metal Builder**:
  - `SheetMetalBuilder::create_base_flange`: constructs uniform thickness solid plates with topological quads.
  - `SheetMetalBuilder::add_edge_flange`: generates smooth cylindrical arc bends with inner and outer concentric radius tessellation, followed by angled planar flange extensions.
- **1-Click Flat-Pattern Unfolding Engine**:
  - Unfolds 3D sheet metal brackets into 2D cut blanks compensated by neutral-axis elongation.
  - Extracts outer cutting boundary polygon + bend centerlines with angle, direction (`Up` vs `Down`), radius, and allowance metadata.
  - **AutoCAD DXF Exporter**: multi-layer DXF with `OUTER_CUT`, `BEND_UP`, and `BEND_DOWN`.
  - **SVG Exporter**: styled vector graphic with color-coded dashed bend lines and callout badges.
- **Interactive UI & Commands**:
  - Dedicated `SheetMetal` Inspector tab and Command Palette shortcuts.
  - `CreateBaseFlangeCommand`, `AddEdgeFlangeCommand`, and `UnfoldSheetMetalCommand` with full undo/redo.

## [1.9.0] - 2026-11-28 - Technical 2D Engineering Drawings, Hidden Line Removal (HLR) & GD&T

### Added
- **First-Angle (ISO) & Third-Angle (ANSI) Orthographic Projections**:
  - Analytical camera view projections for Front, Top, Right, Left, Bottom, Rear, and Isometric ($30^\circ / 30^\circ$) views.
- **Analytical Hidden Line Removal (HLR) Vector Engine**:
  - Rigorous face-edge occlusion classification separating visible solid lines (`HlrLineStyle::VisibleSolid`) from hidden dashed lines (`HlrLineStyle::HiddenDashed`) and silhouette outlines (`HlrLineStyle::SilhouetteOutline`).
- **ASME Y14.5 Geometric Dimensioning & Tolerancing (GD&T)**:
  - Feature Control Frames supporting Position, Flatness, Perpendicularity, Concentricity, and Runout with Maximum/Least Material Condition callouts.
  - Linear witness dimensions with arrowheads, diametral callouts, and center marks.
- **Standard Drawing Sheet Exporter**:
  - ISO A4–A0 and ANSI A–E standard sheets with formal ASME title blocks and automated 4-view generation.
  - Production-ready vector SVG and AutoCAD DXF multi-view drawing sheet exporters.

## [1.8.0] - 2026-11-28 - Multi-Body CAD Assemblies, Kinematic Mates & Interference Clash Detection

### Added
- **Multi-Body CAD Assembly Kinematics**:
  - `MateConnector` coordinate frame attachments (Origin, Up, Normal).
  - Kinematic mate types: Coincident, Concentric, Revolute, Prismatic, Cylindrical, Gear, and Fixed with alignment options (`Aligned` vs `AntiAligned`).
  - Degree-of-Freedom (DOF) solver with interactive joint actuation.
- **Separating Axis Theorem (SAT) 3D Interference Clash Detection**:
  - AABB broadphase bounding volume acceleration + narrowphase 3D triangle-triangle SAT intersection.
  - Penetration depth computation and clash categorization (`Interference` collision vs `Clearance` hazard).
- **Interactive Exploded View Sequencer**:
  - Exploded view sequencing with interactive progress scrubber ($t \in [0.0, 1.0]$) and 3D dashed trail line generation.

## [1.7.0] - 2026-11-28 - Advanced B-Rep Operations & Class-A Surface Solids

### Added
- **Variable-Radius Rolling-Ball & Chordal Fillet Engine**:
  - Edge rail filleting smoothly tapering from radius $r_1 \to r_2$ with $G^1$ circular rolling-ball and $G^2$ curvature-continuous blend surface transitions.
- **N-Sided Trim Patch Filler (Coons & Gordon Surface Networks)**:
  - Creates watertight patches over 3-sided, 5-sided, or $N$-sided curve boundaries with tangent matching.
- **CAD Solid Shell Hollowing & Uniform Thicken Operator**:
  - Shell hollowing with interior cavity offsetting, open surface sheet thickening, and mitered corner stitching.

## [1.6.0] - 2026-11-28 - Class-A Surface Diagnostics & Universal CAD Interop

### Added
- **ANSI/USAF IGES 5.3 Solid B-Rep Interop**:
  - Native IGES 5.3 importer and exporter supporting Entity 128 (Rational B-Spline Surfaces), Entity 126 (B-Spline Curves), and Entity 110 (Lines).
- **Class-A Surface Diagnostics Suite**:
  - Real-time dynamic Zebra reflection striping for surface tangency ($G^1$) and curvature ($G^2$) inspection.
  - Real-time screen-space Gaussian & Mean curvature heatmaps.
  - $G^0 / G^1 / G^2$ surface continuity seam analysis.
  - Curvature needle combs (porcupine plots) displaying surface normal inflection and curvature spikes.

## [1.5.0] - 2026-11-28 - Precision B-Rep & Cognitive Velocity

### Added
- **Analytic Trimmed NURBS Surface Engine**:
  - Trimmed NURBS surface patches with 2D trimming curve boundary loops in UV parametric space ($[0,1] \times [0,1]$).
  - Surface-Surface Intersection (SSI) engine computing transverse intersection curves between adjacent NURBS patches.
- **STEP (ISO 10303-21) Solid B-Rep Importer**:
  - Parses and reconstructs STEP manifold solid B-Rep face networks into native geometry.
- **8-Directional Modal Gesture Radial Pie Menu**:
  - Instant circular pie menu triggered via `Space` / `Tab` with directional flick gestures for Extrude, Inset, Bevel, Knife, Push-Pull, Loop Cut, and Sub-element selection.

## [1.4.0] - 2026-11-28 - Field-Aligned Quad Retopology & Pixar OpenSubdiv Limit Math

### Added
- **4-RoSy Cross-Field Curvature Tensor Alignment**:
  - Principal curvature estimation and field-guided quad remeshing aligning quad edges with underlying principal stress lines.
- **Pixar OpenSubdiv Limit Math & Fractional Creasing**:
  - Fractional semi-sharp creasing ($w \in [0.0, 10.0]$) with closed-form Catmull-Clark limit surface stencils.

## [1.3.0] - 2026-11-28 - High-Speed Direct Modeling UX

### Added
- **Coplanar Face-Split Polygon Inscriber**:
  - Inscribes quads, circles, and regular $N$-gons on planar faces with automatic edge splitting.
- **Modal Bi-Directional Push-Pull Carving**:
  - Dynamic boss extrusion and cavity subtraction with automatic boundary boolean stitching.

## [1.2.0] - 2026-11-28 - Universal Interop & Production Shading

### Added
- **Native glTF 2.0 / GLB Container Import & Export**:
  - Full binary glTF roundtrip with embedded PBR metallic-roughness materials and texture maps.
- **Micro-Chamfer Normal Perturbation Shader**:
  - Real-time procedural edge rounding shader providing synthetic fillets on hard edges without polygon count increases.

## [1.1.0] - 2026-11-28 - Precision CAD & Curve Drafting

### Added
- **2D Parametric Constraint Sketcher**:
  - Workplane drafting engine supporting Points, Lines, Circles, Arcs, and geometric constraints.
  - Multi-rail curve lofting and skinning.
  - Live dimension callouts and distance inspection overlays.

## [1.0.0] - 2026-11-28 - Plumb 3D Modeler v1.0.0: The Hardened Commercial Release

### Core Architecture & Release Scope
- **Frozen Commercial Scope**: Plumb 3D Modeler v1.0.0 is dedicated and laser-focused strictly on **3D Modeling & LookDev**. Character animation, GPU ray tracing pipelines, and physics solvers are officially designated for major generational releases (`v2.0` Animator, `v3.0` Renderer, `v4.0` Simulator, `v5.0` Studio Suite).
- **Native `.plmb` Project Container**:
  - Deterministic chunked binary archive with `PLMB` magic bytes header (`*b"PLMB"`), embedded semantic versioning (`major.minor.patch`), and CRC32 integrity validation.
  - Zero-corruption crash recovery session autosaving (`~/.plumb3d/autosave/recovery_session.plmb`).
- **Interactive In-Viewport Walkthrough Triumvirate**:
  - **Sci-Fi Storage Crate (Box Modeling)**: 7-step guided hard-surface masterclass (Cube -> Face Selection -> Individual Inset -> Negative Extrude -> Bevel Chamfer -> Gunmetal PBR -> Beauty Snapshot).
  - **Medieval Castle Tower (Architectural)**: 7-step guided masonry workflow (Cylinder -> Parapet Inset -> Sunken Walkway -> Crenellations -> Weathered Granite PBR).
  - **Lunar Night Sky (LookDev & Astrophotography)**: High-resolution UV sphere, genuine NASA 2K cartographic regolith normal maps, sunlight terminator, and 360 ESO Milky Way skybox.
- **Welcome Hub Redesign**:
  - Replaced sprawling vertical template lists with a sleek, compact dropdown and live template preview card with 1-click `🚀 Start Project` launcher.
- **Production Studio LookDev Hardening**:
  - Direct PBR multi-pass stratified instant beauty snapshot (<0.15s, zero grain).
  - Automatic studio ground plane contact shadow catcher.
  - Automatic 3-point softbox studio lighting rig (Key, Fill, Rim).
  - Built-in À-Trous Wavelet denoiser enabled by default.
- **Modal Status Bar & Numeric Readouts**:
  - Live millimeter, angle, and distance feedback during active transforms, extrusions, and insets.
  - Real-time numerical keyboard typing buffer with Enter confirmation.
- **High-Poly Stress Benchmarking**:
  - Automated stress test suite verifying 100k+ polygon memory safety, 2-manifold BMesh invariants, sub-millisecond undo/redo throughput, and 60 FPS hover raycast picking.
- **Codebase Quality & Hardening**:
  - 330 automated tests passing with 0 failures across all 7 workspace crates.
  - 0 compiler warnings, 0 clippy warnings under `cargo clippy --workspace -- -D warnings`.
  - 100% pure safe Rust (`zero unsafe` blocks).
  - All files strictly formatted under `cargo fmt --all -- --check`.

### Added
- **Drag-and-Drop Dockable Workspace (`egui_dock`)**:
  - Full tab rearranging and panel docking across Viewport, Outliner, Inspector, Geometry Nodes, 2D UV Editor, Timeline, and Script Console.
  - Transparent 3D viewport canvas integration preventing render-pass occlusions.
- **UV Island Parameterization & ABF++ Distortion Analysis**:
  - Per-face angular and area stretch distortion heatmap visualization directly on 2D UV charts.
  - Interactive 2D Seam Cut Mode: Click edges directly in the 2D UV canvas to cut or clear seams in real-time.
- **CAD Precision Splines & NURBS**:
  - Multi-segment 3D cubic Bézier boolean spline trimming and parametric knot splitting.
  - Interactive tangent arc snapping ($G^1$ continuity) and dynamic workplane alignment (`Alt+W`).
  - STEP (ISO 10303-21) and Continuous NURBS export.
- **XPBD Cloth Self-Collision Hardening**:
  - $O(N)$ 3D spatial hash grid particle self-collision resolution preventing fabric self-penetration.
- **Skeletal Rigging & IK Hardening**:
  - Analytic 2-Bone IK solver with Pole Vector target, Pole Twist Angle ($-180^\circ$ to $+180^\circ$), and FK/IK weight blend.
- **Hardware Ray Tracing Acceleration**:
  - Multi-million polygon BLAS partitioning into 64K-triangle chunks with strict 256-byte alignment and 64-byte TLAS instance descriptors.
- **UI/UX Collision & Glyph Hardening**:
  - Moved outliner parenting inside the master scroll area, eliminating status bar overflow.
  - Replaced all non-ASCII emoji glyphs with standard 7-bit ASCII badges, eliminating font fallback tofu boxes.
  - Right-anchored panel toggles and isolated ribbon horizontal scroll.
  - 281 passing unit and integration tests across 7 workspace crates.
  - Strict Zajfan Engineering Line Ceiling ($\le 630$ lines per `.rs` file) and 100% pure safe Rust (`zero unsafe`).

## [1.0.0] - 2026-11-25 - Official Launch Release

### Added
- **Native OS File Dialogs**: Integrated native file choosers via `rfd` for Open, Save, Save As, and 3D Model Import.
- **Autosave & Crash Recovery**: Background session snapshot engine writing to `~/.plumb3d/autosave/` every 180 seconds with gold recovery banner on unexpected exit.
- **Hard-Surface Boolean Engine**: Watertight BSP-tree Constructive Solid Geometry (`Union`, `Difference`, `Intersection`) with $O(1)$ seam welding and degenerate polygon culling.
- **CAD Precision Snapping**:
  - Vertex magnetic snapping (`V` key toggle) with HUD coordinates and cyan glow ring.
  - Edge midpoint and polygon face centroid snapping.
  - Grid increment presets ($1\,\text{mm}$, $10\,\text{mm}$, $10\,\text{cm}$, $1\,\text{m}$) accessible via ribbon bar and inspector.
  - Rotation angle constraints holding `Ctrl` ($15^\circ$), `Shift` ($45^\circ$), or `Ctrl+Shift` ($90^\circ$).
- **Occlusion Culling**: Raycast depth and surface normal testing in solid shading mode preventing accidental click-throughs to back-facing geometry.
- **Cross-Platform Release Automation**: Added canonical scripts (`build.sh`, `build.cmd`, `build.ps1`, `package_release.sh`) and GitHub CI/CD workflows.

## [0.9.5] - 2026-11-24
- Hard-surface CSG Boolean hardening with coplanar plane clipping.
- CAD snapping indicators and angle constraint presets.

## [0.9.0] - 2026-11-24
- Native OS dialog integration for STL, OBJ, glTF, and PLY exports.
- Viewport sub-element occlusion culling and back-face filtering in marquee select.
- Background autosave manager and session restore prompt.

## [0.8.5] - 2026-11-23
- 2-Manifold BMesh Half-Edge geometric kernel.
- WGPU 23 hardware-accelerated viewport with MatCap, Studio PBR, and Film LookDev tonemapping.
- Pure-Rust Monte Carlo path tracer with BVH traversal and thin-lens bokeh depth of field.
