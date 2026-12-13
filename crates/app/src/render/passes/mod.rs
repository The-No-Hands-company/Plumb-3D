//! Viewport render pass execution and SDF uniform synchronization.

mod execute;
mod sdf_and_sync;

pub(super) use execute::{execute_passes, CurveGlyphData, FrameRenderBatch};
