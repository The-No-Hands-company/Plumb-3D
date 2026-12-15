//! Clean category grouping for Plumb CAD's 135+ parametric tools & calculators.

use super::CadToolTab;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CadCategory {
    SolidOps,
    GearsDrives,
    Hardware,
    SheetFrames,
    FluidThermal,
    AeroOptics,
    Calculators,
    All,
}

impl CadCategory {
    pub const ALL: [Self; 8] = [
        Self::SolidOps,
        Self::GearsDrives,
        Self::Hardware,
        Self::SheetFrames,
        Self::FluidThermal,
        Self::AeroOptics,
        Self::Calculators,
        Self::All,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SolidOps => "Solid Ops",
            Self::GearsDrives => "Gears & Drives",
            Self::Hardware => "Hardware",
            Self::SheetFrames => "Sheet & Frames",
            Self::FluidThermal => "Fluid & Thermal",
            Self::AeroOptics => "Aero & Optics",
            Self::Calculators => "Calculators",
            Self::All => "All",
        }
    }
}

#[must_use]
pub fn category_for_tab(tab: CadToolTab) -> CadCategory {
    use CadToolTab::*;
    match tab {
        Boolean | ChamferFillet | SplitBody | DraftExtrude | Revolve | SweepSketch | Pattern
        | Mirror | Shell | HoleWizard | RibBoss | SnapFit => CadCategory::SolidOps,

        SpurGear | Pulley | Rack | Worm | BevelBlank | SplineShaft | TimingPulley
        | ChainSprocket | WormGear | InternalRingGear | RatchetWheel | JawCoupling
        | StepPulley | HelicalGear | BevelGear | OldhamDisc | PlanetaryCarrier
        | FlexsplineCup | BallScrew | LinearCarriage | CycloidalPinWheel | CamLobe
        | GenevaWheel | ConveyorRoller | StepperMotor => CadCategory::GearsDrives,

        Fasteners | Bearing | ORing | HelixThread | BoltedFlange | KnurledKnob | SplitKeys
        | KeyedShaft | ShaftCoupler | HexSpacer | FlangedBushing | BellevilleSpring
        | ShaftCollar | CompressionSpring | RetainingRing | TorsionSpring | WaveSpring
        | TaperLockBush | CrossRollerRing | DeepGrooveBearing | PillowBlock | SteppedShaft
        | ClampingCollar | TSlotNut | ThumbScrew | SaddleClamp => CadCategory::Hardware,

        Weldment | Enclosure | EnclosureLid | LBracket | TSlotRail | NemaMount | DinRail
        | VentGrille | AngleGusset | RackEar | SplitTubeClamp | FlangedBracket | DinRailClip
        | SlottedChannel | GussetPlate | AluminumExtrusion | DinRailEnclosure
        | GripperFinger | SensorBracket | CableChainLink | IdlerBracket | DovetailSlide => {
            CadCategory::SheetFrames
        }

        PipeElbow | ParabolicDish | TaperedFunnel | Heatsink | DishedEndCap | PipeReducer
        | OrificePlate | HydraulicManifold | ButterflyValve | FinStack
        | CentrifugalImpeller | PneumaticCylinder | HoseBarb | VBlock
        | HeatSinkExtrusion => CadCategory::FluidThermal,

        VacuumFlange | OpticalPlate | LinearStage | OpticsMount | NacaWing | DroneMotorMount
        | PropellerSpinner | BulkheadFrame => CadCategory::AeroOptics,

        SpringRate | BearingLife | GearMesh | ShaftCriticalSpeed | PressFit | ThinWallVessel
        | PipeFlowLoss | LeadScrewCalc | SheetBendingCalc | VacuumCalc | PneumaticCalc
        | ShaftTorsionCalc | PressBrakeTonnage | HeatsinkThermalCalc | ServoTorqueCalc
        | WingLiftDragCalc | GearTrain | BeltDrive | SheetBend | IsoFits | TapDrill
        | BoltCircle | BoltTorque | BeamDeflection | FeedsSpeeds | MassInertia
        | OverhangCheck | PrintCost | SectionDxf | Bom => CadCategory::Calculators,
    }
}
