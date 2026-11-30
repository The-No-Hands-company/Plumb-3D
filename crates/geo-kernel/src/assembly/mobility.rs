//! Assembly Kinematic Mobility & Grübler-Kutzbach Criterion
//!
//! Evaluates global degrees of freedom (DOFs) for multi-body mechanical assemblies:
//! - Analytical Grübler-Kutzbach spatial criterion: M = 6(N - Ng) - sum(6 - f_i)
//! - Identifies movable mechanisms, isostatic rigid structures, and hyperstatic over-constraints.
//! - Diagnoses per-component unconstrained translational and rotational axes.

use serde::{Deserialize, Serialize};

use super::mate::KinematicMate;
use super::solver::AssemblySolver;

/// Global classification of an assembly's kinematic mobility
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MobilityClassification {
    /// Movable mechanism with M independent degrees of freedom (M > 0)
    Mechanism { degrees_of_freedom: usize },
    /// Statically determinate isostatic structure (M == 0)
    IsostaticStructure,
    /// Over-constrained hyperstatic assembly with redundant constraints (M < 0)
    OverConstrained { redundant_constraints: usize },
}

impl MobilityClassification {
    pub fn display_summary(&self) -> String {
        match *self {
            Self::Mechanism { degrees_of_freedom } => {
                format!(
                    "Movable Mechanism ({} Degree{} of Freedom)",
                    degrees_of_freedom,
                    if degrees_of_freedom == 1 { "" } else { "s" }
                )
            }
            Self::IsostaticStructure => {
                "Statically Determinate Structure (0 DOFs, Exactly Constrained)".into()
            }
            Self::OverConstrained {
                redundant_constraints,
            } => {
                format!(
                    "Over-Constrained Assembly ({} Redundant Constraint{})",
                    redundant_constraints,
                    if redundant_constraints == 1 { "" } else { "s" }
                )
            }
        }
    }
}

/// Detailed per-body kinematic degree-of-freedom report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BodyKinematicStatus {
    pub body_id: usize,
    pub name: String,
    pub is_grounded: bool,
    pub translation_dof: u8,
    pub rotation_dof: u8,
    pub total_dof: u8,
}

/// Comprehensive Kinematic Mobility Analysis Report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyMobilityReport {
    /// Total number of participating bodies (N)
    pub body_count: usize,
    /// Number of grounded / anchored bodies (Ng)
    pub grounded_body_count: usize,
    /// Total number of active kinematic joints (J)
    pub joint_count: usize,
    /// Calculated spatial mobility (M)
    pub calculated_mobility: i32,
    /// Classification (Mechanism, Isostatic, or OverConstrained)
    pub classification: MobilityClassification,
    /// Per-component kinematic status breakdown
    pub body_statuses: Vec<BodyKinematicStatus>,
    /// Diagnostic warnings and observations
    pub diagnostics: Vec<String>,
}

/// Analyze an assembly using the 3D Spatial Grübler-Kutzbach criterion
pub fn analyze_assembly_mobility(solver: &AssemblySolver) -> AssemblyMobilityReport {
    let n = solver.bodies.len();
    let n_g = solver.bodies.iter().filter(|b| b.is_grounded).count();
    let active_mates: Vec<&KinematicMate> = solver.mates.iter().filter(|m| m.enabled).collect();
    let j = active_mates.len();

    let mut diagnostics = Vec::new();

    if n == 0 {
        return AssemblyMobilityReport {
            body_count: 0,
            grounded_body_count: 0,
            joint_count: 0,
            calculated_mobility: 0,
            classification: MobilityClassification::IsostaticStructure,
            body_statuses: Vec::new(),
            diagnostics: vec!["No components in assembly.".into()],
        };
    }

    if n_g == 0 {
        diagnostics.push(
            "NOTICE: No grounded anchor component in assembly (free-floating mechanism).".into(),
        );
    }

    // Sum of constraint equations imposed by active kinematic joints:
    // c_i = 6 - f_i
    let mut total_joint_constraints = 0i32;
    for mate in &active_mates {
        let (t_dof, r_dof) = mate.unconstrained_dof();
        let f_i = (t_dof + r_dof) as i32;
        let c_i = 6 - f_i;
        total_joint_constraints += c_i;
    }

    // Ungrounded bodies each provide 6 spatial DOFs
    let ungrounded_count = n.saturating_sub(n_g) as i32;
    let initial_dofs = 6 * ungrounded_count;
    let mobility_m = initial_dofs - total_joint_constraints;

    let classification = if mobility_m > 0 {
        MobilityClassification::Mechanism {
            degrees_of_freedom: mobility_m as usize,
        }
    } else if mobility_m == 0 {
        MobilityClassification::IsostaticStructure
    } else {
        MobilityClassification::OverConstrained {
            redundant_constraints: (-mobility_m) as usize,
        }
    };

    // Build per-body status breakdown
    let mut body_statuses = Vec::new();
    for body in &solver.bodies {
        let total = if body.is_grounded {
            0
        } else {
            body.translation_dof + body.rotation_dof
        };
        body_statuses.push(BodyKinematicStatus {
            body_id: body.id,
            name: body.name.clone(),
            is_grounded: body.is_grounded,
            translation_dof: if body.is_grounded {
                0
            } else {
                body.translation_dof
            },
            rotation_dof: if body.is_grounded {
                0
            } else {
                body.rotation_dof
            },
            total_dof: total,
        });
    }

    match classification {
        MobilityClassification::Mechanism { degrees_of_freedom } => {
            diagnostics.push(format!(
                "Assembly functions as a kinematic mechanism with {} independent degree(s) of freedom.",
                degrees_of_freedom
            ));
        }
        MobilityClassification::IsostaticStructure => {
            diagnostics.push(
                "Assembly is statically determinate (0 DOFs). No internal movement possible."
                    .into(),
            );
        }
        MobilityClassification::OverConstrained {
            redundant_constraints,
        } => {
            diagnostics.push(format!(
                "WARNING: Assembly is over-constrained with {} redundant constraint(s). May cause mechanical binding.",
                redundant_constraints
            ));
        }
    }

    AssemblyMobilityReport {
        body_count: n,
        grounded_body_count: n_g,
        joint_count: j,
        calculated_mobility: mobility_m,
        classification,
        body_statuses,
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assembly::mate::{MateConnector, MateType};
    use crate::assembly::solver::AssemblyBody;
    use core_math::{Transform, Vec3};

    #[test]
    fn test_isostatic_fixed_bracket() {
        let mut solver = AssemblySolver::new();
        solver.add_body(AssemblyBody::grounded(0, "Base", Transform::IDENTITY));
        solver.add_body(AssemblyBody::new(1, "Bracket", Transform::IDENTITY));

        let conn0 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        let conn1 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        solver.add_mate(KinematicMate::new(
            0,
            "FixedMate",
            0,
            conn0,
            1,
            conn1,
            MateType::Fixed,
        ));

        let report = analyze_assembly_mobility(&solver);
        assert_eq!(report.calculated_mobility, 0);
        assert_eq!(
            report.classification,
            MobilityClassification::IsostaticStructure
        );
    }

    #[test]
    fn test_revolute_1dof_mechanism() {
        let mut solver = AssemblySolver::new();
        solver.add_body(AssemblyBody::grounded(0, "Chassis", Transform::IDENTITY));
        solver.add_body(AssemblyBody::new(1, "Arm", Transform::IDENTITY));

        let conn0 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        let conn1 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        solver.add_mate(KinematicMate::new(
            0,
            "Hinge",
            0,
            conn0,
            1,
            conn1,
            MateType::Revolute { limits: None },
        ));

        let report = analyze_assembly_mobility(&solver);
        assert_eq!(report.calculated_mobility, 1);
        assert_eq!(
            report.classification,
            MobilityClassification::Mechanism {
                degrees_of_freedom: 1
            }
        );
    }

    #[test]
    fn test_overconstrained_structure() {
        let mut solver = AssemblySolver::new();
        solver.add_body(AssemblyBody::grounded(0, "Base", Transform::IDENTITY));
        solver.add_body(AssemblyBody::new(1, "Beam", Transform::IDENTITY));

        let conn0 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        let conn1 = MateConnector::new(Vec3::ZERO, Vec3::Z, Vec3::X);
        // Two fixed mates on the same body pair = 6 redundant constraints
        solver.add_mate(KinematicMate::new(
            0,
            "Fixed1",
            0,
            conn0,
            1,
            conn1,
            MateType::Fixed,
        ));
        solver.add_mate(KinematicMate::new(
            1,
            "Fixed2",
            0,
            conn0,
            1,
            conn1,
            MateType::Fixed,
        ));

        let report = analyze_assembly_mobility(&solver);
        assert_eq!(report.calculated_mobility, -6);
        assert_eq!(
            report.classification,
            MobilityClassification::OverConstrained {
                redundant_constraints: 6
            }
        );
    }
}
