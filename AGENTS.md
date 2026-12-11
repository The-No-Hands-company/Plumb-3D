# Plumb 3D Studio — Agent Engineering & Release Standards

All development across **every crate** in this workspace (`core-math`, `geo-kernel`, `graph-engine`, `geo-nodes`, `render-viewport`, `render-pathtracer`, `app`, `plumb-hub`, `plumb-modeler`, `plumb-cad`, `plumb-sculptor`, and all studio apps) **must** follow the **Zajfan Engineering Standard**:

- Canonical reference: `/run/media/zajferx/Data2/dev/The-No-hands-Company/zajfan-standard/ZAJFAN_ENGINEERING_STANDARD.md`
- Rust Audit Sheet (v2.0.0): `/run/media/zajferx/Data2/dev/The-No-hands-Company/zajfan-standard/rubrics/rust_audit_sheet.md`

---

## 1. Clear Separation of Concerns & Modular File Discipline
- **No Monolithic Files:** Keep source files focused and single-responsibility. Do **not** let implementation files grow past ~500 lines (`<= 500 LOC` hard target; split into a directory module with `mod.rs` re-exports as soon as a file grows beyond ~450–500 lines).
- **Thin `mod.rs` Facades:** Keep `mod.rs` files strictly as module declarations and `pub use` re-exports (`<= 50` non-reexport logic LOC). Place implementation logic in focused submodules.
- **Strict Layer Air-Gaps:**
  - `geo-kernel` / `core-math` / `graph-engine` hold pure geometry, simulation, and engineering math — **never** import `egui`, `winit`, `rfd`, or UI state into kernel crates.
  - UI crates (`app`, `plumb-cad`, `plumb-modeler`, `plumb-sculptor`, `plumb-hub`) handle layout, styling (`ThemeTokens`), and user interaction only — delegate math and mesh generation to `geo-kernel`.
- **App Data Isolation:** Each standalone studio app (`plumb-modeler`, `plumb-cad`, `plumb-sculptor`, etc.) must keep its own domain data, menus, and tool state isolated (e.g., CAD-only UI state lives in `crates/plumb-cad/`, Sculptor-only state in `crates/plumb-sculptor/`). Visual styling and top-menu layout stay unified via `ThemeTokens`, without leaking domain data across apps.
- **No Ambient Files:** Never leave loose scratch scripts or temporary files in the repository root.

## 2. Lexical, Structural & Type Discipline
- **Verb-Noun Grammar:** Functions start with unambiguous active verbs (`get_*`, `compute_*`, `generate_*`, `extract_*`, `export_*`, `format_*`, `validate_*`). Avoid vague names like `Utils`, `Manager`, `Helper`, `Processor`, or `Handler`.
- **File & Module Naming Standard:** Name every new `.rs` file and module after its exact domain responsibility (e.g., `glb_scene.rs`, `id_pick_pass.rs`, `normals_multires.rs`). **Never** use vague adjectives or junk-drawer suffixes (`*_rich.rs`, `*_clean.rs`, `*_extra.rs`, `*_extras.rs`, `*_helpers.rs`, `*_utils.rs`, `*_misc.rs`, `*_new.rs`, `*_v2.rs`).
- **Guard Clause Standard (Max Indentation: 2 Levels):** Validate preconditions and fail fast at the top of functions using early returns (`if !valid { return ...; }`). Never nest happy paths inside deep `if-else` pyramids.
- **Make Illegal States Unrepresentable:** Use exhaustive Rust `enum`s instead of "boolean soup" (`is_a`, `is_b`, `is_error`), and use strong newtypes across domain boundaries (`NodeId`, `FaceKey`, `EdgeKey`, `VertexKey`). Add `#[must_use]` to pure constructors, validators, and query functions whose return values must not be silently dropped.
- **Two-Tier Error Architecture & Zero Non-Test `.unwrap()`:** Return `Result<T, E>` (typed `thiserror` enums in library crates) for expected domain/I/O failures, sanitize untrusted inputs (NaN/Inf coordinates, control characters, quotes, oversized counts), and never swallow errors or call `.unwrap()` in non-test production paths. Use `#[serde(deny_unknown_fields)]` on external config/schema boundaries where appropriate.
- **Unsafe & FFI Contract:** Keep `unsafe` confined to explicit FFI/GPU interop boundaries, and document **every** `unsafe` block with a `// SAFETY:` comment stating the exact upheld invariants.

## 3. Systems, Allocation & DRY Discipline
- **Allocation Discipline:** Avoid heap allocations inside per-frame UI/render loops and inner vertex/face loops (pre-allocate `Vec::with_capacity` / `String::with_capacity`, use `std::fmt::Write` instead of repeated `format!()` + `push_str()`).
- **DRY Rule of Three:** Reuse existing kernel/app helpers (`merge_meshes`, `compute_mass_properties`, `bevel_edges_miter`, `split_into_halves`, `ThemeTokens`) rather than duplicating logic, while avoiding premature abstractions across distinct domain concepts.

## 4. Tooling as Law (Zero-Warning Gate)
Before committing or releasing **any** change, run and pass with **0 warnings** and **0 failures**:
```bash
cargo clippy -p geo-kernel -p render-viewport -p render-pathtracer -p app -p plumb-modeler -p plumb-cad -p plumb-sculptor -p plumb-hub -- -D warnings
cargo test --workspace -- --quiet
```
- **Unit Test Naming:** Prefer descriptive condition/expectation names (`test_<fn>_when_<condition>_should_<expected_outcome>`) and keep all tests deterministic and self-contained.

## 5. Versioning, Binary Install & GitHub Release Checklist
- **Milestone-Sized Batches:** Deliver full, multi-layer feature milestones in one cohesive pass before running `--release`, tagging, and publishing — instead of shipping tiny incremental waves.
- **Proper SemVer Classification:** Reserve `MINOR` bumps for full new user-facing capabilities; `PATCH` for fixes and hardening. Use `MAJOR` only for breaking API/format changes.
- **Single Workspace Version:** All crates share one version via `version.workspace = true` in `Cargo.toml`. Every milestone bumps the **workspace root** `[workspace.package] version` — one number for the entire platform. Never bump individual crate `version` lines.
- **Every** milestone or release commit must include a version bump before building `--release`, tagging, or installing:
1. **Version Sync (4 locations — never skip):**
   - `Cargo.toml` → `[workspace.package] version = "X.Y.Z"`
   - `crates/plumb-modeler/src/main.rs` → window title string
   - `crates/app/src/lib.rs` → fallback title string
   - `crates/app/src/ui/welcome_hub.rs` → welcome hub subtitle string
2. **Release Build & Safe Binary Install:** Always `rm -f` target binaries before copying to `~/.local/share/plumb3d/` to avoid `ETXTBSY` (`Text file busy`) on running processes:
   ```bash
   cargo build --release -p plumb-hub -p plumb-modeler -p plumb-cad -p plumb-sculptor
   mkdir -p ~/.local/share/plumb3d
   rm -f ~/.local/share/plumb3d/plumb3d ~/.local/share/plumb3d/plumb-modeler ~/.local/share/plumb3d/plumb-cad ~/.local/share/plumb3d/plumb-sculptor
   cp /home/zajferx/.cache/cargo-target/release/plumb-hub ~/.local/share/plumb3d/plumb3d
   cp /home/zajferx/.cache/cargo-target/release/plumb-modeler ~/.local/share/plumb3d/plumb-modeler
   cp /home/zajferx/.cache/cargo-target/release/plumb-cad ~/.local/share/plumb3d/plumb-cad
   cp /home/zajferx/.cache/cargo-target/release/plumb-sculptor ~/.local/share/plumb3d/plumb-sculptor
   ```
3. **Git Tag + GitHub Release (Always Both):**
   Tags are platform-wide (`vX.Y.Z`, not `<app>-vX.Y.Z`):
   ```bash
   git tag -a vX.Y.Z -m "Plumb 3D Studio vX.Y.Z"
   git push origin main vX.Y.Z
   gh release create vX.Y.Z --title "Plumb 3D Studio vX.Y.Z" --notes "<Release summary>"
   ```
