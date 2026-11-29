# Plumb 3D Keyboard Shortcuts & Viewport Gestures

This document provides a comprehensive index of all default keyboard shortcuts, mouse gestures, and interactive modals in Plumb 3D.

---

## 1. Viewport Camera Navigation

| Shortcut | Action | Description |
| :--- | :--- | :--- |
| `Alt + Left Mouse` | **Orbit** | Tumble / orbit the camera around the active orbit center. |
| `Middle Mouse (MMB)` | **Orbit** | One-button camera orbit around selection or origin. |
| `Alt + Middle Mouse` | **Pan** | Pan camera laterally in the screen view plane. |
| `Shift + Middle Mouse` | **Pan** | Alternative camera panning gesture. |
| `Mouse Scroll Wheel` | **Zoom** | Smoothly zoom camera closer to or further from target. |
| `F` | **Frame Selected** | Focus camera view directly onto selected object or sub-elements. |
| `Numpad Decimal (.)` | **Frame Selected** | Focus camera onto active selection. |
| `Numpad 1` | **Front View** | Snap camera to front orthographic view ($+Y$ looking forward). |
| `Numpad 3` | **Right View** | Snap camera to right orthographic view ($+X$). |
| `Numpad 7` | **Top View** | Snap camera to top orthographic view ($+Z$). |
| `Numpad 5` | **Toggle Ortho** | Switch between Perspective and Orthographic projection. |
| `Numpad 0` | **Active Camera** | Switch viewport between active scene camera and free orbit. |
| `6-Axis Navigation Gizmo` | **Snap & Orbit** | Click axis bubbles in top-right HUD to snap views; drag sphere to orbit. |

---

## 2. Selection & Interaction Modes

| Shortcut | Action | Description |
| :--- | :--- | :--- |
| `Left Mouse Click` | **Select** | Pick object (in Object Mode) or sub-element (in Edit Mode). |
| `Shift + Left Mouse` | **Multi-Select** | Add or remove items from active selection set. |
| `B` | **Box Select** | Marquee drag selection box to select multiple elements. |
| `A` | **Select All** | Select all visible objects or elements in active mesh. |
| `Alt + A` | **Deselect All** | Clear all active selections. |
| `L` | **Select Linked** | Select all contiguous manifold geometry sharing vertices. |
| `Alt + L` | **Loop Select** | Select continuous topological quad edge loops. |
| `Ctrl + I` | **Invert Selection** | Invert the currently selected elements. |
| `Tab` | **Toggle Mode** | Switch between Object Mode and Edit Mode. |
| `1` | **Vertex Level** | Set mesh selection level to Vertices (Edit Mode). |
| `2` | **Edge Level** | Set mesh selection level to Edges (Edit Mode). |
| `3` | **Face Level** | Set mesh selection level to Faces (Edit Mode). |

---

## 3. Transformation & Snapping Gizmos

| Shortcut | Action | Description |
| :--- | :--- | :--- |
| `W` | **Translate Gizmo** | Activate 3D Translation Gizmo (Move mode). |
| `E` | **Rotate Gizmo** | Activate 3D Rotation Gizmo (Rotate mode). |
| `R` | **Scale Gizmo** | Activate 3D Scaling Gizmo (Scale mode). |
| `,` (Comma) | **Cycle Orientation** | Toggle between Global, Local, Normal, and View coordinates. |
| `V` | **Toggle Snapping** | Toggle precision vertex and grid magnetic snapping. |
| `Alt + W` | **Align Workplane** | Align CAD construction workplane directly to active face. |
| `Alt + X` | **Symmetrize Workplane**| Symmetrize active geometry across the CAD workplane. |
| `Alt + A` | **Align Dialog** | Open the 3ds Max / Maya style Object Alignment dialog. |

---

## 4. Interactive Modeling Modals (Edit Mode)

| Shortcut | Operator | Description & Modal Controls |
| :--- | :--- | :--- |
| `E` | **Extrude Region** | Extrudes selected faces along normal. Drag mouse for distance. `LMB`/`Enter` confirms; `Esc` cancels. |
| `Shift + E` | **Direct Push-Pull** | Face push-pull extrusion with automatic boolean union/cavity subtraction. |
| `Ctrl + B` | **Bevel** | Bevels selected edges/faces. Drag mouse for width. **Scroll Wheel** adds/removes segments. |
| `Shift + Ctrl + B` | **Bevel Vertex** | Bevels selected vertices into polygonal facets. |
| `I` | **Inset Faces** | Insets faces inward. Drag for inset depth. Press `I` to toggle Region/Individual. |
| `Ctrl + R` | **Loop Cut** | Hover over quad to preview cut line. Click `LMB`, drag to slide, click `LMB` to finalize. |
| `K` | **Knife Tool** | Interactive bisect tool. Snaps to edges/vertices. Click `LMB` to place cut points; `Enter` commits. |
| `C` | **Direct Cutter** | Interactive Box, Circle, Ngon, and Radial Compound cutting tools with live ghost mesh preview. |
| `K` / `Shift + K` | **Kitbash Hardware** | Drop industrial bolts, screws, vents, and latches with surface normal alignment. |
| `P` | **Bézier Curve Pen** | Click to place 3D anchor points; drag for tangent handles. `C` closes curve; `Enter` commits. |
| `Shift + E` | **Edge Crease** | Adjust semi-sharp crease weight (0.0 to 1.0) for Catmull-Clark subdivision. |
| `Shift + V` | **Vertex Crease** | Adjust vertex corner sharpness for Catmull-Clark subdivision. |
| `J` | **Connect Vertices** | Split a face by connecting two non-adjacent vertices with a new edge. |
| `V` | **Rip Vertices** | Detach vertices and duplicate topology along cursor direction. |
| `Alt + M` | **Merge Vertices** | Merge selected vertices at center. |
| `Delete` / `X` | **Delete** | Delete selected vertices, edges, or faces with topological healing. |

---

## 5. General, Studio Windows & Dialogs

| Shortcut | Action | Description |
| :--- | :--- | :--- |
| `F1` | **User Manual** | Open the in-software interactive documentation, tutorials & shortcuts reference. |
| `F2` | **Welcome Hub** | Open Welcome & Quick-Start Hub with project templates and tutorials. |
| `F3` / `Ctrl + K` | **Command Palette** | Omnipresent fuzzy search across all modeling tools, modifiers, and actions. |
| `F12` | **Render Image** | Launch the production Monte Carlo path tracer window. |
| `Right Click (RMB)`| **Context Menu** | Context-sensitive floating menu adapting to active mode and selection. |
| `Ctrl + Z` | **Undo** | Undo the previous modeling, modifier, or scene operation. |
| `Ctrl + Y` | **Redo** | Redo the previously undone operation. |
| `Ctrl + S` | **Save Project** | Save scene to native `.plmb` binary container format. |
| `Ctrl + O` | **Open Project** | Open an existing `.plmb` project archive. |

---

## 6. CAD Precision, 2D Sketcher & Engineering

| Shortcut | Action | Description |
| :--- | :--- | :--- |
| `Space` / `Tab (Hold)` | **8-Directional Radial Pie Menu** | Instant gestural radial pie menu: East (Extrude), West (Inset), North (Bevel), South (Knife), NE (Push-Pull), NW (Loop Cut), SE (Sub-elements), SW (Workplane). |
| `Shift + Space` | **2D CAD Sketcher Mode** | Toggle 2D parametric constraint sketcher on the active 3D construction workplane. |
| `L` *(Sketcher)* | **Draft Line** | Place parametric 2D line segments with endpoint snapping. |
| `R` *(Sketcher)* | **Draft Rectangle** | Place 2D parametric rectangle from corner to corner. |
| `C` *(Sketcher)* | **Draft Circle** | Place 2D parametric circle with radius constraint. |
| `A` *(Sketcher)* | **Draft Arc** | Place 3-point tangent constraint arc. |
| `D` *(Sketcher)* | **Dimension Callout** | Add horizontal, vertical, or aligned linear dimension constraint. |
| `Alt + W` | **Align Workplane** | Align 3D construction workplane to active face or selection normal. |
| `Alt + X` | **Symmetrize Workplane**| Symmetrize active geometry across the CAD workplane. |
| `Inspector > Assembly` | **CAD Assemblies** | Multi-body kinematic mates (Revolute, Prismatic, Concentric), SAT 3D clash detection, exploded views. |
| `Inspector > Drafting` | **Technical 2D Drawings** | ANSI/ISO 2D multi-view drawing sheets, vector Hidden Line Removal (HLR), ASME Y14.5 GD&T, DXF & SVG export. |
| `Inspector > Sheet Metal` | **Sheet Metal & CNC** | DIN 6935 K-factor bend physics, parametric flanges, 1-click CNC flat pattern unfolding (`OUTER_CUT`, `BEND_UP`, `BEND_DOWN`). |
| `Inspector > Mechanical` | **Mechanical Library** | Parametric ISO/ANSI Fasteners (M2-M30), Involute Gears (Spur/Helical/Bevel), and Roller Chain Sprockets. |
| `Inspector > FEA` | **FEA Simulation** | Linear elasticity, Von Mises stress recovery, Factor of Safety (FoS), and displacement overlay. |
| `Inspector > CAM` | **CAM & CNC Toolpaths**| 3-axis CNC toolpaths (Facing, Adaptive Roughing, 3D Surfacing, Peck Drilling) & RS-274 G-Code export. |
| `Inspector > Variables` | **Design Tables & Formulas** | Dimension expression parser, unit conversions, variable dependencies, and CSV configuration tables. |
| `Inspector > Generative` | **Generative Design & SIMP** | Topology optimization, compliance minimization, volume fraction constraint, organic mesh reconstruction. |
| `Inspector > Audit` | **CAD Solid Certification** | 2-Manifold watertightness verification, exact mass properties & inertia tensors, Grübler-Kutzbach mobility. |
| `Inspector > Mold` | **Mold & Die Tooling** | Draft angle heatmaps, silhouette parting lines, shrinkage compensation, and Core/Cavity mold splitting. |
| `Inspector > SDF` | **SDF Implicit Modeling** | Continuous distance primitives, smooth $C^1$ CSG booleans, and Adaptive Dual Contouring (QEF). |
| `Inspector > Clay` | **Corner-Table DynTopo** | Flat-array digital clay sculpting, $O(1)$ edge splitting, and 75% memory footprint reduction for dense meshes. |
| `Inspector > Splat` | **3D Gaussian Radiance** | Real-time viewport radiance rasterizer, depth occlusion against CAD solids, dynamic depth sorting. |
| `Inspector > Meshlet` | **Meshlet Clusters & DAG** | GPU-driven meshlet clustering (64v/128t), bounding sphere frustum culling, normal cone backface culling, hierarchical DAG continuous LOD. |
| `Ctrl + Alt + M` | **Build Meshlet DAG** | Build Hierarchical Meshlet DAG (Nanite-style multi-level continuous LOD) for active mesh. |
| `Alt + M D` | **Cycle Meshlet Shading** | Cycle meshlet shading mode: Standard Shaded, Cluster ID Hash, Hierarchical LOD Level Tint. |
| `Inspector > Fracture` | **Voronoi Solid Fracture** | 3D volumetric Voronoi fracturing, Uniform / Poisson / Impact Center seeds, radial shard explosion, Half-Face cell mesh. |
| `Alt + F R` | **Open Fracture Panel** | Switch to the Voronoi Fracture Inspector panel. |
| `Shift + Alt + F` | **3D Voronoi Solid Fracture** | Execute 3D Voronoi solid fracture on the active solid mesh. |
| `Inspector > Radial` | **Radial-Edge & Non-Manifold** | Weiler non-manifold radial-edge inspection, wire edge analysis, manifold shell splitting, Baumgart winged-edge. |
| `Alt + R E` | **Open Radial Inspector** | Switch to the Weiler Radial-Edge Inspector panel. |
| `Shift + Alt + R` | **Audit Non-Manifold Edges** | Run Weiler topological audit classifying manifold, boundary, non-manifold, and wire edges. |
| `Inspector > OpenVDB` | **OpenVDB Sparse Volumetrics** | Hierarchical 8x8x8 leaf brick grid, narrow-band level set CSG, smooth Booleans, morphological filters, NanoVDB (.nvdb) GPU export. |
| `Alt + V B` | **Open OpenVDB Inspector** | Switch to the OpenVDB Volumetrics Inspector panel. |
| `Shift + Alt + V` | **Level Set Remesh** | Voxelize active mesh into OpenVDB narrow-band level set and extract smooth isosurface. |
| `Inspector > DDG` | **Differential Geometry & Geodesic** | Keenan Crane Heat Method, exact surface geodesics, Cotangent-Laplacian, Mean Curvature Flow, harmonic fields. |
| `Alt + D G` | **Open DDG Inspector** | Switch to the Differential Geometry (DDG) Inspector panel. |
| `Shift + Alt + D` | **Compute Geodesic Distances** | Solve Keenan Crane Geodesic Heat Method from active selection. |
| `Inspector > Bridge` | **Universal Geometry Bridge** | Universal multi-kernel bridge, cross-representation matrix (7 paradigms), topological certification, memory telemetry. |
| `Alt + U B` | **Open Bridge Inspector** | Switch to the Universal Multi-Kernel Geometry Bridge Inspector panel. |
| `Shift + Alt + B C` | **Convert to Corner-Table** | Convert active geometry to Szymczak & Rossignac Corner-Table DynTopo representation. |
| `Shift + Alt + B V` | **Convert to OpenVDB / NanoVDB** | Convert active geometry to OpenVDB / NanoVDB Level Set Signed Distance Field. |
| `Shift + Alt + B M` | **Convert to Meshlet DAG** | Convert active geometry to Hierarchical Meshlet DAG (Nanite continuous LOD). |
| `Inspector > Diagnostics` | **Class-A Diagnostics** | Dynamic Zebra reflection striping, Gaussian & Mean curvature heatmaps, porcupine curvature combs. |
