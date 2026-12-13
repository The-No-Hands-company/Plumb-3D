//! Lazy-mouse stroke stabilizer for crisp, jitter-free hand-painted lines.

/// Tracks a damped brush position pulled behind the pointer by a configurable leash radius.
#[derive(Debug, Clone, Copy)]
pub struct StrokeStabilizer {
    pub enabled: bool,
    pub leash_radius: f32,
    pub smoothing: f32,
    anchor: Option<[f32; 2]>,
}

impl Default for StrokeStabilizer {
    fn default() -> Self {
        Self {
            enabled: false,
            leash_radius: 0.04,
            smoothing: 0.55,
            anchor: None,
        }
    }
}

impl StrokeStabilizer {
    /// Clears the current leash anchor when a stroke begins or ends.
    pub fn reset(&mut self) {
        self.anchor = None;
    }

    /// Returns the active anchor point `(u, v)` if a stroke is in progress.
    #[must_use]
    pub const fn anchor(&self) -> Option<[f32; 2]> {
        self.anchor
    }

    /// Advances the stabilized brush coordinate toward `target`.
    /// Returns `Some([u, v])` when a dab should be stamped, or `None` while inside the leash dead-zone.
    pub fn update(&mut self, target: [f32; 2]) -> Option<[f32; 2]> {
        if !self.enabled {
            self.anchor = Some(target);
            return Some(target);
        }
        let Some(curr) = self.anchor else {
            self.anchor = Some(target);
            return Some(target);
        };
        let dx = target[0] - curr[0];
        let dy = target[1] - curr[1];
        let dist = (dx * dx + dy * dy).sqrt();
        let leash = self.leash_radius.max(0.002);
        if dist < leash {
            return None;
        }
        let factor = (1.0 - self.smoothing.clamp(0.0, 0.95)).clamp(0.05, 1.0);
        let step = ((dist - leash) * factor).min(dist);
        let nx = curr[0] + dx / dist * step;
        let ny = curr[1] + dy / dist * step;
        self.anchor = Some([nx, ny]);
        Some([nx, ny])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stabilizer_when_inside_leash_should_not_emit_dab() {
        let mut stab = StrokeStabilizer {
            enabled: true,
            leash_radius: 0.05,
            smoothing: 0.5,
            anchor: None,
        };
        assert_eq!(stab.update([0.5, 0.5]), Some([0.5, 0.5]));
        assert_eq!(stab.update([0.52, 0.5]), None);
        assert!(stab.update([0.70, 0.5]).is_some());
    }
}
