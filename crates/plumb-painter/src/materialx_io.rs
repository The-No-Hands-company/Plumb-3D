//! MaterialX (`.mtlx` v1.38) import and export for studio shader interoperability.

use std::fmt::Write as _;
use std::path::Path;

use geo_kernel::PaintTexture;

use crate::layer_stack::PainterLayer;

/// Parsed or authored MaterialX `standard_surface` descriptor.
#[derive(Debug, Clone)]
pub struct MaterialXDocument {
    pub name: String,
    pub base_color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub emission: f32,
    pub albedo_file: Option<String>,
    pub normal_file: Option<String>,
    pub roughness_file: Option<String>,
    pub metallic_file: Option<String>,
}

/// Exports a [`MaterialXDocument`] as a standard `.mtlx` v1.38 XML file.
pub fn export_materialx_mtlx(doc: &MaterialXDocument, path: &Path) -> Result<(), String> {
    let safe_name: String = doc
        .name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    let mut xml = String::with_capacity(1024);
    let _ = writeln!(xml, r#"<?xml version="1.0"?>"#);
    let _ = writeln!(xml, r#"<materialx version="1.38">"#);
    let _ = writeln!(
        xml,
        r#"  <standard_surface name="SR_{safe_name}" type="surfaceshader">"#
    );
    let _ = writeln!(
        xml,
        r#"    <input name="base_color" type="color3" value="{:.4}, {:.4}, {:.4}" />"#,
        doc.base_color[0], doc.base_color[1], doc.base_color[2]
    );
    let _ = writeln!(
        xml,
        r#"    <input name="metalness" type="float" value="{:.4}" />"#,
        doc.metallic
    );
    let _ = writeln!(
        xml,
        r#"    <input name="specular_roughness" type="float" value="{:.4}" />"#,
        doc.roughness
    );
    let _ = writeln!(
        xml,
        r#"    <input name="emission" type="float" value="{:.4}" />"#,
        doc.emission
    );
    let _ = writeln!(xml, r#"  </standard_surface>"#);
    for (slot, file_opt) in [
        ("albedo", &doc.albedo_file),
        ("normal", &doc.normal_file),
        ("roughness", &doc.roughness_file),
        ("metallic", &doc.metallic_file),
    ] {
        if let Some(f) = file_opt {
            let _ = writeln!(
                xml,
                r#"  <image name="IMG_{safe_name}_{slot}" type="color3"><input name="file" type="filename" value="{f}" /></image>"#
            );
        }
    }
    let _ = writeln!(xml, r#"  <surfacematerial name="M_{safe_name}" type="material">"#);
    let _ = writeln!(
        xml,
        r#"    <input name="surfaceshader" type="surfaceshader" nodename="SR_{safe_name}" />"#
    );
    let _ = writeln!(xml, r#"  </surfacematerial>"#);
    let _ = writeln!(xml, r#"</materialx>"#);

    std::fs::write(path, xml)
        .map_err(|err| format!("Failed to write MaterialX {}: {err}", path.display()))
}

/// Imports a `.mtlx` XML document, extracting PBR scalar/color inputs and `<image>` texture paths.
pub fn import_materialx_mtlx(path: &Path) -> Result<MaterialXDocument, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| format!("Failed to read MaterialX {}: {err}", path.display()))?;
    if !text.contains("<materialx") {
        return Err("Not a valid MaterialX (.mtlx) XML document".to_string());
    }
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("MaterialX")
        .to_string();

    let mut base_color = [0.75_f32, 0.75, 0.75];
    let mut metallic = 0.0_f32;
    let mut roughness = 0.5_f32;
    let mut emission = 0.0_f32;
    let mut albedo_file = None;
    let mut normal_file = None;
    let mut roughness_file = None;
    let mut metallic_file = None;

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.contains("name=\"base_color\"") {
            if let Some(v) = extract_xml_attr(trimmed, "value") {
                base_color = parse_vec3_csv(&v).unwrap_or(base_color);
            }
        } else if trimmed.contains("name=\"metalness\"") || trimmed.contains("name=\"metallic\"") {
            if let Some(v) = extract_xml_attr(trimmed, "value") {
                metallic = v.parse::<f32>().unwrap_or(metallic).clamp(0.0, 1.0);
            }
        } else if trimmed.contains("name=\"specular_roughness\"")
            || trimmed.contains("name=\"roughness\"")
        {
            if let Some(v) = extract_xml_attr(trimmed, "value") {
                roughness = v.parse::<f32>().unwrap_or(roughness).clamp(0.04, 1.0);
            }
        } else if trimmed.contains("name=\"emission\"") {
            if let Some(v) = extract_xml_attr(trimmed, "value") {
                emission = v.parse::<f32>().unwrap_or(emission).max(0.0);
            }
        } else if trimmed.contains("type=\"filename\"") {
            if let Some(file_val) = extract_xml_attr(trimmed, "value") {
                let lower = file_val.to_ascii_lowercase();
                if lower.contains("normal") {
                    normal_file = Some(file_val);
                } else if lower.contains("rough") {
                    roughness_file = Some(file_val);
                } else if lower.contains("metal") {
                    metallic_file = Some(file_val);
                } else {
                    albedo_file = Some(file_val);
                }
            }
        }
    }

    Ok(MaterialXDocument {
        name,
        base_color,
        metallic,
        roughness,
        emission,
        albedo_file,
        normal_file,
        roughness_file,
        metallic_file,
    })
}

/// Applies a [`MaterialXDocument`] onto `layer`, loading relative textures when present on disk.
pub fn apply_materialx_to_layer(
    doc: &MaterialXDocument,
    base_dir: &Path,
    layer: &mut PainterLayer,
) -> Option<PaintTexture> {
    let (w, h) = (layer.albedo.width, layer.albedo.height);
    let bc = [
        (doc.base_color[0].clamp(0.0, 1.0) * 255.0) as u8,
        (doc.base_color[1].clamp(0.0, 1.0) * 255.0) as u8,
        (doc.base_color[2].clamp(0.0, 1.0) * 255.0) as u8,
        255,
    ];
    let rb = (doc.roughness.clamp(0.04, 1.0) * 255.0) as u8;
    let mb = (doc.metallic.clamp(0.0, 1.0) * 255.0) as u8;

    layer.name = doc.name.clone();
    layer.albedo = doc
        .albedo_file
        .as_deref()
        .and_then(|f| load_scaled(&base_dir.join(f), w, h))
        .unwrap_or_else(|| PaintTexture::new(w, h, bc));
    layer.roughness = doc
        .roughness_file
        .as_deref()
        .and_then(|f| load_scaled(&base_dir.join(f), w, h))
        .unwrap_or_else(|| PaintTexture::new(w, h, [rb, rb, rb, 255]));
    layer.metallic = doc
        .metallic_file
        .as_deref()
        .and_then(|f| load_scaled(&base_dir.join(f), w, h))
        .unwrap_or_else(|| PaintTexture::new(w, h, [mb, mb, mb, 255]));

    if doc.emission > 0.01 {
        let es = doc.emission.clamp(0.0, 1.0);
        Some(PaintTexture::new(
            w,
            h,
            [
                (bc[0] as f32 * es) as u8,
                (bc[1] as f32 * es) as u8,
                (bc[2] as f32 * es) as u8,
                255,
            ],
        ))
    } else {
        None
    }
}

fn load_scaled(path: &Path, w: usize, h: usize) -> Option<PaintTexture> {
    let img = image::open(path).ok()?;
    let rgba = img
        .resize_exact(w.max(1) as u32, h.max(1) as u32, image::imageops::FilterType::Triangle)
        .to_rgba8();
    Some(PaintTexture {
        width: w.max(1),
        height: h.max(1),
        data: rgba.pixels().map(|p| p.0).collect(),
    })
}

fn extract_xml_attr(line: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_vec3_csv(raw: &str) -> Option<[f32; 3]> {
    let mut parts = raw.split(',').map(|s| s.trim().parse::<f32>().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_materialx_roundtrip_should_preserve_pbr_values() {
        let doc = MaterialXDocument {
            name: "RunicSteel".to_string(),
            base_color: [0.35, 0.52, 0.78],
            metallic: 0.85,
            roughness: 0.28,
            emission: 0.4,
            albedo_file: Some("steel_albedo.png".to_string()),
            normal_file: None,
            roughness_file: None,
            metallic_file: None,
        };
        let path = std::env::temp_dir().join("plumb_painter_mtlx_test.mtlx");
        export_materialx_mtlx(&doc, &path).expect("export mtlx");
        let loaded = import_materialx_mtlx(&path).expect("import mtlx");
        assert!((loaded.metallic - 0.85).abs() < 1e-3);
        assert!((loaded.roughness - 0.28).abs() < 1e-3);
        assert_eq!(loaded.albedo_file.as_deref(), Some("steel_albedo.png"));
        let _ = std::fs::remove_file(&path);
    }
}
