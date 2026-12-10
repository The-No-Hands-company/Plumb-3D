#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = geo_kernel::io::obj::Mesh::from_obj_str(text);
    }
    let _ = geo_kernel::io::stl::Mesh::from_stl_bytes(data);
    let _ = geo_kernel::io::plmb::PlmbDocument::from_bytes(data);
});
