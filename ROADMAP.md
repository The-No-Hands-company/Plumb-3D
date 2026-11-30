# Roadmap

This file separates what exists in the repository today from what is planned. Detailed per-release history is in [CHANGELOG.md](CHANGELOG.md).

## Status legend

- **Implemented**: code exists, has unit tests, and is reachable from the UI or API.
- **Partial**: code exists but is limited (see notes).
- **Planned**: not started.

## v1.x: The Modeler (current, LTS patch series v1.27.x)

| Area | Status | Notes |
| :--- | :--- | :--- |
| Half-edge BMesh kernel, primitives, modifier stack | Implemented | `geo-kernel`, depends only on `core-math` |
| Direct modeling ops (extrude, bevel, inset, knife, loop cut, push-pull) | Implemented | Modal tools in `app` |
| Bezier/NURBS curves, trimmed surfaces, STEP/IGES import/export | Implemented | Interchange subset only, not full AP203/214 coverage |
| 2D constraint sketcher | Implemented | Workplane-based |
| Assemblies, mates, clash detection, exploded view | Implemented | Viewport overlays added in v1.27.8 |
| Drafting sheets, HLR, GD&T, SVG/DXF export | Implemented | Viewport overlay added in v1.27.10 |
| Sheet metal and flat pattern | Implemented | Viewport overlay added in v1.27.9 |
| Mold draft analysis, core/cavity split | Implemented | Viewport heatmap added in v1.27.7 |
| FEA (Tet4 linear elasticity, Von Mises) | Partial | Small-model solver; heatmap overlay added in v1.27.11 |
| CAM toolpaths and G-code post-processing | Partial | 3-axis only |
| Alternative kernels (SDF, Corner-Table, Radial-Edge, Winged-Edge, OpenVDB-style grids, meshlets, half-face cells) | Implemented | Bridge conversions between kernels |
| Gaussian splat and meshlet viewport pipelines | Partial | wgpu 22 |
| CPU path tracer | Implemented | `render-pathtracer` |
| Rhai scripting | Implemented | Full engine |
| Python-style and Lua-style runners | Partial | Lightweight line interpreters exposing `plumb.*`, no external interpreter embedded |

## Near-term (v1.28+ candidates)

- Keep the README, developer guide, and badges in sync with the real test count.
- Add more runnable examples (CAD workflow, Rhai script, path-traced render).
- CI matrix covering Linux, macOS, and Windows, with the supported platforms stated accurately.
- Decide whether to embed real Python/Lua interpreters or keep the lightweight runners and document them as such.
- Verify the sketcher to extrude to CAM to G-code path end to end and document it.
- Issue and pull request templates, code of conduct.

## Later generations

These are direction only, not commitments.

| Version | Theme | Scope |
| :--- | :--- | :--- |
| v2.0 | The Sculptor | Multi-resolution sculpting, sculpt layers, stencils, stabilized strokes, displacement/normal baking |
| v3.0 | The Animator | Armatures, IK, skinning and weight painting, NLA, timeline, video export |
| v4.0 | The Renderer | Procedural material node graph, hardware ray tracing |
| v5.0 | The Simulator | Cloth, soft body, rigid body fracture, fluids |
| v6.0 | The Studio Suite | USD stage referencing, Alembic caches, collaboration |

AI-assisted modeling is deferred indefinitely; the modeler remains deterministic and human-directed.
