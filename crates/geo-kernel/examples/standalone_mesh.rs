//! Standalone mesh-kernel example: no UI, no wgpu, no egui, no path tracer.
//!
//! Run with: `cargo run -p geo-kernel --example standalone_mesh`

use geo_kernel::Primitives;

fn main() {
    let cube = Primitives::create_cube(2.0);
    let (min, max) = cube.bounding_box();

    println!("Vertices : {}", cube.vertices.len());
    println!("Edges    : {}", cube.edges.len());
    println!("Faces    : {}", cube.faces.len());
    println!(
        "Euler chi: {} (closed 2-manifold = 2)",
        cube.euler_characteristic()
    );
    println!("BBox min : {min:?}");
    println!("BBox max : {max:?}");

    let sphere = Primitives::create_uv_sphere(1.0, 16, 16);
    println!(
        "UV sphere faces: {}, chi = {}",
        sphere.faces.len(),
        sphere.euler_characteristic()
    );
}
