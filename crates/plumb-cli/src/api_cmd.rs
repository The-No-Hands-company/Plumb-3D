//! Machine-readable & human-readable API discovery (`plumb-cli api [--json]`).
//! Allows AI agents and users to inspect every CLI subcommand and Rhai scripting
//! function exposed by `plumb-cli`.

use std::process::ExitCode;

const CLI_COMMANDS: &[(&str, &str)] = &[
    ("info <mesh>", "Inspect vertex/face/manifold/AABB/UV stats of a mesh"),
    ("check <mesh>", "Validate manifoldness, NaN/Inf, and watertightness"),
    ("convert <in> <out>", "Convert between GLB, OBJ, STL, PLY, PLMB, and STEP"),
    ("render <mesh> [--views N] [--samples S] [--size PX] --out <png>", "CPU path-traced contact sheet render"),
    ("lod <in> <prefix> [--levels N]", "Generate multi-level decimated LOD meshes"),
    ("paint --in <prop> [--material NAME|FILE.pmat] [--size PX] [--bake] --out <dir>", "Headless Smart Material + PBR texture baking"),
    ("bake --in <low> [--high <high>] [--size PX] --out <prefix>", "Headless AO, Curvature, and High->Low Normal map baking"),
    ("cad --part <gear|bolt|nut|flange> [--teeth N] [--radius R] [--height H] --out <file>", "One-shot parametric CAD part generator (GLB/STEP/STL/OBJ)"),
    ("script <art.rhai> [--render <png>] --out <file>", "Execute headless Rhai 3D procedural art/CAD script"),
    ("mod <in> [--bevel W] [--subd N] [--uv smart|box] [--remesh V] [--decimate R] [--ground] --out <out>", "Headless mesh modifier pipeline"),
    ("nodes <graph.json> --out <file>", "Evaluate a headless GeoNodeGraph JSON DAG"),
    ("api [--json]", "List all CLI commands and Rhai scripting functions"),
];

const RHAI_FUNCTIONS: &[(&str, &str)] = &[
    ("cube(size)", "Create a cube mesh"),
    ("box_xyz(w, h, d)", "Create an axis-aligned box mesh"),
    ("plane(w, d)", "Create a ground plane"),
    ("sphere(r, segs)", "Create a UV sphere"),
    ("icosphere(r, subdivs)", "Create an icosphere"),
    ("cylinder(r, h, segs)", "Create a cylinder"),
    ("cone(r, h, segs)", "Create a cone"),
    ("torus(major, minor, segs)", "Create a torus"),
    ("capsule(r, h, segs)", "Create a capsule"),
    ("spur_gear(teeth, module_m, thickness)", "Create an involute spur gear"),
    ("hex_bolt(r, len)", "Create a parametric hex bolt"),
    ("hex_nut(r, height)", "Create a parametric hex nut"),
    ("flange(inner_r, outer_r, thickness, holes)", "Create a bolted pipe flange"),
    ("l_system_tree(iters, step, angle_deg)", "Generate a procedural L-System branching tree"),
    ("m.translate(x, y, z)", "Translate mesh"),
    ("m.scale(x, y, z)", "Scale mesh"),
    ("m.rotate_x(deg) / m.rotate_y(deg) / m.rotate_z(deg)", "Rotate mesh around X/Y/Z axis"),
    ("m.mirror_x() / m.mirror_y() / m.mirror_z()", "Mirror mesh across axis plane"),
    ("m.ground()", "Snap mesh bottom to Y=0"),
    ("m.center_origin()", "Center mesh bounding box at origin"),
    ("m.normalize_unit()", "Normalize mesh into unit cube"),
    ("m.merge(other)", "Combine two meshes without boolean"),
    ("m.union(other) / m.diff(other) / m.intersect(other) (+, -, &)", "CSG boolean operations"),
    ("m.bevel(width, segs)", "Bevel all edges"),
    ("m.solidify(thickness)", "Add shell thickness"),
    ("m.subdivide(levels)", "Catmull-Clark subdivision"),
    ("m.twist(deg) / m.bend(deg) / m.taper(factor)", "Deform mesh along Y axis"),
    ("m.noise_displace(amp, freq, seed)", "Procedural 3D noise displacement"),
    ("m.smooth(iters)", "Laplacian surface smoothing"),
    ("m.remesh(voxel)", "Voxel remesh"),
    ("m.quadriflow(target_quads) / m.retopo_half() / m.tris_to_quads()", "Quad auto-retopology"),
    ("m.decimate(ratio)", "Triangle decimation"),
    ("m.smart_uv() / m.box_uv()", "UV unwrapping"),
    ("m.paint_color(r, g, b)", "Set uniform vertex color [0..1]"),
    ("m.vertex_count() / m.face_count() / m.volume() / m.surface_area()", "Inspect mesh metrics"),
];

pub fn run_api(args: &[String]) -> ExitCode {
    let as_json = args.iter().any(|a| a == "--json");
    if as_json {
        print!("{{\"cli_commands\":[");
        for (i, (sig, desc)) in CLI_COMMANDS.iter().enumerate() {
            if i > 0 {
                print!(",");
            }
            print!(
                "{{\"signature\":\"{}\",\"description\":\"{}\"}}",
                escape_json(sig),
                escape_json(desc)
            );
        }
        print!("],\"rhai_functions\":[");
        for (i, (sig, desc)) in RHAI_FUNCTIONS.iter().enumerate() {
            if i > 0 {
                print!(",");
            }
            print!(
                "{{\"signature\":\"{}\",\"description\":\"{}\"}}",
                escape_json(sig),
                escape_json(desc)
            );
        }
        println!("]}}");
    } else {
        println!("=== plumb-cli Commands ===");
        for (sig, desc) in CLI_COMMANDS {
            println!("  {sig:<68} {desc}");
        }
        println!("\n=== Rhai 3D/CAD Scripting API ===");
        for (sig, desc) in RHAI_FUNCTIONS {
            println!("  {sig:<60} {desc}");
        }
    }
    ExitCode::SUCCESS
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
