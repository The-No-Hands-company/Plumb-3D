//! Animation Action — named F-Curve clips with Bezier handle interpolation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FcurveHandleKind {
    Auto,
    AutoClamped,
    Vector,
    Free,
    Aligned,
}

/// A single keyframe point on an F-Curve, stored with its Bezier handles.
/// `co` = [frame, value]; handles are in the same 2D (frame, value) space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BezierPoint2d {
    pub co: [f32; 2],
    pub handle_left: [f32; 2],
    pub handle_right: [f32; 2],
    pub handle_kind: FcurveHandleKind,
}

impl BezierPoint2d {
    #[must_use]
    pub fn new(frame: f32, value: f32) -> Self {
        Self {
            co: [frame, value],
            handle_left: [frame - 1.0, value],
            handle_right: [frame + 1.0, value],
            handle_kind: FcurveHandleKind::Auto,
        }
    }

    #[must_use]
    pub fn with_handles(
        frame: f32,
        value: f32,
        left: [f32; 2],
        right: [f32; 2],
    ) -> Self {
        Self {
            co: [frame, value],
            handle_left: left,
            handle_right: right,
            handle_kind: FcurveHandleKind::Free,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExtrapolationMode {
    Constant,
    Linear,
    Cyclic,
}

/// A single animated channel: maps frame → value via cubic Bezier segments.
/// Corresponds to Blender's F-Curve.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fcurve {
    pub data_path: String,
    pub array_index: u32,
    pub points: Vec<BezierPoint2d>,
    pub extrapolation: ExtrapolationMode,
    pub muted: bool,
    pub locked: bool,
}

impl Fcurve {
    #[must_use]
    pub fn new(data_path: impl Into<String>, array_index: u32) -> Self {
        Self {
            data_path: data_path.into(),
            array_index,
            points: Vec::new(),
            extrapolation: ExtrapolationMode::Constant,
            muted: false,
            locked: false,
        }
    }

    pub fn add_keyframe(&mut self, frame: f32, value: f32) {
        let pt = BezierPoint2d::new(frame, value);
        let idx = self.points.partition_point(|p| p.co[0] < frame);
        if idx < self.points.len() && (self.points[idx].co[0] - frame).abs() < 1e-5 {
            self.points[idx] = pt;
        } else {
            self.points.insert(idx, pt);
        }
    }

    /// Evaluates the F-Curve at the given frame using cubic Bezier interpolation.
    #[must_use]
    pub fn evaluate(&self, frame: f32) -> f32 {
        if self.muted || self.points.is_empty() {
            return 0.0;
        }
        if self.points.len() == 1 {
            return self.points[0].co[1];
        }

        let first = &self.points[0];
        let last = &self.points[self.points.len() - 1];

        if frame <= first.co[0] {
            return self.extrapolate_left(frame);
        }
        if frame >= last.co[0] {
            return self.extrapolate_right(frame);
        }

        self.evaluate_in_range(frame)
    }

    fn extrapolate_left(&self, frame: f32) -> f32 {
        let first = &self.points[0];
        match self.extrapolation {
            ExtrapolationMode::Constant => first.co[1],
            ExtrapolationMode::Linear => {
                let dx = first.co[0] - first.handle_left[0];
                if dx.abs() < 1e-6 {
                    return first.co[1];
                }
                let slope = (first.co[1] - first.handle_left[1]) / dx;
                first.co[1] + slope * (frame - first.co[0])
            }
            ExtrapolationMode::Cyclic => {
                let last = &self.points[self.points.len() - 1];
                let range = last.co[0] - first.co[0];
                if range < 1e-6 {
                    return first.co[1];
                }
                let f = ((frame - first.co[0]) % range + range) % range + first.co[0];
                self.evaluate_in_range(f)
            }
        }
    }

    fn extrapolate_right(&self, frame: f32) -> f32 {
        let last = &self.points[self.points.len() - 1];
        let first = &self.points[0];
        match self.extrapolation {
            ExtrapolationMode::Constant => last.co[1],
            ExtrapolationMode::Linear => {
                let dx = last.handle_right[0] - last.co[0];
                if dx.abs() < 1e-6 {
                    return last.co[1];
                }
                let slope = (last.handle_right[1] - last.co[1]) / dx;
                last.co[1] + slope * (frame - last.co[0])
            }
            ExtrapolationMode::Cyclic => {
                let range = last.co[0] - first.co[0];
                if range < 1e-6 {
                    return last.co[1];
                }
                let f = ((frame - first.co[0]) % range + range) % range + first.co[0];
                self.evaluate_in_range(f)
            }
        }
    }

    fn evaluate_in_range(&self, frame: f32) -> f32 {
        let seg = self
            .points
            .partition_point(|p| p.co[0] <= frame)
            .saturating_sub(1)
            .min(self.points.len() - 2);

        let p0 = &self.points[seg];
        let p1 = &self.points[seg + 1];

        let t = bezier_find_t(
            p0.co[0],
            p0.handle_right[0],
            p1.handle_left[0],
            p1.co[0],
            frame,
        );
        bezier_eval_y(
            p0.co[1],
            p0.handle_right[1],
            p1.handle_left[1],
            p1.co[1],
            t,
        )
    }
}

fn bezier_find_t(x0: f32, x1: f32, x2: f32, x3: f32, x: f32) -> f32 {
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for _ in 0..32 {
        let mid = (lo + hi) * 0.5;
        if bezier_eval_x(x0, x1, x2, x3, mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
}

fn bezier_eval_x(x0: f32, x1: f32, x2: f32, x3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u * u * u * x0 + 3.0 * u * u * t * x1 + 3.0 * u * t * t * x2 + t * t * t * x3
}

fn bezier_eval_y(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u * u * u * y0 + 3.0 * u * u * t * y1 + 3.0 * u * t * t * y2 + t * t * t * y3
}

/// Named animation clip containing one or more F-Curves. Corresponds to Blender's Action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub name: String,
    pub fcurves: Vec<Fcurve>,
    pub frame_start: f32,
    pub frame_end: f32,
}

impl Action {
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            fcurves: Vec::new(),
            frame_start: 1.0,
            frame_end: 250.0,
        }
    }

    pub fn add_fcurve(&mut self, fcurve: Fcurve) {
        self.fcurves.push(fcurve);
    }

    #[must_use]
    pub fn get_fcurve(&self, data_path: &str, array_index: u32) -> Option<&Fcurve> {
        self.fcurves
            .iter()
            .find(|f| f.data_path == data_path && f.array_index == array_index)
    }

    #[must_use]
    pub fn get_fcurve_mut(&mut self, data_path: &str, array_index: u32) -> Option<&mut Fcurve> {
        self.fcurves
            .iter_mut()
            .find(|f| f.data_path == data_path && f.array_index == array_index)
    }

    /// Returns all (data_path, array_index, value) evaluated at `frame` for non-muted curves.
    #[must_use]
    pub fn evaluate(&self, frame: f32) -> Vec<(&str, u32, f32)> {
        self.fcurves
            .iter()
            .filter(|f| !f.muted)
            .map(|f| (f.data_path.as_str(), f.array_index, f.evaluate(frame)))
            .collect()
    }
}

/// Per-scene library of named Actions, indexed by position.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActionLibrary {
    pub actions: Vec<Action>,
}

impl ActionLibrary {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an action and returns its index.
    pub fn add(&mut self, action: Action) -> usize {
        let idx = self.actions.len();
        self.actions.push(action);
        idx
    }

    #[must_use]
    pub fn get(&self, index: usize) -> Option<&Action> {
        self.actions.get(index)
    }

    #[must_use]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Action> {
        self.actions.get_mut(index)
    }

    #[must_use]
    pub fn get_by_name(&self, name: &str) -> Option<&Action> {
        self.actions.iter().find(|a| a.name == name)
    }

    pub fn remove(&mut self, index: usize) {
        if index < self.actions.len() {
            self.actions.remove(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fcurve_evaluate_when_single_key_should_return_constant() {
        let mut fc = Fcurve::new("location", 0);
        fc.add_keyframe(1.0, 5.0);
        assert!((fc.evaluate(1.0) - 5.0).abs() < 1e-4);
        assert!((fc.evaluate(50.0) - 5.0).abs() < 1e-4);
    }

    #[test]
    fn test_fcurve_evaluate_when_two_keys_should_interpolate_between() {
        let mut fc = Fcurve::new("location", 0);
        fc.add_keyframe(0.0, 0.0);
        fc.add_keyframe(10.0, 10.0);
        let v = fc.evaluate(5.0);
        assert!(v > 0.0 && v < 10.0, "expected interpolated value, got {v}");
    }

    #[test]
    fn test_fcurve_add_keyframe_when_duplicate_frame_should_replace() {
        let mut fc = Fcurve::new("scale", 1);
        fc.add_keyframe(5.0, 1.0);
        fc.add_keyframe(5.0, 3.0);
        assert_eq!(fc.points.len(), 1);
        assert!((fc.points[0].co[1] - 3.0).abs() < 1e-5);
    }

    #[test]
    fn test_action_library_add_get_by_name() {
        let mut lib = ActionLibrary::new();
        lib.add(Action::new("Walk"));
        lib.add(Action::new("Run"));
        assert_eq!(lib.get_by_name("Walk").unwrap().name, "Walk");
        assert_eq!(lib.actions.len(), 2);
    }
}
