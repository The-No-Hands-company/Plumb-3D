# Plumb 3D User Guide

Welcome to the **Plumb 3D User Guide**! This comprehensive manual walks you through the concepts, tools, shortcuts, and workflows of this next-generation 3D modeling and rendering suite engineered in 100% Safe Pure Rust.

---

## Table of Contents
1. [User Interface Layout & Docking System](#1-user-interface-layout--docking-system)
2. [Viewport Navigation & Camera Controls](#2-viewport-navigation--camera-controls)
3. [Selection & Transform Gizmos](#3-selection--transform-gizmos)
4. [Mesh Modeling & Interactive Modals](#4-mesh-modeling--interactive-modals)
5. [CAD Precision Drafting & NURBS Splines](#5-cad-precision-drafting--nurbs-splines)
6. [Hard-Surface Cutters & Kitbash Modals](#6-hard-surface-cutters--kitbash-modals)
7. [3ds Max-Style Parametric Modifier Stack](#7-3ds-max-style-parametric-modifier-stack)
8. [Digital Sculpting & Dynamic Topology](#8-digital-sculpting--dynamic-topology)
9. [Texture Painting & Polypaint](#9-texture-painting--polypaint)
10. [UV Unwrapping & ABF++ Distortion Analysis](#10-uv-unwrapping--abf-distortion-analysis)
11. [Physics, XPBD Cloth & Fluid Particles](#11-physics-xpbd-cloth--fluid-particles)
12. [Skeletal Rigging, Constraints & 2-Bone IK](#12-skeletal-rigging-constraints--2-bone-ik)
13. [Animation Timeline & Motion Matching](#13-animation-timeline--motion-matching)
14. [Visual Geometry Nodes](#14-visual-geometry-nodes)
15. [Multi-Engine Scripting (Rhai, Python, Lua)](#15-multi-engine-scripting-rhai-python-lua)
16. [Production Path Tracer & Hardware RT](#16-production-path-tracer--hardware-rt)
17. [CAM 3D Print Quality Inspector & Slicing](#17-cam-3d-print-quality-inspector--slicing)
18. [Class-A Surface Diagnostics & Curvature Analysis](#18-class-a-surface-diagnostics--curvature-analysis)
19. [Multi-Body CAD Assemblies & Kinematics](#19-multi-body-cad-assemblies--kinematics)
20. [Technical 2D Engineering Drawings & GD&T](#20-technical-2d-engineering-drawings--gdt)
21. [Sheet Metal Design & CNC Flat-Pattern Unfolding](#21-sheet-metal-design--cnc-flat-pattern-unfolding)
22. [Gestural Modeling & 8-Directional Radial Pie Menu](#22-gestural-modeling--8-directional-radial-pie-menu)
23. [Mechanical Part Generators, Fasteners & Involute Gears](#23-mechanical-part-generators-fasteners--involute-gears)
24. [Finite Element Analysis (FEA) Structural Simulation](#24-finite-element-analysis-fea-structural-simulation)
25. [CAM & CNC G-Code Toolpath Generator (3-Axis Machining)](#25-cam--cnc-g-code-toolpath-generator-3-axis-machining)
26. [Parametric Design Tables & Global Expression Variables](#26-parametric-design-tables--global-expression-variables)
27. [Generative Design & SIMP Topology Optimization](#27-generative-design--simp-topology-optimization)
28. [CAD Solid Certification, Physical Mass Properties & Kinematic Mobility](#28-cad-solid-certification-physical-mass-properties--kinematic-mobility)
29. [Mold & Die Tooling Design (Draft Diagnostics & Core/Cavity Mold Splitter)](#29-mold--die-tooling-design-draft-diagnostics--corecavity-mold-splitter)
30. [Implicit Distance Fields & Dual Contouring (SDF Modeling Kernel)](#30-implicit-distance-fields--dual-contouring-sdf-modeling-kernel)
31. [Corner-Table Topology & High-Density Sculpting Kernel](#31-corner-table-topology--high-density-sculpting-kernel)
32. [3D Gaussian Splatting & Viewport Radiance Field Rasterizer](#32-3d-gaussian-splatting--viewport-radiance-field-rasterizer)
33. [GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry](#33-gpu-driven-meshlet-cluster-pipeline--virtualized-geometry)
34. [Volumetric Polyhedral Cell Mesh (Half-Face) & 3D Voronoi Solid Fracture](#34-volumetric-polyhedral-cell-mesh-half-face--3d-voronoi-solid-fracture)
35. [Weiler Non-Manifold Radial-Edge & Baumgart Winged-Edge Kernel](#35-weiler-non-manifold-radial-edge--baumgart-winged-edge-kernel)

---

## 1. User Interface Layout & Docking System

![Plumb 3D Welcome Hub](images/plumb_3d_welcome_hub.jpg)
![Plumb 3D Modeler Viewport](images/plumb_3d_viewport.jpg)

> **Screenshot Slot (`docs/images/ui_workspace_custom.png`)**: Drop a screenshot of your customized Free-Form Docking workspace here (`![Customized Docking Workspace](images/ui_workspace_custom.png)`).

The workspace is organized into clean, focused functional areas designed for both **absolute beginners** (click-first UI) and **pros** (keyboard-first speed):

| UI Area | Beginner Click Path | Pro Shortcut |
|---|---|---|
| **Top App Menu Bar** | Click `File`, `Edit`, `Add`, `Render`, `Window`, `Help` | `F1` Manual · `F2` Welcome · `F12` Render · `Ctrl+Space` Search |
| **Workspace Bar** | Click `Layout`, `Hard-Surface`, `CAD Precision`, `Sculpting`, `UV & Retopo`, `LookDev`, `Minimal` | Toggle **`Free Dock`** to drag/split any tab |
| **Customize & Save Layout** | Click `Customize...` in top bar (`Edit -> Preferences -> Workspaces`) -> choose `Outliner/Inspector Side`, `Dock Presets`, and **`Save as Startup Default`** | Persisted in `~/.config/plumb3d/workspaces.json` |
| **Left Tool Strip** | Click `Move`, `Rotate`, `Scale`, `Extrude`, `Inset`, `Bevel`, or Sculpt Brushes | `G` / `R` / `S` / `E` / `I` / `Ctrl+B` |
| **Scene Outliner** | Click objects to select, toggle visibility, or switch to Action History (`Left` or `Right` side) | `P` Parent · `Shift+P` Unparent · `Ctrl+J` Join |
| **Properties Inspector** | Adjust Transform, Modifier Stack, PBR Materials, and Sculpt Settings (`Right` or `Left` side) | `Tab` toggles `Object <-> Edit` |
| **Sculptor Startup Canvas** | Opens directly on a **Clay Sphere** (or **Plumb Bob**) in **MatCap Clay** with wireframe off by default | Toggle `WF` in the Sculpt bar for optional wireframe |

---

## 2. Viewport Navigation & Camera Controls

- **Orbiting**: Hold `Alt + Left Mouse Button` or press `Middle Mouse Button (MMB)` and drag to tumble around the active pivot.
- **Panning**: Hold `Alt + MMB` or `Shift + MMB` and drag to pan laterally.
- **Zooming**: Scroll the `Mouse Wheel` up/down to zoom smoothly.
- **Focusing (`F`)**: Press `F` or `Numpad .` to instantly frame the camera view onto the selected object or sub-elements.
- **Orthographic Snapping**:
  - `Numpad 1`: Front View
  - `Numpad 3`: Right View
  - `Numpad 7`: Top View
  - `Numpad 5`: Toggle Perspective / Orthographic projection
  - `Numpad 0`: Toggle Active Camera View / Free Orbit
- **6-Axis Navigation Compass**: Click the colored axes ($+X, -X, +Y, -Y, +Z, -Z$) in the top-right corner to snap to orthogonal projections; drag the sphere to orbit.

---

## 3. Selection & Transform Gizmos

### Selection Modes
- **Object Mode (`Tab`)**: Click any model to select it. The active object receives a bright selection wireframe and corner bounds.
- **Edit Mode (`Tab`)**: Sub-element selection levels:
  - `1`: Vertex selection level.
  - `2`: Edge selection level.
  - `3`: Face selection level.
- **Multi-Select**: Hold `Shift` while clicking to add or remove elements.
- **Box Select (`B`)**: Click and drag a marquee rectangle across the screen.
- **Select All (`A`) / Deselect All (`Alt + A`)**.
- **Select Linked (`L`)**: Hover over geometry and press `L` to select all connected manifold geometry.
- **Edge Loop (`Alt + L`)**: Select continuous topological quad edge rings.
- **Invert Selection (`Ctrl + I`)**: Invert the current selection set.

### Transform Gizmos
- `W` (Translate): 3D arrowhead cones for axial movement, planar tiles ($XY, XZ, YZ$), and center ring for screen-space movement.
- `E` (Rotate): Smooth rings around each principal axis with angle readout.
- `R` (Scale): 3D cubes on axis tips for axial scaling, and a center cube for uniform scaling.
- **Coordinate Space (`,`)**: Press `,` (Comma) to cycle between Global, Local, Normal, and View coordinates.
- **Precision Snapping (`V`)**: Toggle vertex, midpoint, face center, and grid magnetic snapping.

---

## 4. Mesh Modeling & Interactive Modals

All modeling tools operate on a **2-Manifold BMesh Half-Edge kernel** with complete undo/redo history (`Ctrl+Z` / `Ctrl+Y`).

### Extrude (`E`)
Select faces (or edges) and press `E`. Drag the mouse to pull new geometry outward along surface normals. Watertight side-wall polygons are generated automatically. Click `LMB` or press `Enter` to confirm.

### Direct Push-Pull (`Shift + E`)
Select a face and press `Shift+E` (or click-drag a face directly). Extruding outward adds volume; pushing inward automatically creates recessed pockets or boolean cutouts.

### Bevel (`Ctrl + B`)
Select edges or faces and press `Ctrl+B`. Drag the mouse to expand bevel width. **Scroll the Mouse Wheel** while dragging to increase or decrease the number of bevel profile segments.

### Inset (`I`)
Select faces and press `I`. Drag inward to create an inset boundary ring. Press `I` again during the drag to toggle between:
- **Region Inset**: Insets the outer perimeter of contiguous selected faces as a single patch.
- **Individual Inset**: Insets each selected face independently.

### Interactive Knife Tool (`K`)
Press `K` to enter Knife cut mode. The crosshair snaps to vertices and edges. Click `LMB` to place cut points. Press `Enter` or `Space` to commit the cut; the engine bisects polygons and heals half-edge twin pointers cleanly.

### Loop Cut & Slide (`Ctrl + R`)
Press `Ctrl+R` and hover over a quad face. A preview cut ring appears perpendicular to the hovered edge. Click `LMB` to confirm the cut ring, then slide the mouse along the loop to position the cut. Click `LMB` again to finalize.

### Bridge Edge Loops
Select two boundary edge loops and trigger **Bridge Edge Loops** in the Mesh menu or context menu to loft connecting quad strips with twist and segment controls.

---

## 5. CAD Precision Drafting & NURBS Splines

- **Interactive Bézier Pen Tool (`P`)**: Click to place anchor points; drag to adjust smooth tangent handles. Press `C` to close the curve or `Enter` to commit to the scene graph.
- **Boolean Spline Trimming**: Intersect arbitrary 3D cubic Bézier curves; the solver computes exact intersection parameters, inserts subdivision knots, and trims segments inside or outside boundaries.
- **Continuous Tangent Arc Fillets ($G^1$)**: Replaces sharp curve corners with circular fillet arcs ensuring first-derivative continuity.
- **Cursor Tangent Snapping**: Cursor automatically snaps to curve tangents and normal projections for precision CAD drafting.
- **Pipe Sweeps & Revolve (Lathe)**: Generate hollow tubes or solid pipes along 3D splines, or revolve profiles around axes into rotationally symmetric vessels.
- **CAD Construction Workplane (`Alt+W`)**: Align the dynamic workplane to any polygonal face. Draw curves and transform objects directly in the aligned construction frame. Press `Alt+X` to symmetrize across the workplane.
- **STEP (ISO 10303-21) Export**: Export bicubic B-spline NURBS surfaces directly into industry-standard CAD formats.

---

## 6. Hard-Surface Cutters & Kitbash Modals

- **Direct Cutter Modal (`C`)**:
  - **Box Cutter**: Drag a rectangular cutting profile across the surface; push inward to create clean subtractive boolean cavities.
  - **Circle Cutter**: Draw circular counter-bores and through-holes.
  - **Ngon Cutter**: Click custom polygonal boundary points to cut complex architectural recesses.
  - **Radial Compound Cutter**: Circular array cutting for bolt patterns, vents, and turbine casings.
  - **Ghost Cutter Preview**: Move and rotate cutting shapes in 3D space with `W/E/R` before committing booleans.
- **Hardware Kitbash Tool (`K` / `Shift + K`)**:
  - Drop industrial hex bolts, allen screws, slotted vents, and latches directly onto surfaces with surface-normal alignment.
- **Conformal Decals & Weld Beads**: Project floating surface details and procedural welding beads along sharp seam edges.

---

## 7. 3ds Max-Style Parametric Modifier Stack

Located in the Properties Inspector on the right, the non-destructive modifier stack allows stacking procedural operations:

- **Generate**: SubD Catmull-Clark (with semi-sharp edge/vertex crease weights `Shift+E` / `Shift+V`), Bevel Chamfer, Array, Solidify, Screw (Lathe), Triangulate, Wireframe.
- **Boolean**: Real-time Constructive Solid Geometry (`Union`, `Difference`, `Intersection`) referencing other scene nodes.
- **Deform**: Simple Deform (Bend, Twist, Taper, Stretch), Lattice FFD, Curve Deform, Shrinkwrap, Morpher (Blendshapes), Linear Blend Skinning.
- **Decimate**: Garland-Heckbert Quadric Error Metric (QEM) polygon reduction preserving silhouettes.
- **Simulation**: XPBD Cloth, SPH Fluid Particles, Rigid Bodies.

---

## 8. Digital Sculpting & Dynamic Topology

Switch to **Sculpt Mode** via the mode selector in the top ribbon:

- **Brushes**: Clay, Grab (Move), Crease, Smooth, Inflate, Flatten, Pinch, Scrape, SnakeHook.
- **Dynamic Topology (DynTopo)**: Automatically tessellates and subdivides edges under the brush stroke, allowing unlimited freeform sculpting without pre-subdividing the base mesh.
- **Symmetry**: Live mirror sculpting across $X, Y, Z$ planes with multi-point visual feedback.
- **Brush Controls**: Adjust Radius with `[` and `]`, or interactively in the Inspector.

---

## 9. Texture Painting & Polypaint

- **Vertex Color Painting**: Paint RGBA colors directly onto mesh vertices with smooth spherical falloff brushes.
- **Weight Painting**: Assign bone influence weights or modifier density masks with color-coded heatmaps (Blue $= 0.0 \to$ Red $= 1.0$).
- **Linear Gradient Tool**: Click-and-drag linear falloff gradients across vertices.
- **Cavity & Curvature Shading**: Real-time geometric curvature preview emphasizing crevices and high-frequency edges.

---

## 10. UV Unwrapping & ABF++ Distortion Analysis

Open the **2D UV Editor** via **Window -> 2D UV Editor**:

- **Unwrapping Algorithms**: Conformal Tutte Disk Harmonic parameterization, LSCM unwrap, and Smart UV Angle Projection.
- **ABF++ Distortion Heatmap**: Check **Heatmap** to render per-face distortion gradients directly over the 2D canvas:
  - Deep Blue ($D=0.0$): Perfect isometric / conformal match.
  - Cyan / Green: Low distortion.
  - Yellow / Red: High angle shear or area compression.
- **Interactive 2D Seam Cut Mode**: Click **Cut Seams [ON]** to interactively click edges in the 2D UV view to cut or clear seams.
- **UV Island Packing & Tools**: Pack Islands with uniform texel density, Rotate CW/CCW, Flip Horizontal/Vertical, Scale, and Laplacian UV Relaxation.

---

## 11. Physics, XPBD Cloth & Fluid Particles

- **XPBD Cloth Simulator**:
  - Extended Position-Based Dynamics with stretch/shear constraints, isometric bending, pneumatic pressure inflation, and ground plane collision.
  - **Spatial Hash Grid Self-Collision**: $O(N)$ neighborhood search prevents cloth from penetrating through its own folds.
- **SPH Fluid Dynamics**: Smoothed-Particle Hydrodynamics simulating water droplets and viscous fluids.
- **Rigid Body Dynamics**: Gravity, linear impulse, and restitution collisions against ground and obstacle colliders.
- **Simulation Baking**: One-click bake of physics simulations into keyframed animation tracks.

---

## 12. Skeletal Rigging, Constraints & 2-Bone IK

- **Armatures & Bones**: Add joint hierarchies and automatically bind skin envelopes with heat diffusion weighting.
- **Analytic 2-Bone IK Solver**:
  - Law of Cosines solver with **Pole Vector target**, **Pole Twist Angle ($ -180^\circ$ to $+180^\circ$)**, and **FK/IK Weight Blend**.
- **Cyclic Coordinate Descent (CCD) IK**: Solves multi-joint kinematic chains with damping and target reach tolerance.
- **Parametric Constraints**: Aim (Look-At with World Up), Parent (offset maintaining), and Spline Path Follow.

---

## 13. Animation Timeline & Motion Matching

- **Timeline Controls**: Frame scrubbing, playback/loop, start/end frame range, and current frame readout.
- **Keyframe Tracks**: Dopesheet view with Linear, Step, and Smooth Bézier spline interpolation curves.
- **Inertialization Smooth Decay**: Blends jarring animation transitions into natural continuous motion.
- **Motion Matching Database**: Real-time trajectory prediction and feature cost querying for responsive character locomotion.

---

## 14. Visual Geometry Nodes

Open the **Geometry Nodes Canvas** via **Window -> Geometry Nodes**:

- Visual Directed Acyclic Graph (DAG) for procedural modeling.
- **Nodes**: Primitives (Cube, Cylinder, Sphere, Grid), Transforms, Noise Displacement, Point Scattering / Instancing, Curve Fillet/Revolve, Math operations, and Boolean CSG.
- Host any node graph as a live modifier in an object's stack.

---

## 15. Multi-Engine Scripting (Rhai, Python, Lua)

Open the **Script Console** via **Window -> Script Console**:

- **Native Rhai**: 100% pure-safe Rust scripting runtime with memory caps and instruction step limits. First-class access to math vectors, meshes, and scene nodes.
- **Python 3 & Lua 5.4**: Integrated multi-engine runners for external pipeline scripts.
- **Interactive REPL**: Multiline script editor with stdout capture and execution timing.

---

## 16. Production Path Tracer & Hardware RT

Press **`F12`** or select **Render -> Production Path Tracer**:

- Multi-threaded CPU Monte Carlo path tracing engine powered by **Rayon**.
- Cook-Torrance Microfacet specular BRDF, Lambertian diffuse, dielectric Fresnel glass transmission, and metallic reflections.
- Thin-lens optical camera with physical bokeh depth-of-field.
- **Hardware RT Acceleration**: Multi-million polygon BLAS partitioning into 64K-triangle chunks with strict 256-byte alignment and 64-byte TLAS instance descriptors.
- **Built-in LookDev Compositor**: Multi-pass separable Gaussian Bloom glow, corner vignette falloff, saturation/contrast curve grading, and ACES Filmic tone mapping.
- PBR Texture Map Baker: Tangent-space Normal, Ambient Occlusion, and Displacement baking.

---

## 17. CAM 3D Print Quality Inspector & Slicing

Open via **Render -> 3D Print Quality Inspector**:

- **Watertightness & Manifold Validation**: Detects non-manifold boundary edges and flipped face normals.
- **Overhang Angle Heatmap**: Highlights faces exceeding support thresholds ($>45^\circ$).
- **Volume & Weight Estimation**: Real-time calculations of enclosed volume ($\text{cm}^3$) and PLA filament weight.
- **CAM Layer Slicing & G-code Export**: Computes horizontal layer contours, infill paths, and exports standard G-code for 3D printers.

---

## 18. Class-A Surface Diagnostics & Curvature Analysis

Accessed via the **CAD Precision & Diagnostics** inspector or Shading menu:

- **Dynamic Zebra Reflection Striping**: Simulates parallel fluorescent lighting tubes reflected across surfaces.
  - Aligned, unbroken stripes indicate **$G^1$ Tangency**.
  - Smoothly curving, non-kinked stripes verify **$G^2$ Curvature Continuity**.
  - Adjustable stripe frequency, angle, and high-contrast black/white or chrome palettes.
- **Screen-Space Curvature Heatmaps**:
  - **Gaussian Curvature ($K = \kappa_1 \kappa_2$)**: Distinguishes synclastic dome regions ($K > 0$), anticlastic saddle/hyperbolic regions ($K < 0$), and developable flat/cylindrical surfaces ($K = 0$).
  - **Mean Curvature ($H = \frac{\kappa_1 + \kappa_2}{2}$)**: Visualizes overall surface tension and minimal surface properties.
  - Colormaps: Turbo, Cool-to-Warm, Jet, and Grayscale with numeric min/max bounds.
- **$G^0 / G^1 / G^2$ Seam Continuity Diagnostics**:
  - Automatically iterates boundary edges between adjacent surface sheets to detect positional gaps ($G^0$), dihedral angle kinks ($G^1$), and radius discontinuities ($G^2$).
- **Porcupine Curvature Combs**:
  - Renders 3D needle vectors along curve rails showing local curvature magnitude and inflection points where curvature crosses zero.

---

## 19. Multi-Body CAD Assemblies & Kinematics

Accessed via the **Assembly** tab in the Inspector:

- **MateConnectors**:
  - Local coordinate reference frames placed on vertices, edges, face centers, or cylinder axes with explicit Origin, Up, and Normal vectors.
- **7 Kinematic Joint Types**:
  - **Coincident**: Locks translational separation between planar faces.
  - **Concentric**: Aligns central cylindrical axes (pins, shafts, bushings).
  - **Revolute**: Single rotational degree of freedom (hinge, pivot).
  - **Prismatic**: Single linear sliding degree of freedom along an axis.
  - **Cylindrical**: Combined rotation and sliding along a shared cylinder axis.
  - **Gear**: Coupled rotational ratio ($N_1 : N_2$) between gear bodies.
  - **Fixed**: Rigidly locks all 6 degrees of freedom.
  - **Alignment Flips**: Toggle between `Aligned` and `AntiAligned` orientations.
- **Separating Axis Theorem (SAT) 3D Clash Detection**:
  - AABB broadphase bounding volume filtering for instant rejection of non-overlapping bodies.
  - Narrowphase exact triangle-triangle SAT intersection detecting spatial interferences.
  - Computes penetration depth and categorizes contacts into hard **Interference** clashes vs safe **Clearance** margins.
- **Exploded View Sequencer**:
  - Multi-step assembly explosion sequencing with interactive scrub slider ($0.0 \to 1.0$).
  - Procedural 3D dashed trail lines linking exploded components back to their assembled positions.

---

## 20. Technical 2D Engineering Drawings & GD&T

Accessed via the **Drafting** tab in the Inspector:

- **Orthographic Multi-View Projection Engine**:
  - Supports **First-Angle (ISO)** and **Third-Angle (ANSI)** projection standards.
  - Automatically generates 4 standard orthographic views: Front, Top, Right, and Isometric ($30^\circ/30^\circ$).
- **Analytical Vector Hidden Line Removal (HLR)**:
  - Raycasts and surface occlusion tests classify every model edge:
    - `VisibleSolid`: Unobstructed foreground edges (rendered in solid black).
    - `HiddenDashed`: Occluded internal edges (rendered in dashed lines).
    - `SilhouetteOutline`: Exterior boundary profile silhouettes.
- **ASME Y14.5 Geometric Dimensioning & Tolerancing (GD&T)**:
  - Feature Control Frames: Position, Flatness, Perpendicularity, Concentricity, and Runout.
  - Material condition symbols: Maximum Material Condition (MMC - $\textcircled{\text{M}}$), Least Material Condition (LMC - $\textcircled{\text{L}}$), and Regardless of Feature Size (RFS).
  - Parametric witness dimension lines, diametral callouts ($\varnothing$), and center marks.
- **Standard Drawing Sheet Templates & Vector Export**:
  - ISO standards: A4, A3, A2, A1, A0.
  - ANSI standards: A (Letter), B (Tabloid), C, D, E.
  - Formal title blocks with Part Name, Material, Scale, Date, and Engineering approval.
  - 1-click export to **AutoCAD DXF** and high-resolution **Vector SVG**.

---

## 21. Sheet Metal Design & CNC Flat-Pattern Unfolding

Accessed via the **Sheet Metal** tab in the Inspector:

- **DIN 6935 K-Factor Bend Physics**:
  - Accurate neutral axis mechanics accounting for sheet metal stretching and compression during press-brake air bending.
  - Calculates Bend Allowance ($\text{BA}$), Outside Setback ($\text{OSSB}$), and Bend Deduction ($\text{BD}$).
  - Standard material presets: Mild Steel ($K=0.44$), Aluminum ($K=0.40$), and Stainless Steel ($K=0.50$).
  - Built-in corner relief notches: Rectangular, Tear (slit), and Round.
- **Base Flange & Edge Flange Builders**:
  - **Base Flange**: Creates planar solid sheet metal blanks with uniform thickness.
  - **Edge Flange**: Bends selected boundary edges upward or downward at specified angles (e.g. $90^\circ$, $45^\circ$) with true concentric cylindrical bend transitions and straight flange extensions.
- **1-Click CNC Flat-Pattern Unfolding**:
  - Flattens 3D folded brackets into 2D cut patterns using neutral axis compensation.
  - Extracts outer cutting perimeter and press-brake bend centerlines with angle, direction (`BEND UP` / `BEND DOWN`), and allowance callouts.
  - **Multi-Layer AutoCAD DXF Exporter**: Generates industry-standard CAD layers (`OUTER_CUT` for laser/waterjet, `BEND_UP` and `BEND_DOWN` for press brake CNC).
  - **SVG Exporter**: Vector drawing with color-coded bend dashed lines.

---

## 22. Gestural Modeling & 8-Directional Radial Pie Menu

- **Radial Pie Menu (`Space` or Hold `Tab`)**:
  - Instant circular menu centered at the mouse cursor. Flicking the mouse in one of the 8 cardinal directions triggers modeling operators with muscle memory speed:
    - **East ($0^\circ$)**: Extrude Region (`E`)
    - **North-East ($45^\circ$)**: Direct Push-Pull (`Shift+E`)
    - **North ($90^\circ$)**: Bevel Edge / Chamfer (`Ctrl+B`)
    - **North-West ($135^\circ$)**: Loop Cut and Slide (`Ctrl+R`)
    - **West ($180^\circ$)**: Inset Face (`I`)
    - **South-West ($225^\circ$)**: Align CAD Workplane (`Alt+W`)
    - **South ($270^\circ$)**: Interactive Knife Bisect (`K`)
    - **South-East ($315^\circ$)**: Cycle Sub-element level (Vertex $\to$ Edge $\to$ Face)
- **CAD Workplane Snapping (`Alt+W`)**:
  - Instantly aligns an infinite planar construction grid to any selected face or normal vector.
  - Symmetrize geometry across the active workplane using `Alt+X`.

---

## 23. Mechanical Part Generators, Fasteners & Involute Gears

Accessed via the **Mechanical** tab in the Inspector or the Command Palette (`F3`):

### 1. ISO / ANSI Standard Fasteners
- **Standard Thread Sizes**: Covers M2, M2.5, M3, M4, M5, M6, M8, M10, M12, M16, M20, M24, and M30.
- **Fastener Styles**:
  - **ISO 4014 / DIN 931 Hex Head Bolt**: Hexagonal head with standardized width across flats ($s$), head height ($k$), and cylindrical shank of custom length ($L$).
  - **ISO 4762 / DIN 912 Socket Head Cap Screw (SHCS)**: Cylindrical head with internal hex drive socket.
  - **ISO 4032 / DIN 934 Hex Nut**: Hexagonal nut body with internal clearance bore.
  - **ISO 7089 / DIN 125 Flat Washer**: Standard plain flat washer disc ($d_1$ inner, $d_2$ outer, $s$ thickness).
  - **DIN 127 Lock Washer**: Helical split spring lock washer with continuous elevation ramp and split gap.
- **1-Click Placement**: Spawns watertight 2-manifold BMesh geometry directly into the active scene.

### 2. Involute Gear Transmission Engine
- **Kinematic Transmission Styles**:
  - **Spur Gear**: Straight teeth extruded axially along face width $b$.
  - **Helical Gear**: Continuous cylindrical tooth twist determined by the helix angle $\beta$ ($\Delta\theta = \frac{b \tan\beta}{r}$).
  - **Bevel Gear**: Conical gear teeth tapering towards a pitch cone apex for intersecting $90^\circ$ shaft drives.
- **AGMA / ISO Tooth Profile Calculations**:
  - Standard Module $m$ (mm), tooth count $Z$, and pressure angle $\alpha$ ($20.0^\circ$ standard, $14.5^\circ$).
  - Pitch diameter $d = m \cdot Z$, base radius $r_b = r \cdot \cos\alpha$.
  - Addendum $h_a = 1.0 \cdot m$, dedendum $h_f = 1.25 \cdot m$.
  - True analytical involute curve generation ($x = r(\phi)\cos\theta, y = r(\phi)\sin\theta$) preventing undercut.
  - Center shaft mounting bore with parametric diameter.

### 3. Roller Chain Sprockets (ANSI B29.1)
- **Chain Pitch Classes**: ANSI #25 ($1/4"$), ANSI #35 ($3/8"$), ANSI #40 ($1/2"$), ANSI #50 ($5/8"$), ANSI #60 ($3/4"$).
- **Parametric Tooth Geometry**:
  - Pitch Circle Diameter $PCD = \frac{p}{\sin(180^\circ / N)}$.
  - Bottom Root Diameter $BD = PCD - d_r$ with cylindrical roller seating pockets.
  - Outside Tip Diameter $OD = p \cdot (0.6 + \cot(180^\circ / N))$.
  - Optional mounting hub collar with parametric hub diameter and extension length.

---

## 24. Finite Element Analysis (FEA) Structural Simulation

Accessed via the **FEA** tab in the Inspector or the Command Palette (`F3`):

### 1. Mathematical Formulation & Tet4 Meshing
- **Linear Elasticity**: Solves the continuum equilibrium equation $\nabla \cdot \boldsymbol{\sigma} + \mathbf{b} = 0$ using linear 4-node tetrahedral elements (Tet4).
- **Element Stiffness Matrix**:
  - Analytical element volume evaluation $V_e = \frac{1}{6} \det(\mathbf{J})$.
  - Strain-displacement matrix $[B]$ relating nodal displacements $\{u_e\}$ to small strain tensor $\boldsymbol{\varepsilon}$.
  - Element stiffness $[k_e] = [B]^T [D] [B] \cdot V_e$, where $[D]$ is the 3D isotropic constitutive Hooke's tensor.
- **Global Solver**:
  - Assembles global stiffness $[K] \{U\} = \{F\}$.
  - Solves for nodal displacements using a Preconditioned Conjugate Gradient (PCG) iterative solver with diagonal preconditioning.

### 2. Engineering Materials & Boundary Conditions
- **Isotropic Material Models**:
  - Young's Modulus ($E$), Poisson's Ratio ($\nu$), Yield Strength ($\sigma_y$), and Density ($\rho$).
  - Standard presets: ASTM A36 Structural Steel, Aluminum 6061-T6, Titanium Ti-6Al-4V, PLA Plastic (3D print), and ABS Plastic.
- **Support Constraints**:
  - Fixed Support: Constrains all 3 translational degrees of freedom ($u_x = 0, u_y = 0, u_z = 0$).
  - Surface normal constraints (roller constraints).
- **Applied Mechanical Loads**:
  - Directional force vectors in Newtons ($\vec{F} = [F_x, F_y, F_z]$) distributed across selected surface nodes.
  - Gravitational body forces ($\vec{g} = [0, 0, -9.81]\,\text{m/s}^2 \cdot \rho V_e$).

### 3. Stress Recovery & Failure Criteria
- **Cauchy Stress Tensor**: Recovers $\boldsymbol{\sigma} = [\sigma_{xx}, \sigma_{yy}, \sigma_{zz}, \tau_{xy}, \tau_{yz}, \tau_{zx}]$ across all mesh elements.
- **Von Mises Equivalent Stress**:
  $$\sigma_v = \sqrt{\frac{1}{2}\left[(\sigma_{xx}-\sigma_{yy})^2 + (\sigma_{yy}-\sigma_{zz})^2 + (\sigma_{zz}-\sigma_{xx})^2 + 6(\tau_{xy}^2 + \tau_{yz}^2 + \tau_{zx}^2)\right]}$$
- **Factor of Safety (FoS)**:
  - Evaluates structural integrity against material yield: $\text{FoS} = \frac{\sigma_y}{\max(\sigma_v, 10^{-6})}$.
  - Color-coded safety status: **SAFE** ($\text{FoS} \ge 2.0$), **MARGINAL YIELD** ($1.0 \le \text{FoS} < 2.0$), or **YIELD EXCEEDED / PLASTIC FAILURE** ($\text{FoS} < 1.0$).
- **Deformation Displacement Overlay**:
  - Magnifies infinitesimal physical deflections by a parametric scale factor ($1\times - 1000\times$) to visualize structural flexure, bending modes, and compliance.

## 25. CAM & CNC G-Code Toolpath Generator (3-Axis Machining)

Accessed via the **CAM** tab in the Inspector or the Command Palette (`F3`):

### 1. CNC Tooling & Machining Physics
- **Supported Cutter Geometries**:
  - **Flat End Mill**: Cylindrical flat bottom for face milling, rectangular pocketing, slotting, and 2.5D clearing.
  - **Ball End Mill**: Hemispherical tip ($R = D / 2$) for 3D contoured surface finishing with minimal cusp/scallop height.
  - **Bull Nose (Toroidal)**: Cylindrical body with corner radius ($R_c$) for high-feed roughing and fillet blending.
  - **Chamfer Mill**: Conical cutter ($90^\circ$ / $45^\circ$) for deburring, edge beveling, and hole countersinking.
  - **Twist Drill**: Conical tip drill ($118^\circ$ / $135^\circ$) for deep hole making.
- **Machining Physics Readouts**:
  - Surface Cutting Speed: $V_c = \frac{\pi \cdot D \cdot S}{1000}\,\text{m/min}$.
  - Chip Load / Feed per Tooth: $f_z = \frac{F}{S \cdot z}\,\text{mm/tooth}$.

### 2. Machining Strategies & Path Planning
- **Planar Facing**:
  - High-speed top face planar cleanup with bidirectional zigzag or unidirectional raster passes.
  - Parametric stepover ($a_e$) and stepdown depth of cut ($a_p$).
- **2.5D Adaptive Clearing Roughing**:
  - Multi-level Z slicing clearing raw stock volume around solid part boundaries.
  - Enforces radial and axial stock-to-leave allowances for subsequent finish operations.
- **3D Contoured Surfacing**:
  - Parallel raster finishing following 3D complex sculpts and NURBS surfaces.
  - Downward raycasting height sampling with automatic ball end mill contact offset compensation.
- **Peck Drilling (Canned Cycles)**:
  - Deep hole drilling with incremental peck depth ($Q$) and retractions to the retract plane for chip breaking and evacuation.

### 3. Post-Processor & Universal CNC Dialects
- **Machine Controller Support**:
  - **Standard RS-274 / ISO 6983**: Clean, universal G-code.
  - **Fanuc 0i / 31i**: Line numbers (`N10`), program numbers (`O1001`), and standard safety blocks (`G90 G17 G21 G94 G40 G49 G80`).
  - **LinuxCNC**: Native open-source motion control format.
  - **GRBL / TinyG**: Compact 3-axis desktop router instructions.
  - **Haas Automation**: VF-series formatting with `%` file wrapping and canned cycle blocks.
- **Live G-Code Viewer & Export**:
  - In-app scrollable monospace G-code inspection.
  - 1-click clipboard copy and `.nc` file export.
  - Estimated cycle time (cutting feed time + rapid positioning time) and total travel distance (mm).

## 26. Parametric Design Tables & Global Expression Variables

Accessed via the **Variables** tab in the Inspector or the Command Palette (`F3`):

### 1. Mathematical Expression Parser & Units
- **Supported Operators**:
  - Addition (`+`), Subtraction (`-`), Multiplication (`*`), Division (`/`), Exponentiation (`^`), Modulo (`%`).
  - Parentheses grouping: `(Width + 10) * 0.5`.
  - Built-in mathematical constants: `pi` ($\pi = 3.14159...$), `e` ($e = 2.71828...$).
- **Built-in Functions**:
  - Trigonometry: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`.
  - Algebraic: `sqrt`, `abs`, `floor`, `ceil`, `round`, `min`, `max`.
  - Angle conversions: `deg(rad)` (radians to degrees), `rad(deg)` (degrees to radians).
- **Physical Unit Suffixes**:
  - Automatically converted into canonical internal units:
    - Metric: `mm` ($1.0$), `cm` ($10.0\,\text{mm}$), `m` ($1000.0\,\text{mm}$).
    - Imperial: `in` ($25.4\,\text{mm}$), `ft` ($304.8\,\text{mm}$).
    - Angles: `deg` ($\frac{\pi}{180}\,\text{rad}$), `rad` ($1.0$).
  - Example: `50mm + 2.5in * sin(rad(45))` evaluates automatically to exact millimeters.

### 2. Dependency Hierarchy & Cycle Detection
- **Topological Evaluation**:
  - Variables can reference any other defined variable by name (e.g., `Thickness = 2.0`, `Width = Thickness * 10`).
  - Evaluates expressions in topologically sorted order using Kahn's algorithm.
- **Circular Dependency Guard**:
  - Catches circular feedback loops (e.g. `A = B + 1`, `B = A * 2`) and marks variables with clear diagnostic error indicators without causing infinite recursion or crashes.

### 3. Design Tables & Part Configurations
- **Multi-Variant Configurations**:
  - Manage families of parts (e.g., `Small`, `Medium`, `Large`, `M3`, `M4`, `M6`) in a single unified model.
  - 1-click activation instantly propagates parameter values across the active scene.
- **Bidirectional Spreadsheet Interchange**:
  - **Export CSV**: Serializes table into standard RFC 4180 CSV text compatible with Microsoft Excel, Google Sheets, LibreOffice Calc, and ERP/PLM databases.
  - **Import CSV**: Reads configuration matrices and populates parameter columns and variant rows automatically.
- **Built-in Presets**:
  - Quick-load Metric Fastener Tables (M3–M10 standard thread pitches, head diameters, and heights).
  - Enclosure Box Families (parametric electronic enclosure dimensions).

## 27. Generative Design & SIMP Topology Optimization

Accessed via the **Generative** tab in the Inspector or the Command Palette (`F3`):

### 1. Mathematical Formulation & SIMP Method
- **Objective Function**:
  - Compliance minimization: $\min_{\boldsymbol{\rho}} c(\boldsymbol{\rho}) = \mathbf{U}^T \mathbf{K}(\boldsymbol{\rho}) \mathbf{U} = \sum_{e=1}^{N_e} (E_{min} + \rho_e^p (E_0 - E_{min})) \mathbf{u}_e^T \mathbf{k}_0 \mathbf{u}_e$.
- **Volume Fraction Constraint**:
  - Target solid volume fraction: $\frac{\sum_e \rho_e v_e}{\sum_e v_e} \le V_f$ (e.g. $V_f = 0.40$ reduces part weight by 60%).
- **Material Penalization ($p$)**:
  - Penalizes intermediate densities ($p = 3.0$) so that intermediate values become mechanically inefficient, forcing elements to converge towards true solid ($\rho = 1.0$) or void ($\rho = 0.001$).
- **Optimality Criteria (OC) Update**:
  - Sensitivities: $\frac{\partial c}{\partial \rho_e} = -p \rho_e^{p-1} (E_0 - E_{min}) \mathbf{u}_e^T \mathbf{k}_0 \mathbf{u}_e$.
  - Bisection root-finding on the Lagrange multiplier $\lambda$ combined with move limits ($m = 0.20$) to guarantee numerical stability.

### 2. Sensitivity Filtering & Non-Design Preserves
- **Mesh-Independent Convolution Filter**:
  - Eliminates checkerboard patterns and mesh-size dependency using spatial distance weighting:
    $$\widehat{\frac{\partial c}{\partial \rho_e}} = \frac{1}{\rho_e \sum_i H_{ei}} \sum_i H_{ei} \rho_i \frac{\partial c}{\partial \rho_i}, \quad H_{ei} = \max(0, R_{min} - \|\mathbf{x}_e - \mathbf{x}_i\|)$$
- **Preserve Non-Design Regions**:
  - Preserves critical functional mounting bosses, fastener holes, bearing seats, and load introduction points by clamping their element densities to $100\%$ solid ($\rho = 1.0$).

### 3. Reconstruction & Organic Lattice Infill
- **Organic Boundary Surface Extraction**:
  - Watertight 2-manifold BMesh HalfEdge boundary surface extraction using density cutoff thresholding ($\rho \ge \rho_{threshold}$).
  - Multi-iteration Laplacian smoothing converting discrete tetrahedral faceting into flowing, biomimetic cast/additive contours.
- **Load-Path Aligned Lattice Struts**:
  - Generates organic porous lattice networks within intermediate density regions ($\rho_{void} \le \rho \le \rho_{solid}$) for ultra-lightweight aerospace cores.

## 28. CAD Solid Certification, Physical Mass Properties & Kinematic Mobility

Accessed via the **Audit** tab in the Inspector or the Command Palette (`F3`):

### 1. Topological Watertightness & 3-Tier Certification
- **Manifold Verification**:
  - Validates BMesh 2-manifold invariants: zero non-manifold edges, zero bowtie vertices, and Euler-Poincaré invariant ($\chi = V - E + F = 2 - 2g - B$).
  - Detects open boundary (naked) edges, closed boundary loops, high-aspect-ratio sliver faces, and collapsed zero-area degenerate elements.
- **Certification Grades**:
  - **Grade A (Certified Watertight Solid)**: Complete 2-manifold closed shell with positive volume, suitable for CNC 5-axis machining, precision casting, and 3D printing.
  - **Grade B (Valid Open Surface Sheet)**: Continuous orientable surface with clean boundary loops, suitable for sheet metal forming and aerodynamic lofting.
  - **Grade F (Defective / Non-Manifold)**: Geometry requiring remeshing or topological cleanup before manufacturing export.

### 2. Exact Physical Mass Properties via Divergence Theorem
- **Polyhedral Simplex Integration**:
  - Exact polyhedral volume $V = \frac{1}{6} \sum (\mathbf{p}_0 \cdot (\mathbf{p}_1 \times \mathbf{p}_2))$ and surface area $A$.
  - Center of Mass / Centroid $\mathbf{C} = \frac{1}{4V} \sum v (\mathbf{p}_0 + \mathbf{p}_1 + \mathbf{p}_2)$.
- **Second-Order Inertia Tensor Matrix**:
  - Exact $3 \times 3$ moments and products of inertia about the local origin:
    $$I_{xx} = \rho \int (y^2 + z^2) dV, \quad I_{xy} = -\rho \int xy \, dV$$
  - Steiner's Parallel Axis Theorem shifts to the Center of Mass:
    $$I_{xx}^{(c)} = I_{xx} - M(C_y^2 + C_z^2), \quad I_{xy}^{(c)} = I_{xy} + M C_x C_y$$
  - Principal Moments of Inertia ($I_1 \le I_2 \le I_3$) and Radii of Gyration ($k_x, k_y, k_z$) evaluated across 8 engineering material presets (Steel, Aluminum 6061, Titanium, Brass, Cast Iron, ABS, PLA, Carbon Fiber).

### 3. Spatial Grübler-Kutzbach Kinematic Mobility
- **Degrees of Freedom Criterion**:
  - Spatial mechanism mobility formula:
    $$M = 6(N - N_g) - \sum_{i=1}^J (6 - f_i)$$
    where $N$ = rigid bodies, $N_g$ = grounded bodies, $J$ = kinematic joints, and $f_i$ = joint degrees of freedom.
- **Classification**:
  - **Movable Mechanism ($M > 0$)**: Displays independent system degrees of freedom.
  - **Isostatic Rigid Structure ($M = 0$)**: Statically determinate, exactly constrained.
  - **Hyperstatic Over-Constrained ($M < 0$)**: Diagnoses $|M|$ redundant constraints that could cause mechanical binding.

### 4. Geometric Kernel Benchmark Telemetry
- Standardized micro-benchmark execution measuring microseconds and throughput for BMesh synthesis, FEA PCG linear elasticity, CAM toolpath motion planning, and SIMP topology optimization.

## 29. Mold & Die Tooling Design (Draft Diagnostics & Core/Cavity Mold Splitter)

Accessed via the **Mold** tab in the Inspector or the Command Palette (`F3`):

### 1. Draft Angle Analysis & Diagnostics
- **Draft Angle Formulation**:
  - Evaluates per-face draft angle $\theta = \arcsin(\mathbf{n} \cdot \mathbf{d}_{pull})$ relative to the mold draw vector ($\pm Z, \pm X, \pm Y$).
- **Color-Coded Diagnostic Heatmaps**:
  - **Positive Draft (Green)**: $\theta \ge \theta_{min}$ (e.g. $1.5^\circ$). Surfaces release cleanly from the mold cavity during part ejection without scuffing or drag marks.
  - **Zero Draft Warning (Yellow)**: $|\theta| \le \theta_{tol}$. Near-vertical walls where lack of draft angle poses risk of friction, part sticking, and surface blemishes.
  - **Undercut Negative Draft (Red)**: $\theta < -\theta_{tol}$. Geometric features trapped in the mold block requiring secondary mechanical actuation (side-action slides, angled lifters, or collapsible cores).
- **Direct Demoldability Verification**:
  - Automatically assesses whether the part can be fabricated in an economical straight-pull 2-plate mold or requires complex tooling actions.

### 2. Silhouette Parting Line Extraction
- **Parting Boundary Detection**:
  - Identifies silhouette horizon edges where adjacent surface normals cross the draw vector: $(\mathbf{n}_1 \cdot \mathbf{d}_{pull}) \cdot (\mathbf{n}_2 \cdot \mathbf{d}_{pull}) \le 0$.
- **Continuous 3D Loop Chaining**:
  - Automatically stitches silhouette edges into closed 3D parting loops and calculates total parting perimeter length for mold sealing face machining.

### 3. Core & Cavity Mold Block Generation
- **A-Side Cavity & B-Side Core Splitting**:
  - Automatically generates upper Cavity Plate and lower Core Plate mold blocks based on the part geometry and customizable mold base margins.
- **Thermoplastic Volumetric Thermal Shrinkage Compensation**:
  - Scales tooling cavities larger to guarantee exact nominal part dimensions after cooling and volumetric contraction:
    - ABS: $+0.6\%$
    - Polypropylene (PP): $+1.8\%$
    - Polycarbonate (PC): $+0.7\%$
    - Nylon 66 (PA66): $+1.5\%$
    - High-Density Polyethylene (HDPE): $+2.0\%$
    - Acetal (POM): $+2.0\%$
    - Custom shrinkage rate support
- **Ejection Stroke Separation**:
  - Interactive parting stroke slider separating Cavity and Core blocks along the draw axis for internal inspection of mold shutoffs and core pins.

## 30. Implicit Distance Fields & Dual Contouring (SDF Modeling Kernel)

Accessed via the **SDF** tab in the Inspector panel or the Command Palette (`F3`):

### 1. Mathematical Implicit Primitives
- **Zero-Tessellation Analytic Fields**:
  - Evaluates exact mathematical distance functions $f(\mathbf{p}) \le 0$ without polygon approximation or discrete vertex limitations.
  - Supported primitives:
    - **Sphere**: Defined by radius $r$, evaluating $\|\mathbf{p}\| - r$.
    - **Box**: Defined by half-extents $(h_x, h_y, h_z)$ with exact interior and exterior signed Euclidean distances.
    - **Cylinder**: Defined by radius $r$ and half-height $h$.
    - **Torus**: Defined by major radius $R$ and minor tube radius $r$.
    - **Capsule**: Continuous segment between points $A$ and $B$ swept with radius $r$.
    - **Plane**: Infinite planar half-space defined by normal $\mathbf{n}$ and signed offset.

### 2. Failure-Proof Smooth $C^1$ CSG Booleans
- **Polynomial $C^1$ Smooth Blending**:
  - Continuous minimum and maximum blending functions with adjustable smoothing parameter $k$:
    $$h = \operatorname{clamp}\left(0.5 + 0.5 \frac{d_2 - d_1}{k}, 0.0, 1.0\right)$$
    $$\operatorname{smin}(d_1, d_2, k) = (1 - h) d_2 + h d_1 - k h (1 - h)$$
- **Supported Operations**:
  - **Smooth Union (Fillet)**: Seamlessly merges two solids with tangent organic filleting.
  - **Smooth Difference**: Carves cavities and subtracts features with smooth blended bevels.
  - **Smooth Intersection**: Produces smooth intersecting volumes without sharp creases.
  - **Exact Boolean Operations**: Classical non-smoothed union ($\min$), difference ($\max(d_1, -d_2)$), and intersection ($\max(d_1, d_2)$).
- **Domain Warping**:
  - Continuous affine transformations, twisting along axes, spatial bending, elongation, and uniform solid shelling offsets.

### 3. Adaptive Dual Contouring (QEF Solver)
- **Sharp-Feature-Preserving Mesh Extraction**:
  - Based on the seminal Dual Contouring algorithm (Ju et al. 2002).
  - Collects Hermite intersection data $(\mathbf{p}_i, \mathbf{n}_i)$ along all grid cell edges crossing the zero isosurface.
  - Solves the Quadric Error Function (QEF) minimizing:
    $$E(\mathbf{x}) = \sum_i (\mathbf{n}_i \cdot (\mathbf{x} - \mathbf{p}_i))^2$$
    via regularized normal equations $(\mathbf{A}^T \mathbf{A} + \lambda \mathbf{I}) \mathbf{x} = \mathbf{A}^T \mathbf{b} + \lambda \bar{\mathbf{p}}$, automatically reconstructing crisp sharp edges, corners, and flat planes.
- **Configurable Extraction Resolution**:
  - Real-time grid resolution slider from $8^3$ to $64^3$ grid divisions.
  - Emits watertight, 2-manifold polygonal meshes ready for rendering, path tracing, and export.

## 31. Corner-Table Topology & High-Density Sculpting Kernel

Accessed via the **Clay** tab in the Inspector panel or the Command Palette (`F3`):

### 1. Pointerless Flat-Array Architecture (Szymczak & Rossignac)
- **Compact Memory Footprint**:
  - Replaces traditional half-edge pointer/index networks with three contiguous arrays:
    - **$V$ Array**: Integer mapping corner $c \to \text{vertex index } v$. (Triangle $t$ consists of corners $3t, 3t+1, 3t+2$).
    - **$O$ Array**: Opposite corner index $c \to \text{opposite corner } c'$ across the shared edge ($-1$ for boundary).
    - **$G$ Array**: Contiguous 3D coordinate vector positions.
  - Memory consumption is only **24 bytes per triangle for topology** (compared to 96+ bytes in standard Half-Edge representations, delivering a 75% memory footprint reduction).
  - Maximizes CPU cache locality (L1/L2 data cache prefetching) during multi-million triangle brush sweeps.

### 2. $O(1)$ Corner Navigation & Adjacency
- **Traversal Operators**:
  - Next corner: $n(c) = 3(c/3) + (c + 1) \bmod 3$
  - Previous corner: $p(c) = 3(c/3) + (c + 2) \bmod 3$
  - Opposite corner: $o(c) = O[c]$
  - Clockwise swing around vertex: $s_{cw}(c) = p(o(p(c)))$
  - Counter-clockwise swing around vertex: $s_{ccw}(c) = n(o(n(c)))$

### 3. Dynamic Topology (DynTopo) & Digital Clay Brushes
- **Local Subdivision & Decimation**:
  - Edge split: subdivides the edge opposite to corner $c$, inserting a new midpoint vertex and updating incident triangles in $O(1)$ time without global array reallocations.
  - Edge flip: performs Delaunay edge swapping between adjacent triangle pairs.
  - Spherical brush refinement: automatically subdivides edges longer than the target detail size as the brush glides across the surface.
- **Deformation Brushes**:
  - **Clay Strips**: Adds layered material with a planar offset strip.
  - **Surface Draw**: Displaces along the brush normal.
  - **Inflate / Bulge**: Displaces along local vertex surface normals.
  - **Laplacian Smooth**: Smooths out surface noise while preserving general silhouette.
  - **Planar Flatten**: Projects vertices onto the average contact plane.
  - **Crease Pinch**: Gathers vertices inward toward the brush center.
- **Uniform Refinement**:
  - Global one-click surface refinement subdividing all edges exceeding a user-defined threshold.

## 32. 3D Gaussian Splatting & Viewport Radiance Field Rasterizer

Accessed via the **Splat** tab in the Inspector panel or the Command Palette (`F3 > 3D Gaussian Splats`):

### 1. Unified Depth-Buffer Radiance Rasterization
- **CAD & Polygonal Occlusion**:
  - The Gaussian Splat rasterization pass executes directly in the WGPU viewport pipeline with depth testing against the active depth buffer (`depth_compare: LessEqual`, `depth_write_enabled: false`).
  - Opaque CAD B-Rep solids, analytic NURBS patches, and polygonal BMesh geometry naturally and crisply occlude splats located behind them, while splats in front blend with smooth radiance accumulation.
- **Elliptical Weighted Average (EWA) Projective Math**:
  - The vertex shader evaluates the 2D projective Jacobian matrix $\mathbf{J}$ to transform 3D covariance ellipsoids $\mathbf{\Sigma}_{3D} = \mathbf{R} \mathbf{S} \mathbf{S}^T \mathbf{R}^T$ into 2D screen covariance $\mathbf{V}_{2D} = \mathbf{J} \mathbf{\Sigma}_{3D} \mathbf{J}^T + 0.3 \mathbf{I}$.
  - Computes exact inverse matrix conic coefficients $(A, B, C)$ and expands billboard bounding quads by $3\sigma$ in screen space.
- **Fragment Exponential Falloff**:
  - Fragment shader computes the quadratic Mahalanobis distance $P = \frac{1}{2}(A \Delta x^2 + C \Delta y^2) + B \Delta x \Delta y$.
  - Fragments with $P > 4.5$ or alpha $< 1/255$ are discarded.
  - Passes accumulated color and alpha to hardware blending with `SrcAlpha` and `OneMinusSrcAlpha`.

### 2. Dynamic Depth Sorting
- Real-time parallel camera depth sorting ($d = (\mathbf{p} - \mathbf{E}) \cdot \mathbf{v}$) orders splats back-to-front relative to camera eye distance on every frame, eliminating alpha sorting popping.

### 3. Mesh-to-Splat Radiance Synthesis & PLY Interop
- **1-Click Mesh Synthesis**:
  - Converts active CAD or polygon meshes into 3D Gaussian Splat clouds with anisotropic ellipsoids oriented along local surface normals.
- **3DGS PLY Support**:
  - Imports and exports standard ASCII and binary 3D Gaussian Splatting `.ply` point cloud files with full position, color, opacity, scale, and quaternion orientation preservation.

## 33. GPU-Driven Meshlet Cluster Pipeline & Virtualized Geometry

Accessed via the **Meshlet** tab in the Inspector panel or the Command Palette (`F3 > Meshlets`):

### 1. Meshlet Cluster Partitioning (Nanite-Style Virtualized Geometry)
- **Topological Partitioning**:
  - Meshes are partitioned into bounded spatial clusters (`Meshlet`) conforming to hardware mesh shading constraints (typically up to 64 unique vertices and 128 micro-triangles).
  - Packed 8-bit local micro-indices `[u8; 3]` reference the unique cluster vertex array, significantly reducing memory footprint and maximizing GPU L1/L2 post-transform vertex cache reuse.
- **Bounding Volume Hierarchy**:
  - **Bounding Sphere**: Centroid $\mathbf{c} \in \mathbb{R}^3$ and radius $r \in \mathbb{R}$ used for $O(1)$ sphere-frustum intersection tests.
  - **Cluster Normal Cone**: Axis unit vector $\mathbf{n} \in \mathbb{R}^3$ and cosine cutoff $\cos(\theta) \in [-1, 1]$ enclosing all triangle normals within the cluster.

### 2. High-Performance Cluster Culling
- **Frustum Culling**:
  - Evaluates bounding spheres against the 6 normalized viewing frustum clipping planes (Gribb & Hartmann algorithm). Clusters outside the camera field of view are culled before rasterization.
- **Cluster Normal Cone Backface Culling**:
  - Tests whether the entire cluster faces away from the camera:
    $$\frac{\mathbf{c} - \mathbf{E}}{\|\mathbf{c} - \mathbf{E}\|} \cdot \mathbf{n} \ge \sqrt{1 - \cos^2(\theta)}$$
  - If satisfied, every triangle in the cluster is back-facing, completely eliminating overdraw and fragment rasterization for back-facing surfaces.

### 3. Nanite False-Color Cluster Visualization
- Color-codes each meshlet with a deterministic golden-ratio false-color hue ($h = \text{fract}(\text{cluster\_id} \times 0.61803398875)$).
- Allows technical directors and artists to visually audit cluster uniformity, boundary distribution, and culling performance in real time.

### 4. Hierarchical Meshlet DAG & Continuous Level-of-Detail (Nanite Stage 2)
- **Multi-Level Cluster Hierarchy (`MeshletDagBuilder`)**:
  - Automatically groups adjacent clusters at level $L$ into small meta-groups (2 to 4 clusters per group).
  - Simplifies the internal triangles of each group by ~50% while strictly locking external group boundary vertices, guaranteeing that neighboring groups fit together with zero seams or T-junction cracks.
  - Measures the geometric Hausdorff simplification error $\epsilon$ of each reduction step and propagates cumulative errors up the DAG to parent nodes.
  - Generates multi-level hierarchies (up to 8 levels deep) terminating at coarse root clusters.
- **Projective Screen-Space Error & Dynamic DAG Cut Traversal (`MeshletDagCutEvaluator`)**:
  - For each cluster $c$ at distance $d_c$ with bounding radius $r_c$, evaluates screen-space error in pixels:
    $$\rho(c) = \frac{\epsilon_c \cdot h_{\text{viewport}}}{2 \cdot \max(d_c - r_c, 0.001) \cdot \tan(\text{fov} / 2)}$$
  - Selects clusters satisfying $\rho(\text{parent}) > \tau_{\text{target}}$ and $\rho(\text{node}) \le \tau_{\text{target}}$, where $\tau_{\text{target}}$ is the user-configured screen error tolerance (default: 1.0 px).
  - Seamlessly streams higher detail to nearby geometry and coarsened clusters to distant geometry, achieving massive geometric throughput improvements (>85% triangle reduction on distant meshes).
- **Hierarchical LOD Level Color Tinting**:
  - Press `Alt+M D` or select **LOD Level** in the Meshlet Inspector to color-code clusters by their active DAG hierarchy depth:
    - **Level 0 (Full Base Mesh)**: Cyan/Blue
    - **Level 1 (50% Decimated)**: Green
    - **Level 2 (75% Decimated)**: Yellow
    - **Level 3 (87.5% Decimated)**: Orange
    - **Level 4+ (Root Clusters)**: Magenta

## 34. Volumetric Polyhedral Cell Mesh (Half-Face) & 3D Voronoi Solid Fracture

Accessed via the **Fracture** tab in the Inspector panel or the Command Palette (`F3 > Fracture`):

### 1. Volumetric Half-Face Kernel (`HalfFaceMesh`)
- **Topological 3D Cell Representation**:
  - Represents arbitrary 3D volumetric polyhedral meshes (tetrahedral, hexahedral, and arbitrary Voronoi cells) extending surface boundary representations into true 3D spatial volumes.
  - Strongly typed handle arenas: `CellHandle`, `HalfFaceHandle`, `FaceHandle`, `HalfEdgeHandle`, and `VertexHandle` allow constant-time $O(1)$ topological traversals.
  - Paired Half-Faces: Internal faces between adjoining cells are split into two directed opposite half-faces ($2f$ and $2f+1$). External boundary half-faces have no cell neighbor (`None`), forming the outer skin.
- **Volumetric Primitives & Hexahedral Grids**:
  - `HalfFaceBuilder` provides procedural volumetric construction for single tetrahedra, single hexahedral bricks, and multi-cell connected hexahedral blocks.
- **Boundary Surface Extraction (`VolumetricBoundaryExtractor`)**:
  - Extracts clean 2-manifold surface boundary meshes (`BMesh`) from any volumetric cell mesh by filtering isolated boundary half-faces.
  - Automatically isolates each cell into an independent closed polygonal solid for physical simulation or visual rendering.

### 2. 3D Voronoi Solid Fracture Engine (`VoronoiFractureEngine`)
- **Bisector Plane Half-Space Clipping**:
  - Computes 3D Voronoi cellular decompositions by iteratively clipping volumetric cells against pairwise perpendicular bisector planes between seed points:
    $$\mathbf{n}_{ij} = \frac{\mathbf{s}_j - \mathbf{s}_i}{\|\mathbf{s}_j - \mathbf{s}_i\|}, \quad \mathbf{m}_{ij} = \frac{\mathbf{s}_i + \mathbf{s}_j}{2}$$
- **Seed Distribution Modes**:
  - **Uniform Random**: Disperses seeds evenly throughout the solid's oriented bounding box with configurable pseudo-random seed generation.
  - **Poisson Disk**: Enforces minimum Euclidean clearance distance between adjacent seeds, producing uniform, high-fidelity structural masonry and concrete fragments.
  - **Impact Center**: Biases seed sampling heavily toward a designated focal point $\mathbf{p}_{\text{impact}}$ (e.g. projectile or collision point), creating micro-shards at the epicenter and progressively larger slabs toward the exterior.
- **Interactive Explosion Distance**:
  - Displaces disconnected shards outward along the vector from the object's center of mass to each shard's centroid:
    $$\mathbf{p}' = \mathbf{p} + \hat{\mathbf{v}} \cdot d$$
  - Real-time displacement slider (0.0 to 2.0 units) allows previewing internal shard topology and physical fracture dynamics.

### 3. Structure-of-Arrays Indexed Face Set (`IndexedFaceSet`)
- **High-Throughput Flat Storage**:
  - Stores geometry as flat contiguous SoA arrays (`vertices`, `indices`, `face_offsets`, `normals`, `uvs`) optimized for memory bandwidth, fast Vulkan/WGPU buffer uploads, and serialization.
- **Lazy On-Demand Adjacency Cache (`IfsAdjacencyCache`)**:
  - Computes directed half-edge indices, vertex-to-face adjacency maps, and face-to-face neighbors on demand, avoiding the persistent memory footprint of pointer-based half-edge structures during passive rendering or modifier passes.

## 35. Weiler Non-Manifold Radial-Edge & Baumgart Winged-Edge Kernel

Accessed via the **Radial** tab in the Inspector panel or the Command Palette (`F3 > Radial` or `Alt+R E`):

### 1. Kevin Weiler's Radial-Edge Kernel (`RadialEdgeMesh`)
- **Generalization Beyond Manifold Topology**:
  - Classic Half-Edge (DCEL) structures enforce a strict 2-manifold restriction where an edge can only be shared by at most two twin half-edges.
  - The `RadialEdgeMesh` implements Kevin Weiler's 1986 Radial-Edge topological structure, replacing the twin pointer with a circular doubly linked list of directed edge-uses (`radial_next` and `radial_prev`).
  - Allows an arbitrary number of faces ($N \ge 0$) to meet at any edge without kernel panic or topological corruption:
    - **Wire Edges ($N = 0$)**: Freeform 1D curve and antenna elements with zero incident faces.
    - **Open Boundaries ($N = 1$)**: Exterior sheet edges.
    - **Manifold Surfaces ($N = 2$)**: Standard two-faced interior edges.
    - **Non-Manifold Junctions ($N \ge 3$)**: T-junctions, internal partition fins, and multi-sheet book bindings.
- **Topological Auditing (`audit_topology`)**:
  - Diagnoses whether an active mesh is strictly 2-manifold or contains non-manifold junctions or isolated wire edges.
- **Automatic Manifold Shell Decomposition (`split_to_manifold_shells`)**:
  - Unzips non-manifold junction edges and duplicates shared vertices, cleanly splitting complex non-manifold geometries into independent 2-manifold `Mesh` shells ready for Boolean operations or 3D printing.

### 2. Baumgart's Classic Winged-Edge Structure (`WingedEdgeMesh`)
- **Historical Foundation of Boundary Representation (1975)**:
  - Bruce Baumgart's pioneering 1975 winged-edge topology stores all topological relations directly within the undirected edge records.
  - Each winged-edge stores its two endpoint vertices (`v_start`, `v_end`), two incident faces (`f_left`, `f_right`), and four predecessor/successor edges (`e_pred_left`, `e_succ_left`, `e_pred_right`, `e_succ_right`).
  - Provides constant-time $O(1)$ clockwise and counter-clockwise navigation around face boundaries and vertex fans.
  - Full bidirectional conversion between `Mesh` and `WingedEdgeMesh`.

## 36. OpenVDB Sparse Volumetric Grid Modeling, NanoVDB GPU Layout & Level Set CSG

Accessed via the **OpenVDB** tab in the Inspector panel or the Command Palette (`F3 > OpenVDB`, `Alt+V B`, or `Shift+Alt+V`):

### 1. OpenVDB Hierarchical Sparse Voxel Trees (`VdbGrid`)
- **Sparse 8×8×8 Leaf Brick Storage**:
  - Implements the OpenVDB dynamic tree memory model where volume space is partitioned into 8×8×8 leaf bricks ($512$ voxels per brick).
  - Memory is allocated strictly for active voxels and narrow-band boundary layers, achieving infinite theoretical coordinate bounds ($[-2^{31}, 2^{31}-1]$) while maintaining minimal RAM consumption.
- **Continuous Trilinear Sampling & Analytical Gradient**:
  - `sample_trilinear`: Computes continuous $C^0$ distance values anywhere in $\mathbb{R}^3$ via trilinear interpolation between adjacent voxel nodes.
  - `compute_gradient`: Evaluates accurate analytical surface normal vectors $\mathbf{n} = \frac{\nabla \phi}{\|\nabla \phi\|}$ using central difference stencils on the signed distance field.
- **Analytical Distance Field Generators**:
  - Procedural generation of primitive signed distance fields: spheres, boxes, tori, and cylinders with exact signed Euclidean distance metrics.

### 2. Narrow-Band Level Set Voxelization & Isosurface Extraction
- **Mesh-to-Level Set Voxelization (`mesh_to_level_set`)**:
  - Converts arbitrary, self-intersecting, or non-manifold polygon meshes into watertight signed distance field narrow bands ($-\gamma \le \phi \le +\gamma$).
  - High-precision point-to-triangle projection ensures exact distance computation inside the boundary band, with deep interior voxels clamped to $-\gamma$ and exterior space set to $+\gamma$.
- **Smooth Marching Cubes Polygonization (`extract_isosurface`)**:
  - Extracts the zero-crossing isosurface ($\phi = 0$) into a clean polygonal `Mesh`.
  - Linear edge interpolation guarantees smooth, artifact-free boundary recovery, and vertex normals are sampled directly from the field's continuous spatial gradient $\nabla \phi$.

### 3. Volumetric Level Set CSG & Morphological Filtering
- **Fail-Safe Volumetric Booleans (`vdb_csg_boolean`)**:
  - Completely sidesteps boundary-representation topological failure cases (coplanar faces, grazing intersections, and non-manifold edges) by operating purely in distance space:
    - **Union**: $\phi_{A \cup B}(\mathbf{x}) = \min(\phi_A(\mathbf{x}), \phi_B(\mathbf{x}))$
    - **Intersection**: $\phi_{A \cap B}(\mathbf{x}) = \max(\phi_A(\mathbf{x}), \phi_B(\mathbf{x}))$
    - **Difference**: $\phi_{A \setminus B}(\mathbf{x}) = \max(\phi_A(\mathbf{x}), -\phi_B(\mathbf{x}))$
    - **Polynomial Smooth Union**: $\text{smin}(\phi_A, \phi_B, k) = h \cdot \min(\phi_A, \phi_B) + (1-h) \cdot \max(\phi_A, \phi_B) - k \cdot h \cdot (1-h)$ providing smooth organic filleted blending between intersecting solids.
- **Morphological Surface Filters**:
  - **Dilation (`vdb_dilate`)**: Uniform surface expansion by subtracting offset $r$ from the distance field.
  - **Erosion (`vdb_erode`)**: Uniform surface retraction by adding offset $r$ to the distance field.
  - **Spatial Laplacian Smoothing (`vdb_smooth_filter`)**: 6-neighbor spatial diffusion operator that attenuates high-frequency voxel stepping artifacts and sharp creases.

### 4. Ken Museth's NanoVDB GPU Contiguous Buffer Layout (`NanoGridBuffer`)
- **Zero-Copy GPU Buffer Layout**:
  - Implements the `.nvdb` linear memory specification: a contiguous 32-byte aligned byte buffer containing a self-contained header, metadata, and packed voxel bricks.
  - Eliminates pointer chasing, enabling direct memory copies to GPU uniform and storage buffers for real-time compute shader ray marching and isosurface evaluation.
- **Binary Search Index Space Sampling**:
  - Voxel lookups in `.nvdb` buffers execute via $O(\log N)$ binary search across packed brick coordinate arrays.
- **Standardized Serialization**:
  - Full binary export and import via `to_bytes` and `from_bytes` matching Ken Museth's NanoVDB standard format.

## 37. Discrete Differential Geometry (DDG), Cotangent-Laplacian & Keenan Crane Geodesic Heat Method

Accessed via the **DDG** tab in the Inspector panel or the Command Palette (`F3 > Differential`, `Alt+D G`, or `Shift+Alt+D`):

### 1. Discrete Cotangent-Laplacian Operator & Lumped Mass Matrix
- **Cotangent Angle Weight Formulation**:
  - Implements the standard discrete Laplace-Beltrami operator $L$ on triangle meshes:
    $$w_{ij} = \frac{1}{2}(\cot \alpha_{ij} + \cot \beta_{ij})$$
  - Handles boundary edges with single-sided incident angles and clamps weights to non-negative values to prevent non-physical negative heat flow on obtuse triangles.
- **Positive-Definite Lumped Mass Matrix ($M$)**:
  - Computes diagonal barycentric dual-cell masses:
    $$M_i = \frac{1}{3} \sum_{f \in \text{star}(i)} \text{Area}(f)$$
  - Unconditionally positive and diagonal, enabling preconditioning for iterative solvers.
- **Jacobi-Preconditioned Conjugate Gradient (PCG)**:
  - Custom pure-safe Rust sparse symmetric matrix solver (`SparseSymMatrix`) solving $A \mathbf{x} = \mathbf{b}$ in linear $O(N)$ time per iteration without external BLAS/LAPACK C dependencies.

### 2. Keenan Crane's Geodesic Heat Method (`GeodesicHeatSolver`)
- **Exact Curved-Surface Geodesic Distances**:
  - Implements Crane, Weischedel, and Wardetzky's 2013 Heat Method for geodesic distance evaluation:
    1. **Heat Diffusion**: Solves $(M - t L) \mathbf{u} = \boldsymbol{\delta}_s$ with diffusion time $t = m \cdot h^2$ where $h$ is average edge length.
    2. **Vector Field Normalization**: Evaluates the temperature gradient on each face:
       $$\nabla u = \frac{1}{2 A} \mathbf{n} \times [ u_0 \mathbf{e}_{12} + u_1 \mathbf{e}_{20} + u_2 \mathbf{e}_{01} ]$$
       and normalizes $\mathbf{X} = -\frac{\nabla u}{\|\nabla u\|}$.
    3. **Poisson Reconstruction**: Solves $-L \phi = \nabla \cdot \mathbf{X}$ with pinned source Dirichlet constraints to recover the exact surface distance $\phi(\mathbf{x}) \ge 0$.
- **Geodesic Isoline Contour Extraction**:
  - `extract_isolines`: Slices the distance field $\phi$ at equidistant intervals into 3D line segment polylines for visualization and contour-guided modeling.

### 3. Harmonic Field Parameterization & Mean Curvature Flow
- **Dirichlet Harmonic Scalar Fields (`HarmonicFieldSolver`)**:
  - Solves $\Delta \phi = 0$ between boundary sets A and B with Dirichlet boundary constraints $\phi(A) = 0, \phi(B) = 1$.
  - Essential foundation for smooth organic surface parameterization and v2.0 skeletal bone weight skinning.
- **Mean Curvature Flow Surface Smoothing (`MeanCurvatureFlow`)**:
  - Displaces vertices along discrete mean curvature normal vectors:
    $$H \mathbf{n}_i = \frac{1}{2 M_i} \sum_{j \in N(i)} w_{ij} (\mathbf{p}_i - \mathbf{p}_j)$$
  - Attenuates high-frequency surface noise while preserving bounding volume and centroid variance.

## 38. Universal Multi-Kernel Geometry Bridge & Cross-Representation Matrix (v1.x Modeler LTS Grand Finale)

Accessed via the **Bridge** tab in the Inspector panel or the Command Palette (`F3 > Bridge` or `Alt+U B`):

### 1. Multi-Kernel Continuum & Paradigm Architecture
Plumb 3D provides a unified, zero-compromise multi-kernel continuum spanning all 7 primary 3D geometric modeling paradigms:
1. **BMesh (Generational Half-Edge)**: The studio standard 2-manifold topological core supporting Euler operators, edge loops, and subdivision surfaces.
2. **Corner-Table (DynTopo Clay)**: Szymczak & Rossignac pointerless flat arrays ($V$ and $O$, 24 bytes/triangle) optimized for multi-million dynamic topology sculpting without pointer overhead.
3. **Weiler Radial-Edge**: Kevin Weiler's generalized boundary representation for non-manifold junctions, multi-face shared edges, and wire curves.
4. **Baumgart Winged-Edge**: Bruce Baumgart's classic 1975 edge-centric navigation structure.
5. **Half-Face (Polyhedral Cells)**: Volumetric polyhedral cell mesh engine supporting 3D Voronoi fracture and cellular tessellations.
6. **OpenVDB / NanoVDB (Level Set SDF)**: Hierarchical $8 \times 8 \times 8$ leaf brick sparse voxel grids and Ken Museth's 32-byte aligned contiguous `.nvdb` GPU memory buffers.
7. **Meshlet DAG (Nanite-Style LOD)**: GPU-driven hierarchical cluster DAG supporting continuous level-of-detail transitions with normal cone bounding.
8. **Trimmed Analytical NURBS Patches**: Bicubic Bézier / B-spline surface patches with boundary trimming curves for exact CAD interchange.

### 2. Bidirectional Cross-Conversion Matrix
- **Lossless & Adaptive Conversion Pipelines**:
  - `UniversalGeometryBridge::convert_and_audit`: Converts an active geometry container from any source representation into any target representation in one click.
  - High-precision dual contouring mesh extraction from OpenVDB / NanoVDB level sets with trilinear gradient normals.
  - Cluster vertex tracking in Meshlet DAGs enabling exact polygonal boundary reconstruction.
  - Adaptive patch tessellation for analytical NURBS surfaces into watertight quadrilateral/triangle meshes.
- **Full Transactional Command**:
  - `ConvertRepresentationCommand` records undo/redo states so geometry representations can be swapped back and forth reversibly without loss of scene hierarchy or transform history.

### 3. Topological Invariant Certification & Auditing
- **Euler Characteristic & Manifold Verification**:
  - Computes $\chi = V - E + F$ and certifies 2-manifold status ($2 - 2g$) after conversion.
- **Topological Fidelity Score**:
  - Measures boundary shape and volume preservation $\in [0.0, 1.0]$.
- **Cross-Kernel Memory Telemetry**:
  - Compares exact memory footprints across representations and displays live reduction percentages.









