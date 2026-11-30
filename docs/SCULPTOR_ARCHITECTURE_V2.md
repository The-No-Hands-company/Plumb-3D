# Plumb 3D Generation 2 (v2.0): "The Sculptor"
## Comprehensive Architectural Blueprint & Pillar Roadmap

```mermaid
flowchart TD
    subgraph Core ["Pillar I: Hybrid Topological Core"]
        MR["Multi-Resolution Pyramids (Catmull-Clark L1-L7)"]
        Dyn["Sculptris-Pro Dynamic Topology (Dyntopo)"]
        Voxel["Instant OpenVDB/SDF Voxel Remesher"]
    end

    subgraph LayerSystem ["Pillar II: Non-Destructive Sculpt Layers"]
        SL["Layer Stacks (Base -> Detail -> Micro)"]
        Blend["Opacity, Blend Modes (Add/Sub/Replace)"]
        Mute["Layer Mute/Solo & Morph Expression Keys"]
    end

    subgraph BrushEngine ["Pillar III: 30+ Master Brush Engine"]
        Clay["Clay Buildup / Tubes / Smooth / Crease"]
        Hardsurf["Polish / Trim Lasso / Planar Bevel"]
        Cloth["XPBD Real-Time Cloth Brush Simulation"]
        VDM["Vector Displacement 3D Undercut Stamping"]
    end

    subgraph Precision ["Pillar IV: Stroke Dynamics & Input"]
        Lazy["Lazy-Mouse Spring-Mass Damping Rope"]
        Curves["Curve Stitches, Chains & Stroke Repetition"]
        Symm["Multi-Axis Mirror & Radial Symmetry (1-64)"]
    end

    subgraph MaskingSystem ["Pillar V: Masking, Cavity & Face Sets"]
        Mask["Paint / Box / Lasso Masking"]
        AutoM["Cavity, Curvature & Backface Automasking"]
        FaceSets["Polygroups & Topological Isolation"]
    end

    subgraph Alphas ["Pillar VI: Alphas, Stencils & Decals"]
        Stencil["Viewport Screen-Space Stencils"]
        ProcNoise["Procedural Rock / Leather / Reptile Alphas"]
        Decal["Drag-Dot & Drag-Rect 3D Stamps"]
    end

    subgraph Retopo ["Pillar VII: Auto-Retopology & Decimation"]
        QuadFlow["Guide-Driven Quad Flow Retopology"]
        Decim["Silhouette-Preserving Decimation Engine"]
    end

    subgraph Baking ["Pillar VIII: Production Baking & LookDev"]
        Bake["MikkTSpace Tangent Normal / Height EXR / AO"]
        LookDev["Real-Time Red Wax MatCap & Path Tracing"]
    end

    MR --> SL
    Dyn --> BrushEngine
    Voxel --> Retopo
    SL --> Bake
    BrushEngine --> MaskingSystem
    Precision --> BrushEngine
    Alphas --> BrushEngine
    Retopo --> Bake
```

---

## 1. Competitive Differentiation: Beating the Alternatives

| Capability | ZBrush | Blender | 3D-Coat | Nomad Sculpt | **Plumb 3D Sculptor (v2.0)** |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Language & Safety** | C++ (Proprietary) | C/C++/Python | C++ | C++ / WebGL | **100% Pure Safe Rust (`zero unsafe`)** |
| **Core Architecture** | 2.5D Pixol Memory | Single-threaded BVH | Volumetric Voxels | Mobile GPU Tessellation | **Hybrid Multi-Res + Dyntopo + VDB** |
| **UI & UX Paradigm** | Arcane, 90s Document | Cluttered Tabs | Dense Menus | Touch Gestures | **Modern Blender/Plasticity Clean HUD** |
| **Non-Destructive Layers** | Yes (Morph/Layers) | Shape Keys only | Yes | No | **Full Sculpt Layer Stack with Blend Modes** |
| **Cloth Simulation Brush** | Micro-sim dynamics | Damped PBVH Cloth | No | Basic Gravity | **Real-Time Embedded XPBD Physics** |
| **Vector Displacement (VDM)** | Yes (3D Alpha) | Yes (Exr Vector) | No | Basic Height | **Native 3D Overhang VDM Stamping** |
| **CAD & Parametric Modifiers** | None (Isolated) | Standard Modifiers | Surface Voxels | None | **Live Fusion with CAD Workplane & Stack** |
| **Baking Pipeline** | Multi-step ZPlugin | Complex Shader Nodes | Texture Room | Manual Export | **1-Click High-to-Low MikkTSpace & EXR** |

---

## 2. The 8 Core Architectural Pillars of Plumb 3D v2.0

### Pillar I: Hybrid Topological Core
1. **Multi-Resolution Quad Hierarchy (`geo-kernel/src/multires/`)**:
   - Subdivides base polygon cages from Level 0 to Level 7+ using Catmull-Clark subdivision rules.
   - Stores vertex coordinate offsets in local tangent space $(u, v, n)$, ensuring edits at Level 0 automatically propagate up to Level 7 smoothly, and high-frequency wrinkles sculpted at Level 7 remain anchored when the base pose changes.
2. **Dynamic Topology Engine (`geo-kernel/src/dyntopo/`)**:
   - Adaptive localized edge splitting, collapsing, and triangulation strictly within the active brush radius.
   - Constant-detail, relative-detail, and brush-size-driven tessellation modes.
3. **OpenVDB / SDF Voxel Fusion (`geo-kernel/src/voxel_remesh/`)**:
   - 1-click volumetric remesher that converts multi-mesh sculpts into a single seamless manifold quad/triangle mesh.

### Pillar II: Non-Destructive Sculpt Layers
1. **Sculpt Layer Data Structure**:
   - Each layer stores differential vertex vectors $\Delta \mathbf{p}_i$ and weight scalars.
   - Opacity slider $w \in [0.0, 1.0]$ (with overdriven amplification up to $2.0$ or inverted relief down to $-1.0$).
   - Blend modes: `Additive`, `Subtractive`, `Replace`, `Multiply`.
   - Layer Mute, Solo, and Flatten/Bake operators.

### Pillar III: 30+ Master Brush Engine
1. **Organic & Clay**:
   - `Clay Buildup`: Layered strips with flat profile and soft borders.
   - `Clay Tubes`: Rounded cylindrical strokes for muscle mass blocking.
   - `Smooth / Relax`: Surface area minimization and curvature relaxation.
   - `Crease`: Sharp concave/convex feature pinching.
   - `Snake Hook`: Pulling geometry out into horns, tentacles, and tails with automatic topological extrusion.
2. **Hard-Surface & Precision**:
   - `Polish / Flatten`: Planar projection trimming high spots.
   - `Trim Lasso / Box`: Instant volume clipping with watertight planar capping.
   - `Bevel / Chamfer`: Edge rounding on sculpt surfaces.
3. **Physical Simulation**:
   - `XPBD Cloth Brush`: Real-time cloth wrinkles, folds, pinches, and gravity sag.
4. **Vector Displacement (VDM)**:
   - 3D overhang displacement stamps (ears, horns, scales, eyes, wounds).

### Pillar IV: Stroke Dynamics & Input Precision
1. **Lazy-Mouse Stabilizer**:
   - Configurable spring-mass rope damper preventing jitter from mouse or drawing tablets.
2. **Stroke Repetition & Curve Guidance**:
   - Spacing intervals, stamp jitter, and curve-following stitches/chains.
3. **Stylus Pressure Calibration**:
   - Custom cubic bezier curves for pressure-sensitive radius and intensity scaling.
4. **Symmetry Engine**:
   - Mirroring across X, Y, Z axes, local Workplane symmetry, and Radial symmetry from 1 to 64 segments.

### Pillar V: Precision Masking, Cavity & Face Sets
1. **Mask Types**: Freehand brush, Lasso, Box, Gradient.
2. **Automasking**:
   - Cavity/Crevice automask (protects deep crevices or targets peaks).
   - Normal/Backface automask (prevents thin walls like ears or fingers from distorting).
   - Boundary automask (protects open mesh borders).
3. **Face Sets (Polygroups)**:
   - Grouping elements by color ID, hiding/isolating polygroups, and masking by polygroup boundaries.

### Pillar VI: Alphas, Stencils & Decal Projection
1. **Viewport Stencils**:
   - 2D overlay stencil HUD anchored in screen space; sculpting applies alpha through the stencil directly into 3D geometry.
2. **Procedural 3D Alphas**:
   - Real-time procedural textures (Perlin noise, Voronoi cellular, Leather grain, Reptile scales, Chipped stone).

### Pillar VII: Auto-Retopology & Decimation
1. **Guide-Driven Quad Flow**:
   - Automatic quad retopology with user-drawn flow guide curves.
2. **Silhouette-Preserving Decimation**:
   - Edge-collapse reduction that preserves silhouette normals and boundary features.

### Pillar VIII: Production Baking & LookDev
1. **High-to-Low Baker**:
   - MikkTSpace 32-bit tangent normal maps, 16/32-bit EXR displacement maps, and ray-traced ambient occlusion maps.
2. **Studio LookDev Viewport**:
   - Real-time MatCap switching (Red Wax, Clay, Obsidian, Chrome, Normal-Inspect), PBR studio lighting, and instant Monte Carlo path-traced verification.
