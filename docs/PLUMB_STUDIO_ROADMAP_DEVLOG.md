# Plumb Studio Devlog & Master Blueprint: Going All The Way

**Date:** 2026-12-04  
**Author:** The No-Hands Company  
**Status:** Living Master Architecture Roadmap (`modeler-v1.79.11` / `sculptor-v2.73.0` / `hub-v1.0.0`)

---

## Vision

Plumb 3D is evolving from a pair of focused modeling/sculpting tools into **Plumb Studio** — a complete, end-to-end 3D Digital Content Creation (DCC), CAD, Fabrication, Simulation, and XR suite written in pure Rust. Every app shares the same `.plmb` scene format, the `geo-kernel` / `graph-engine` / `render-pathtracer` core, and seamless handoff through **Plumb Hub**.

Rather than cramming 19 industry disciplines into a single cluttered mega-window, **Plumb Studio** gives each specialized discipline its own clean, purpose-built binary (**18 creative/engineering apps + Plumb Hub**).

---

## The Complete Plumb Studio Lineup (19 Entries)

### Shipped Apps (3)

1. **Plumb Hub (`plumb-hub` / `plumb3d`) — *Shipped (`v1.0.0`)***
   - Project Launcher, recent `.plmb` project browser, and cross-app `.plmb` handoff.
   - **Planned Studio Backbone Additions:**
     - **Shared Asset / Material / HDRI / Brush Library** across all apps.
     - **Studio QA & Asset Validator**: Automated checks for manifold topology, unit/scale sanity, polycount & bone-count budgets, missing UVs, and texel density.
     - **LiveLink Real-Time Engine Bridge**: Hot-reload directly into Three.js / Godot / Unity / Unreal.
     - **Non-Destructive `.plmb` Version Snapshots**, A/B render review with viewport draw-over annotations, and **Plugin / Rhai / Python / Rust SDK**.
     - **AI-Assisted Service Layer**: Concept/image-to-3D blockout, PBR texture synthesis/inpainting, auto-retopo/rigging hints, and neural denoising/upscaling.
     - **Headless Batch CLI**: Automated LODs, baking, `.glb`/`.step`/`.3mf` conversion, and batch rendering.

2. **Plumb Modeler (`plumb-modeler`) — *Shipped (`v1.79.11`)***
   - Polygon & SubD hard-surface modeling, bevel/inset/solidify/loop-cut/edge-slide, curves/NURBS, retopology, UV unwrapping/packing, 2D/3D parametric CAD sketcher, and `.glb` (PBR, `COLOR_0` vertex colors, and full `JOINTS_0`/`WEIGHTS_0`/`skins` skinning), `.step`, `.iges`, `.3mf`, `.stl`, `.obj`, `.ply`, `.gltf` export.
   - **Planned Game Asset Prep:** Automated LOD chains, convex-hull/capsule physics colliders, lightmap UV2 generation, and texel-density normalization.

3. **Plumb Sculptor (`plumb-sculptor`) — *Shipped (`v2.73.0`, advancing to `v2.74.0`)***
   - Digital clay sculpting, DynTopo dynamic tessellation, multiresolution, MatCap shading, alpha stamps, sculpt layers, Polypaint, and high-poly decimation/remeshing.

---

### Coming Soon Apps (16)

4. **Plumb CAD (`plumb-cad`) — *Coming Soon*** *(Engineering, BIM & Manufacturing)*
   - Parametric 2D/3D constraint sketching, Design Tables, multi-body assemblies & kinematic mates, 2D orthographic drafting & GD&T, sheet metal & edge flanges, FEA structural stress simulation, mold draft/parting-line analysis, CAM 3-axis toolpaths / G-Code, and ArchViz / BIM / GIS metadata (IFC, sun-path/daylight studies, OSM/DEM block import).

5. **Plumb Print (`plumb-print`) — *Coming Soon*** *(Additive Manufacturing & 3D Printing)*
   - Overhang detection & tree/linear support generation, hollowing + drain holes, wall-thickness heatmaps, interlocking split-keys for multi-part prints, and FFF/SLA slice preview.

6. **Plumb Painter (`plumb-painter`) — *Coming Soon*** *(3D PBR Texturing & Baking)*
   - 3D PBR brush painting (albedo, roughness, metallic, normal, height) with layer stacks, smart edge-wear/cavity masks, and high-to-low texture map baking (Normal, AO, Curvature, Thickness, ID maps).

7. **Plumb Materials (`plumb-materials`) — *Coming Soon*** *(2D Procedural Texture & Shader Graph)*
   - Resolution-independent 2D node graph for generating seamless tileable PBR texture sets (stone, bark, armor trim sheets, fabric, terrain splats) and visual MaterialX / WGSL shader authoring.

8. **Plumb Animator (`plumb-animator`) — *Coming Soon*** *(Rigging, Keyframing & Lip-Sync)*
   - Armatures & skeleton hierarchies, IK/FK & constraints, weight painting, facial blendshapes/morph targets, keyframe timeline, dope sheet, F-curve graph editor, NLA action clips, audio waveform scrubbing, automated phoneme/viseme facial lip-sync, and skinned `.glb` / `.fbx` / `.usd` export.

9. **Plumb Motion (`plumb-motion`) — *Coming Soon*** *(Mocap, Retargeting & Crowds)*
   - BVH/FBX motion capture import & cleanup, skeleton-to-skeleton retargeting, IK foot-locking, motion matching, and crowd/flock agent pathing & simulation.

10. **Plumb Simulator (`plumb-simulator`) — *Coming Soon*** *(Physics, Destruction & Fluids)*
    - Rigid-body dynamics, Voronoi fracture/destruction, SPH fluids, smoke/fire voxel grids, particle systems, and Alembic/OpenVDB cache baking.

11. **Plumb Tailor (`plumb-tailor`) — *Coming Soon*** *(2D-Pattern Garment & Cloth Design)*
    - 2D sewing-pattern drafting with seams, darts, and elastic, draped and simulated onto rigged 3D avatars for capes, tunics, robes, and apparel.

12. **Plumb Groom (`plumb-groom`) — *Coming Soon*** *(Hair, Fur & Feathers)*
    - Guide-curve hair/fur/feather grooming, clumping/frizz/braid modifiers, and real-time or cached strand physics.

13. **Plumb Nodes (`plumb-nodes`) — *Coming Soon*** *(Procedural Geometry & MoGraph)*
    - Node-based procedural geometry (`geo-nodes`), scattering/instancing, reusable parametric asset generators, and Motion Graphics (cloners, field/audio-driven effectors, kinetic 3D typography).

14. **Plumb Terrain (`plumb-terrain`) — *Coming Soon*** *(Worlds, Biomes & Foliage)*
    - Hydraulic & thermal heightfield erosion, biome splat-map generation, river/road carving splines, and parametric L-system tree/foliage builders with wind vertex-animation weights.

15. **Plumb Stage (`plumb-stage`) — *Coming Soon*** *(World Layout, Lighting, Path Tracing & Web Export)*
    - Non-destructive multi-asset scene assembly/instancing, LODs, HDRI & studio light rigs, physical cameras (DoF, motion blur), CPU/GPU path tracer (`render-pathtracer`), AOVs/render passes, neural denoising, 3D spatial audio placement, and **1-click Interactive Web / Product Configurator Export**.

16. **Plumb Scan (`plumb-scan`) — *Coming Soon*** *(Photogrammetry, LiDAR & Gaussian Splats)*
    - Photo-to-mesh / LiDAR point-cloud cleanup, scan delighting, scan-to-lowpoly retopology, and Gaussian Splat (`gaussian_splat`) editing & integration.

17. **Plumb Compositor (`plumb-compositor`) — *Coming Soon*** *(Post, Matchmoving & Sequencing)*
    - Node-based render-pass compositing (AO/shadow/specular pass blending, bloom, lens distortion, color grading), 2D/3D video feature tracking & camera solving (matchmoving), and multi-track video/audio shot sequencing.

18. **Plumb Grease (`plumb-grease`) — *Coming Soon*** *(2D-in-3D Sketching & Previs)*
    - 2D grease-pencil strokes in 3D space, onion-skinning, storyboarding panels, and 3D animatics/camera pre-visualization.

19. **Plumb XR (`plumb-xr`) — *Coming Soon*** *(Spatial Sculpting, Posing & Virtual Production)*
    - 6-DoF VR sculpting/posing, stereo viewport inspection (`spatial_xr`), and tracked virtual camera scouting.

---

## Discipline Coverage Matrix

| Industry Area | Equivalent Tools | Plumb Studio Home |
| :--- | :--- | :--- |
| Polygon / SubD / UV / Retopo / LODs | Blender Edit, Maya, Simplygon | **Plumb Modeler** *(shipped)* |
| Digital Clay & DynTopo | ZBrush, Blender Sculpt | **Plumb Sculptor** *(shipped)* |
| Parametric CAD / FEA / CAM / BIM | SolidWorks, Fusion 360, Revit | **Plumb CAD** |
| 3D Printing & Slicing | PrusaSlicer, Chitubox | **Plumb Print** |
| 3D PBR Painting & Map Baking | Substance Painter, Marmoset | **Plumb Painter** |
| 2D Procedural Texture & Shader Graph | Substance Designer, MaterialX | **Plumb Materials** |
| Rigging, Keyframes & Lip-Sync | Maya, Blender Pose/Graph | **Plumb Animator** |
| Mocap Cleanup, Retargeting & Crowds | MotionBuilder, Mixamo, Golaem | **Plumb Motion** |
| Rigid Body, Fracture & Fluids | Houdini FX, Blender Physics | **Plumb Simulator** |
| 2D-Pattern Garment Tailoring | Marvelous Designer | **Plumb Tailor** |
| Hair, Fur & Feathers | XGen, Ornatrix | **Plumb Groom** |
| Procedural Nodes & MoGraph | Geometry Nodes, C4D MoGraph | **Plumb Nodes** |
| Terrain Erosion, Biomes & Foliage | Gaea, World Machine, SpeedTree | **Plumb Terrain** |
| Layout, Lighting, Path Tracing & Web | Solaris, Cycles, Spline.design | **Plumb Stage** |
| Photogrammetry, LiDAR & Splats | RealityCapture, Meshroom | **Plumb Scan** |
| Compositing, Matchmoving & NLE | Nuke, 3DEqualizer, Blender VSE | **Plumb Compositor** |
| 2D-in-3D Storyboarding & Previs | Blender Grease Pencil | **Plumb Grease** |
| 6-DoF VR Sculpting & Virtual Cam | Gravity Sketch, Virtual Prod | **Plumb XR** |
| Hub, Asset Library, QA, AI, LiveLink | ShotGrid, Bridge, USD Pipeline | **Plumb Hub** *(shipped)* |

---

## Immediate Next Milestones

1. **Stub Upcoming Apps & Hub Coming-Soon Cards**: Stub the 16 upcoming studio apps and display them cleanly in **Plumb Hub** with `"Coming Soon"` badges so users can see the complete Plumb Studio vision.
2. **Continue Plumb Sculptor (`v2.74.0`)**: Resume scheduled Sculptor feature & hardening releases.
3. **Game Pipeline Upgrades for *Plumbworld***: Multi-material `.glb` submesh export, 1-click vertex AO/curvature baking, and LiveLink hot-reload.
