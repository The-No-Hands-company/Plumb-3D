//! Non-destructive ordered Mask Stack (`Fill`, `Generator`, `Paint`, `Anchor`, `Filter`).

use std::collections::HashMap;

use geo_kernel::PaintTexture;
use rayon::prelude::*;

use crate::filter_stack::{evaluate_filter_stack, LayerFilterNode};
use crate::mesh_maps::BakedMeshMaps;
use crate::smart_masks::{generate_smart_mask, SmartMaskGenerator};

/// One non-destructive entry inside a layer's [`MaskStack`].
#[derive(Debug, Clone)]
pub enum MaskStackNode {
    Fill(u8),
    Generator {
        preset: SmartMaskGenerator,
        strength: f32,
        contrast: f32,
    },
    Paint(PaintTexture),
    Anchor(String),
    Filter(LayerFilterNode),
}

/// Ordered list of non-destructive mask operations composited top-to-bottom.
#[derive(Debug, Clone, Default)]
pub struct MaskStack {
    pub nodes: Vec<MaskStackNode>,
}

impl MaskStack {
    /// Evaluates every enabled node in `self.nodes` into a single grayscale mask texture.
    #[must_use]
    pub fn evaluate(
        &self,
        width: usize,
        height: usize,
        baked: Option<&BakedMeshMaps>,
        anchors: &HashMap<String, PaintTexture>,
    ) -> PaintTexture {
        let mut out = PaintTexture::new(width, height, [255, 255, 255, 255]);
        for node in &self.nodes {
            match node {
                MaskStackNode::Fill(val) => {
                    let v = *val;
                    out.data.par_iter_mut().for_each(|px| *px = [v, v, v, 255]);
                }
                MaskStackNode::Generator {
                    preset,
                    strength,
                    contrast,
                } => {
                    if let Some(maps) = baked {
                        let gen =
                            generate_smart_mask(maps, *preset, width, height, *strength, *contrast);
                        multiply_mask(&mut out, &gen);
                    }
                }
                MaskStackNode::Paint(tex) => {
                    multiply_mask(&mut out, tex);
                }
                MaskStackNode::Anchor(name) => {
                    if let Some(anc) = anchors.get(name) {
                        multiply_mask(&mut out, anc);
                    }
                }
                MaskStackNode::Filter(filter) => {
                    out = evaluate_filter_stack(&out, std::slice::from_ref(filter));
                }
            }
        }
        out
    }
}

fn multiply_mask(dst: &mut PaintTexture, src: &PaintTexture) {
    let len = dst.data.len().min(src.data.len());
    dst.data[..len]
        .par_iter_mut()
        .zip(src.data[..len].par_iter())
        .for_each(|(d, s)| {
            let v = ((d[0] as u16 * s[0] as u16) / 255) as u8;
            *d = [v, v, v, 255];
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter_stack::LayerFilterKind;

    #[test]
    fn test_mask_stack_should_compose_fill_and_invert_filter() {
        let stack = MaskStack {
            nodes: vec![
                MaskStackNode::Fill(200),
                MaskStackNode::Filter(LayerFilterNode {
                    enabled: true,
                    kind: LayerFilterKind::Invert,
                }),
            ],
        };
        let out = stack.evaluate(16, 16, None, &HashMap::new());
        assert_eq!(out.get_pixel(0, 0)[0], 55);
    }
}
