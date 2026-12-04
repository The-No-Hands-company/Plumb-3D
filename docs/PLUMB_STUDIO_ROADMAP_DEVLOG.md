# Plumb Studio Devlog & Master Blueprint: Going All The Way

**Date:** 2026-12-04  
**Author:** The No-Hands Company  
**Status:** Living Master Architecture Roadmap (`modeler-v1.79.11` / `sculptor-v2.73.0` / `hub-v1.0.0`)

---

## Vision

Plumb 3D is evolving from a pair of focused modeling/sculpting tools into **Plumb Studio** — a complete, end-to-end 3D Digital Content Creation (DCC) & CAD suite written in pure Rust, unified around a single `.plmb` scene format, a shared `geo-kernel` / `graph-engine` / `render-pathtracer` core, and a clean multi-app launcher (**Plumb Hub**).

Instead of cramming every discipline into one cluttered mega-window, **Plumb Studio** separates workflows into **focused, purpose-built apps** that hand off assets seamlessly through **Plumb Hub**.

---

## The Complete Plumb Studio App Lineup (11 Apps)

### Shipped Apps

1. **Plumb Hub (`plumb-hub` / `plumb3d`) — *Shipped (`v1.0.0`)***
   - Project Launcher, recent `.plmb` project browser, cross-app `.plmb` handoff, and central Studio Hub.
   - **Planned Studio Backbone Additions:**
     - **Shared Asset / Material / HDRI / Brush Library** across all apps.
     - **Studio QA & Asset Validator**: Automated checks for manifold topology, unit/scale sanity, polycount & bone-count budgets, missing UVs, and texel density.
     - **Non-Destructive `.plmb` Version Snapshots**, A/B render review with viewport draw-over annotations, and **Plugin / Rhai / Python / Rust SDK**.
     - **AI-Assisted Service Layer**: Shared concept/image-to-3D blockout, seamless PBR texture synthesis/inpainting, auto-retopo/rigging hints, and neural denoising/upscaling.
     - **Headless Batch CLI**: Automated LODs, baking, `.glb`/`.step`/`.3mf` conversion, and batch rendering.

2. **Plumb Modeler (`plumb-modeler`) — *Shipped (`v1.79.11`)***
   - Polygon & SubD hard-surface modeling, bevel/inset/solidify/loop-cut/edge-slide, curves/NURBS, retopology, UV unwrapping/packing, 2D/3D parametric CAD sketcher, and `.glb` (with PBR, `COLOR_0` vertex colors, and full `JOINTS_0`/`WEIGHTS_0`/`skins` skinning), `.step`, `.iges`, `.3mf`, `.stl`, `.obj`, `.ply`, `.gltf` export.
   - **Planned Additions (Game Engine & Fabrication Prep):**
     - **Real-Time Game Engine Bridge**: Automated LOD chains, convex-hull/capsule physics colliders, lightmap UV2 generation, texel-density normalization, and **LiveLink** hot-reload directly into Three.js / Godot / Unity / Unreal.
     - **Additive Manufacturing / 3D Printing Prep**: Overhang/support generation, hollowing + drain holes, wall-thickness heatmaps, interlocking split-keys for multi-part prints, and FFF/SLA slice preview.

3. **Plumb Sculptor (`plumb-sculptor`) — *Shipped (`v2.73.0`, advancing to `v2.74.0`)***
   - Digital clay sculpting, DynTopo dynamic tessellation, multiresolution, MatCap shading, alpha stamps, sculpt layers, Polypaint, and high-poly decimation/remeshing.
   - **Planned Additions:**
     - **Spatial / XR Sculpting**: 6-DoF VR sculpting and stereo viewport inspection (`spatial_xr`).

---

### Coming Soon Apps (To Be Stubbed in Plumb Hub)

4. **Plumb CAD (`plumb-cad`) — *Coming Soon*** *(Dedicated Engineering Split / Workspace)*
   - Parametric 2D/3D constraint sketching, Design Tables, multi-body assemblies & kinematic mates, 2D orthographic drafting & GD&T, sheet metal & edge flanges, FEA structural stress simulation, mold draft/parting-line analysis, and CAM 3-axis toolpaths / G-Code.
   - **Extended Specialties:** ArchViz / BIM / GIS metadata (IFC, real-world sun-path/daylight studies, OSM/DEM block import), Additive Manufacturing prep, and Volumetric/FEA telemetry overlays.

5. **Plumb Painter (`plumb-painter`) — *Coming Soon*** *(Texturing & Material Authoring)*
   - 3D PBR brush painting (albedo, roughness, metallic, normal, height) with layer stacks and smart edge-wear/cavity masks.
   - **2D Procedural Texture Graph** (tileable PBR generator for stone, bark, metal, fabric, and terrain splats).
   - High-to-low **Texture Map Baking** (Normal, AO, Curvature, Thickness, ID maps) + Shader/MaterialX graph authoring and AI-assisted PBR texture synthesis.

6. **Plumb Animator (`plumb-animator`) — *Coming Soon*** *(Rigging, Motion & Characters)*
   - Armatures & skeleton hierarchies, IK/FK & constraints, weight painting, facial blendshapes/morph targets, keyframe timeline, dope sheet, F-curve graph editor, and NLA action clips.
   - **Motion Capture & Audio:** BVH/FBX mocap import & skeleton retargeting, foot-locking cleanup, motion matching, audio waveform scrubbing, and automated phoneme/viseme facial lip-sync.
   - Motion graphics keyframe effectors and game-ready skinned `.glb` / `.fbx` / `.usd` export.

7. **Plumb Simulator (`plumb-simulator`) — *Coming Soon*** *(Physics, Cloth, Fluids & Groom)*
   - Rigid-body dynamics & Voronoi fracture/destruction, XPBD cloth & **2D-pattern garment tailoring** (sewing patterns draped onto rigged characters), SPH fluids/smoke/fire grids, hair/fur grooming, and particle systems with Alembic/OpenVDB cache baking.

8. **Plumb Nodes (`plumb-nodes`) — *Coming Soon*** *(Procedural Geometry, Terrain & MoGraph)*
   - Node-based procedural geometry (`geo-nodes`), scattering/instancing, and reusable parametric asset generators.
   - **Terrain, Biomes & Foliage**: Hydraulic/thermal heightfield erosion, biome splat-maps, river/road carving splines, and parametric L-system tree/foliage builders with wind vertex-animation weights.
   - **Motion Graphics (MoGraph)**: Cloners, field/audio-driven effectors, kinetic 3D typography, and spline-wrap generators.

9. **Plumb Stage (`plumb-stage`) — *Coming Soon*** *(World Layout, Lighting, Rendering & XR)*
   - Non-destructive multi-asset scene assembly/instancing, LODs, HDRI & multi-light studio rigs, physical cameras (DoF, focal length, motion blur), CPU/GPU path tracer (`render-pathtracer`), AOVs/render passes, neural denoising, and turntable rendering.
   - **Extended Specialties:** 3D Scan/Photogrammetry & Gaussian Splat integration, 6-DoF VR virtual camera scouting, 3D spatial audio placement, sun-path ArchViz lighting, and **1-click Interactive Web / Product Configurator Export**.

10. **Plumb Compositor (`plumb-compositor`) — *Coming Soon*** *(Post, Tracking & Sequencing)*
    - Node-based render-pass compositing (AO/shadow/specular pass blending, bloom, lens distortion, color grading).
    - **Matchmoving & Motion Tracking**: 2D/3D video feature tracking, lens calibration, and camera/object solving for live-action VFX.
    - **Video & Audio Sequencer**: Multi-track shot assembly, audio syncing, and trailer/cinematic export.

11. **Plumb Grease (`plumb-grease`) — *Coming Soon*** *(2D-in-3D Sketching & Previs)*
    - 2D grease-pencil strokes in 3D space, onion-skinning, storyboarding panels, and 3D animatics/camera pre-visualization before full asset production.

---

## Discipline Coverage Matrix

| Industry Area | Equivalent Tools | Plumb Studio Home |
| :--- | :--- | :--- |
| Polygon / SubD / UV / Retopo | Blender Edit, Maya | **Plumb Modeler** |
| Digital Clay & DynTopo | ZBrush, Blender Sculpt | **Plumb Sculptor** |
| Parametric CAD / FEA / CAM | SolidWorks, Fusion 360 | **Plumb CAD** *(+ Modeler)* |
| 3D PBR Paint & 2D Texture Graph | Substance Painter & Designer | **Plumb Painter** |
| Rigging, Weights, Animation & Mocap | Maya, MotionBuilder | **Plumb Animator** |
| Physics, Destruction, Cloth & Fluids | Houdini FX, Marvelous Designer | **Plumb Simulator** |
| Procedural Nodes, Terrain & MoGraph | Geometry Nodes, Gaea, C4D MoGraph | **Plumb Nodes** |
| Lighting, Path Tracing, Scans & Web Export | Solaris, Cycles, RealityCapture, Spline | **Plumb Stage** |
| Compositing, Tracking & Sequencing | Nuke, 3DEqualizer, Blender VSE | **Plumb Compositor** |
| 2D-in-3D Storyboarding & Animatics | Blender Grease Pencil | **Plumb Grease** |
| Hub, Asset Library, QA, AI & Batch CLI | ShotGrid, Bridge, USD Pipeline | **Plumb Hub** |

---

## Immediate Next Milestones

1. **Hub Coming-Soon Integration**: Stub the upcoming studio apps (`Plumb CAD`, `Plumb Painter`, `Plumb Animator`, `Plumb Simulator`, `Plumb Nodes`, `Plumb Stage`, `Plumb Compositor`, `Plumb Grease`) and display them cleanly in **Plumb Hub** with `"Coming Soon"` badges and roadmapped capability summaries.
2. **Continue Plumb Sculptor (`v2.74.0`)**: Resume scheduled Sculptor feature & hardening releases.
3. **Game Pipeline Upgrades for *Plumbworld***: Multi-material `.glb` submesh export, 1-click vertex AO/curvature baking, and LiveLink hot-reload.
