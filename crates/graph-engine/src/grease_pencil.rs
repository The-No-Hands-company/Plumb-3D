//! Grease Pencil — 2D/3D stroke animation integrated into the 3D scene.
//!
//! Each `GpObject` holds a stack of `GpLayer`s, each carrying keyed `GpFrame`s
//! of `GpStroke` data. Strokes are rendered in screen space (2D overlay) or
//! anchored to world space (3D surface strokes).

/// A single point along a Grease Pencil stroke.
#[derive(Debug, Clone)]
pub struct GpPoint {
    /// World-space or screen-space position (Z = depth / 0 for 2D).
    pub position: [f32; 3],
    /// Stylus pressure [0, 1] — drives stroke width.
    pub pressure: f32,
    /// Stroke opacity at this point [0, 1].
    pub strength: f32,
}

impl GpPoint {
    pub fn new(position: [f32; 3], pressure: f32, strength: f32) -> Self {
        Self { position, pressure, strength }
    }
}

/// Stroke placement space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpSpaceType {
    /// Drawn directly in 2D screen space.
    Screen,
    /// Anchored to world-space geometry (surface snapping).
    Surface,
    /// Free-floating 3D world stroke.
    World,
}

/// One continuous brushstroke.
#[derive(Debug, Clone)]
pub struct GpStroke {
    pub points: Vec<GpPoint>,
    pub fill_color: [f32; 4],
    pub line_color: [f32; 4],
    /// Base line width in pixels (modulated per-point by pressure).
    pub line_width: f32,
    pub fill_opacity: f32,
    pub cyclic: bool,
    pub space_type: GpSpaceType,
}

impl GpStroke {
    pub fn new(line_color: [f32; 4]) -> Self {
        Self {
            points: Vec::new(),
            fill_color: [0.0, 0.0, 0.0, 0.0],
            line_color,
            line_width: 3.0,
            fill_opacity: 0.0,
            cyclic: false,
            space_type: GpSpaceType::Screen,
        }
    }

    pub fn add_point(&mut self, position: [f32; 3], pressure: f32, strength: f32) {
        self.points.push(GpPoint::new(position, pressure, strength));
    }

    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.points.len() >= 2
    }
}

/// A set of strokes at one keyframe number.
#[derive(Debug, Clone)]
pub struct GpFrame {
    pub frame_number: i32,
    pub strokes: Vec<GpStroke>,
}

impl GpFrame {
    pub fn new(frame_number: i32) -> Self {
        Self { frame_number, strokes: Vec::new() }
    }

    pub fn add_stroke(&mut self, stroke: GpStroke) {
        if stroke.is_valid() {
            self.strokes.push(stroke);
        }
    }
}

/// Blending mode for how a layer composites onto layers below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpBlendMode {
    Normal,
    Multiply,
    Add,
    Subtract,
    Overlay,
}

/// One animation layer holding frames across the timeline.
#[derive(Debug, Clone)]
pub struct GpLayer {
    pub name: String,
    pub frames: Vec<GpFrame>,
    pub blend_mode: GpBlendMode,
    pub opacity: f32,
    pub hide: bool,
    pub locked: bool,
    /// Tint color for this layer's strokes.
    pub tint_color: [f32; 4],
    /// How many frames before the current frame to ghost (onion skin).
    pub onion_frames_before: u32,
    /// How many frames after the current frame to ghost.
    pub onion_frames_after: u32,
    pub onion_enabled: bool,
}

impl GpLayer {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            frames: Vec::new(),
            blend_mode: GpBlendMode::Normal,
            opacity: 1.0,
            hide: false,
            locked: false,
            tint_color: [1.0, 1.0, 1.0, 1.0],
            onion_frames_before: 1,
            onion_frames_after: 0,
            onion_enabled: false,
        }
    }

    /// Insert a new keyframe, keeping frames sorted by frame number.
    pub fn add_keyframe(&mut self, frame_number: i32) -> usize {
        if let Some(idx) = self.frames.iter().position(|f| f.frame_number == frame_number) {
            return idx;
        }
        let idx = self.frames.partition_point(|f| f.frame_number < frame_number);
        self.frames.insert(idx, GpFrame::new(frame_number));
        idx
    }

    /// Return the frame at or before `frame`, None if none exists.
    #[must_use]
    pub fn get_frame_at(&self, frame: i32) -> Option<&GpFrame> {
        self.frames.iter().rev().find(|f| f.frame_number <= frame)
    }

    #[must_use]
    pub fn get_frame_at_mut(&mut self, frame: i32) -> Option<&mut GpFrame> {
        self.frames.iter_mut().rev().find(|f| f.frame_number <= frame)
    }
}

/// A complete Grease Pencil object — multi-layer 2D/3D stroke animation.
#[derive(Debug, Clone)]
pub struct GpObject {
    pub name: String,
    pub layers: Vec<GpLayer>,
    pub active_layer: usize,
    pub fps: f32,
    pub use_world_space: bool,
}

impl GpObject {
    pub fn new(name: impl Into<String>) -> Self {
        let mut obj = Self {
            name: name.into(),
            layers: Vec::new(),
            active_layer: 0,
            fps: 24.0,
            use_world_space: false,
        };
        obj.layers.push(GpLayer::new("Layer"));
        obj
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> usize {
        self.layers.push(GpLayer::new(name));
        self.layers.len() - 1
    }

    pub fn remove_layer(&mut self, idx: usize) {
        if self.layers.len() <= 1 {
            return;
        }
        self.layers.remove(idx);
        self.active_layer = self.active_layer.min(self.layers.len() - 1);
    }

    /// Get all visible layers and the frame data visible at `frame`.
    #[must_use]
    pub fn visible_frames_at(&self, frame: i32) -> Vec<(&GpLayer, &GpFrame)> {
        self.layers
            .iter()
            .filter(|l| !l.hide)
            .filter_map(|l| l.get_frame_at(frame).map(|f| (l, f)))
            .collect()
    }

    /// Collect onion-skin ghost frames around `frame` for a given layer
    /// (up to `onion_frames_before` preceding and `onion_frames_after` following keyframes).
    #[must_use]
    pub fn onion_frames(&self, layer_idx: usize, current_frame: i32) -> Vec<(i32, f32, bool)> {
        let Some(layer) = self.layers.get(layer_idx) else { return Vec::new() };
        if !layer.onion_enabled { return Vec::new(); }
        let mut result = Vec::new();
        let before: Vec<i32> = layer
            .frames
            .iter()
            .filter(|f| f.frame_number < current_frame)
            .map(|f| f.frame_number)
            .rev()
            .take(layer.onion_frames_before as usize)
            .collect();
        for (i, fn_num) in before.into_iter().enumerate() {
            let alpha = 1.0 - (i as f32 + 1.0) / (layer.onion_frames_before as f32 + 1.0);
            result.push((fn_num, alpha, false));
        }
        let after: Vec<i32> = layer
            .frames
            .iter()
            .filter(|f| f.frame_number > current_frame)
            .map(|f| f.frame_number)
            .take(layer.onion_frames_after as usize)
            .collect();
        for (i, fn_num) in after.into_iter().enumerate() {
            let alpha = 1.0 - (i as f32 + 1.0) / (layer.onion_frames_after as f32 + 1.0);
            result.push((fn_num, alpha, true));
        }
        result
    }
}

/// Per-scene registry of all Grease Pencil objects.
#[derive(Debug, Clone, Default)]
pub struct GpRegistry {
    pub objects: Vec<GpObject>,
    pub active: Option<usize>,
}

impl GpRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, obj: GpObject) -> usize {
        self.objects.push(obj);
        self.active = Some(self.objects.len() - 1);
        self.objects.len() - 1
    }

    pub fn remove(&mut self, idx: usize) {
        self.objects.remove(idx);
        self.active = self.active.and_then(|a| if a >= self.objects.len() {
            self.objects.len().checked_sub(1)
        } else {
            Some(a)
        });
    }

    #[must_use]
    pub fn get_active(&self) -> Option<&GpObject> {
        self.active.and_then(|i| self.objects.get(i))
    }

    pub fn get_active_mut(&mut self) -> Option<&mut GpObject> {
        self.active.and_then(|i| self.objects.get_mut(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_keyframe_ordering() {
        let mut layer = GpLayer::new("Test");
        layer.add_keyframe(10);
        layer.add_keyframe(1);
        layer.add_keyframe(5);
        assert_eq!(layer.frames[0].frame_number, 1);
        assert_eq!(layer.frames[1].frame_number, 5);
        assert_eq!(layer.frames[2].frame_number, 10);
    }

    #[test]
    fn test_get_frame_at_returns_closest_before() {
        let mut layer = GpLayer::new("Test");
        layer.add_keyframe(0);
        layer.add_keyframe(10);
        assert_eq!(layer.get_frame_at(7).map(|f| f.frame_number), Some(0));
        assert_eq!(layer.get_frame_at(10).map(|f| f.frame_number), Some(10));
        assert!(layer.get_frame_at(-1).is_none());
    }

    #[test]
    fn test_onion_skin_ghost_frames() {
        let mut obj = GpObject::new("GP");
        let li = obj.active_layer;
        obj.layers[li].onion_enabled = true;
        obj.layers[li].onion_frames_before = 1;
        obj.layers[li].onion_frames_after = 1;
        for f in [1, 5, 10, 15] { obj.layers[li].add_keyframe(f); }
        let ghosts = obj.onion_frames(li, 10);
        let frames: Vec<i32> = ghosts.iter().map(|(f, _, _)| *f).collect();
        assert!(frames.contains(&5));
        assert!(frames.contains(&15));
        assert!(!frames.contains(&1));
    }
}
