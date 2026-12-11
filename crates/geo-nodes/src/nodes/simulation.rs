use crate::types::{NodeGraphError, SocketValue};

// ── Simulation Zone ───────────────────────────────────────────────────────────

/// Input boundary of a Simulation Zone.
///
/// Passes geometry and state through on the first frame; on subsequent frames
/// it passes the previous zone output back as input (time-integrated feedback).
pub struct SimulationInputNode;

impl SimulationInputNode {
    /// Executes the simulation input boundary.
    ///
    /// `geometry` — the upstream geometry socket value.
    /// `is_first_frame` — when true, initialises state from upstream geometry.
    /// `previous_state` — the geometry emitted by `SimulationOutputNode` on the
    ///   previous frame; ignored on the first frame.
    pub fn execute(
        geometry: SocketValue,
        is_first_frame: bool,
        previous_state: Option<SocketValue>,
    ) -> Result<SocketValue, NodeGraphError> {
        if is_first_frame {
            Ok(geometry)
        } else {
            Ok(previous_state.unwrap_or(geometry))
        }
    }
}

/// Output boundary of a Simulation Zone.
///
/// Stores the computed geometry as the new simulation state for the next frame.
pub struct SimulationOutputNode;

impl SimulationOutputNode {
    /// Accepts the geometry produced inside the zone and returns it both as the
    /// zone's visual output and as the state to feed back into the next
    /// `SimulationInputNode`.
    pub fn execute(geometry: SocketValue) -> Result<(SocketValue, SocketValue), NodeGraphError> {
        // (zone output geometry, state to carry to next frame)
        Ok((geometry.clone(), geometry))
    }
}

// ── Repeat Zone ───────────────────────────────────────────────────────────────

/// Input boundary of a Repeat Zone.
///
/// Passes the initial geometry in on the first iteration.
pub struct RepeatInputNode;

impl RepeatInputNode {
    pub fn execute(
        geometry: SocketValue,
        iteration: u32,
        initial: &SocketValue,
    ) -> Result<SocketValue, NodeGraphError> {
        if iteration == 0 {
            Ok(initial.clone())
        } else {
            Ok(geometry)
        }
    }
}

/// Output boundary of a Repeat Zone.
///
/// When called for the last iteration, the geometry is passed through as the
/// final output.  For earlier iterations, the output feeds back as the next
/// iteration's `RepeatInputNode` geometry.
pub struct RepeatOutputNode;

impl RepeatOutputNode {
    /// `iterations` — total repeat count.
    /// Returns `(pass_through, is_done)`.
    pub fn execute(
        geometry: SocketValue,
        current_iteration: u32,
        iterations: u32,
    ) -> Result<(SocketValue, bool), NodeGraphError> {
        if iterations == 0 {
            return Err(NodeGraphError::ExecutionError("RepeatZone iterations must be >= 1".into()));
        }
        let is_done = current_iteration + 1 >= iterations;
        Ok((geometry, is_done))
    }
}

// ── Simulation State Cache ────────────────────────────────────────────────────

/// Lightweight per-zone simulation state cache stored in the graph evaluator.
///
/// Each `SimulationZone` is keyed by a stable `zone_id` assigned at graph
/// construction time.  The cache persists across frame evaluations so that
/// `SimulationInputNode` can retrieve the previous frame's output.
#[derive(Default)]
pub struct SimulationStateCache {
    states: std::collections::HashMap<u64, SocketValue>,
}

impl SimulationStateCache {
    pub fn store(&mut self, zone_id: u64, state: SocketValue) {
        self.states.insert(zone_id, state);
    }

    pub fn retrieve(&self, zone_id: u64) -> Option<&SocketValue> {
        self.states.get(&zone_id)
    }

    pub fn clear(&mut self) {
        self.states.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simulation_input_first_frame_passes_upstream() {
        let geo = SocketValue::Float(1.0);
        let result = SimulationInputNode::execute(geo.clone(), true, None).unwrap();
        assert!(matches!(result, SocketValue::Float(_)));
    }

    #[test]
    fn test_simulation_input_subsequent_frame_uses_previous_state() {
        let upstream = SocketValue::Float(1.0);
        let prev = SocketValue::Float(99.0);
        let result = SimulationInputNode::execute(upstream, false, Some(prev)).unwrap();
        assert!(matches!(result, SocketValue::Float(v) if (v - 99.0).abs() < 1e-6));
    }

    #[test]
    fn test_repeat_zone_terminates() {
        let geo = SocketValue::Float(0.0);
        let (_, done) = RepeatOutputNode::execute(geo, 2, 3).unwrap();
        assert!(!done);
        let geo2 = SocketValue::Float(0.0);
        let (_, done2) = RepeatOutputNode::execute(geo2, 2, 3).unwrap();
        assert!(!done2);
        let geo3 = SocketValue::Float(0.0);
        let (_, done3) = RepeatOutputNode::execute(geo3, 3, 4).unwrap();
        assert!(done3);
    }
}
