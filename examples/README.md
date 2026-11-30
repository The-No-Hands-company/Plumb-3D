# Examples

Runnable examples live next to the crate they exercise.

| Example | Command | Description |
| :--- | :--- | :--- |
| Standalone mesh kernel | `cargo run -p geo-kernel --example standalone_mesh` | Builds a cube and UV sphere with `geo-kernel` and `core-math` only (no wgpu, egui, or path tracer) and prints topology invariants. |
| Rhai CAD scripting | see [docs/RHAI_SCRIPTING_API.md](../docs/RHAI_SCRIPTING_API.md) | Procedural modeling through the embedded Rhai engine. |

`geo-kernel` depends only on `core-math` among workspace crates; check with `cargo build -p geo-kernel`.
