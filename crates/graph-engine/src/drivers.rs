//! Procedural Property Drivers (`DriverRegistry`) for SceneNode transforms.

use crate::{NodeId, SceneGraph};
use serde::{Deserialize, Serialize};

/// Driven transform channel on a target `SceneNode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DriverChannel {
    PosX,
    PosY,
    PosZ,
    RotX,
    RotY,
    RotZ,
    ScaleUniform,
}

/// Parametric expression driving a `DriverChannel`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DriverExpr {
    /// `amplitude * sin(time * frequency + phase) + offset`
    SinTime {
        frequency: f32,
        amplitude: f32,
        phase: f32,
        offset: f32,
    },
    /// Copies `source_channel` from `source_node` multiplied by `scale + offset`.
    CopySource {
        source_node: NodeId,
        source_channel: DriverChannel,
        scale: f32,
        offset: f32,
    },
    /// Constant value regardless of time.
    Constant { value: f32 },
    /// `time * rate + offset` — linearly increasing over simulation time.
    LinearRamp { rate: f32, offset: f32 },
    /// Triangular bounce: `amplitude * (1 - 2 * |fract(time / period) - 0.5|)`
    PingPong { period: f32, amplitude: f32, offset: f32 },
}

/// Single property driver binding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyDriver {
    pub target_node: NodeId,
    pub target_channel: DriverChannel,
    pub expr: DriverExpr,
    pub enabled: bool,
}

/// Evaluates procedural property drivers across a `SceneGraph`.
#[derive(Debug, Clone, Default)]
pub struct DriverRegistry {
    pub drivers: Vec<PropertyDriver>,
}

impl DriverRegistry {
    pub fn add_driver(&mut self, driver: PropertyDriver) {
        self.drivers.push(driver);
    }

    pub fn evaluate(&self, scene: &mut SceneGraph, time_sec: f32) {
        for drv in &self.drivers {
            if !drv.enabled {
                continue;
            }
            let val = match drv.expr {
                DriverExpr::SinTime {
                    frequency,
                    amplitude,
                    phase,
                    offset,
                } => amplitude * (time_sec * frequency + phase).sin() + offset,
                DriverExpr::Constant { value } => value,
                DriverExpr::LinearRamp { rate, offset } => time_sec * rate + offset,
                DriverExpr::PingPong { period, amplitude, offset } => {
                    let t = (time_sec / period.max(1e-4)).fract();
                    amplitude * (1.0 - 2.0 * (t - 0.5).abs()) + offset
                }
                DriverExpr::CopySource {
                    source_node,
                    source_channel,
                    scale,
                    offset,
                } => {
                    let Some(src) = scene.nodes.get(source_node) else {
                        continue;
                    };
                    let raw = match source_channel {
                        DriverChannel::PosX => src.local_transform.translation.x,
                        DriverChannel::PosY => src.local_transform.translation.y,
                        DriverChannel::PosZ => src.local_transform.translation.z,
                        DriverChannel::ScaleUniform => src.local_transform.scale.x,
                        DriverChannel::RotX | DriverChannel::RotY | DriverChannel::RotZ => {
                            let (rx, ry, rz) =
                                src.local_transform.rotation.to_euler(core_math::EulerRot::XYZ);
                            match source_channel {
                                DriverChannel::RotX => rx,
                                DriverChannel::RotY => ry,
                                _ => rz,
                            }
                        }
                    };
                    raw * scale + offset
                }
            };
            if !val.is_finite() {
                continue;
            }
            let Some(node) = scene.nodes.get_mut(drv.target_node) else {
                continue;
            };
            match drv.target_channel {
                DriverChannel::PosX => node.local_transform.translation.x = val,
                DriverChannel::PosY => node.local_transform.translation.y = val,
                DriverChannel::PosZ => node.local_transform.translation.z = val,
                DriverChannel::ScaleUniform => {
                    node.local_transform.scale = core_math::Vec3::splat(val.max(1e-4));
                }
                DriverChannel::RotX | DriverChannel::RotY | DriverChannel::RotZ => {
                    let (mut rx, mut ry, mut rz) =
                        node.local_transform.rotation.to_euler(core_math::EulerRot::XYZ);
                    match drv.target_channel {
                        DriverChannel::RotX => rx = val,
                        DriverChannel::RotY => ry = val,
                        _ => rz = val,
                    }
                    node.local_transform.rotation =
                        core_math::Quat::from_euler(core_math::EulerRot::XYZ, rx, ry, rz);
                }
            }
            scene.mark_dirty(drv.target_node);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SceneNode;

    #[test]
    fn test_driver_registry_when_sin_time_should_drive_translation_y() {
        let mut scene = SceneGraph::new();
        let id = scene.add_node(SceneNode::new_transform("Driven", core_math::Transform::IDENTITY));
        let mut reg = DriverRegistry::default();
        reg.add_driver(PropertyDriver {
            target_node: id,
            target_channel: DriverChannel::PosY,
            expr: DriverExpr::SinTime {
                frequency: 1.0,
                amplitude: 2.0,
                phase: 0.0,
                offset: 1.0,
            },
            enabled: true,
        });
        reg.evaluate(&mut scene, std::f32::consts::FRAC_PI_2);
        let y = scene.nodes[id].local_transform.translation.y;
        assert!((y - 3.0).abs() < 1e-4);
    }
}
