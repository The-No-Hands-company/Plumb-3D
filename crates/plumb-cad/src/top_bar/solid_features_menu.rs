//! Solid Features dropdown menu for Plumb CAD.

use crate::cad_tools::{open_cad_tool_tab, CadToolTab};

pub(super) fn draw_solid_features_menu(ui: &mut egui::Ui) {
                ui.menu_button("Solid Features", |ui| {
                    if ui.button("CSG Boolean (Union / Subtract / Intersect)...").clicked() {
                        open_cad_tool_tab(CadToolTab::Boolean);
                        ui.close_menu();
                    }
                    if ui.button("Chamfer & Fillet Sharp Edges...").clicked() {
                        open_cad_tool_tab(CadToolTab::ChamferFillet);
                        ui.close_menu();
                    }
                    if ui.button("Split Body by Plane...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitBody);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Alignment Keys & Pins...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitKeys);
                        ui.close_menu();
                    }
                    if ui.button("Extrude 2D Sketch with Draft Angle...").clicked() {
                        open_cad_tool_tab(CadToolTab::DraftExtrude);
                        ui.close_menu();
                    }
                    if ui.button("Revolve 2D Sketch...").clicked() {
                        open_cad_tool_tab(CadToolTab::Revolve);
                        ui.close_menu();
                    }
                    if ui.button("Sweep 2D Sketch Along Path...").clicked() {
                        open_cad_tool_tab(CadToolTab::SweepSketch);
                        ui.close_menu();
                    }
                    if ui.button("Linear & Circular Pattern...").clicked() {
                        open_cad_tool_tab(CadToolTab::Pattern);
                        ui.close_menu();
                    }
                    if ui.button("Mirror Body Across Plane...").clicked() {
                        open_cad_tool_tab(CadToolTab::Mirror);
                        ui.close_menu();
                    }
                    if ui.button("Shell / Hollow Solid...").clicked() {
                        open_cad_tool_tab(CadToolTab::Shell);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Hole Wizard (ISO Counterbore / Countersink)...").clicked() {
                        open_cad_tool_tab(CadToolTab::HoleWizard);
                        ui.close_menu();
                    }
                    if ui.button("ISO Standard Fasteners (Bolt / Nut / Washer)...").clicked() {
                        open_cad_tool_tab(CadToolTab::Fasteners);
                        ui.close_menu();
                    }
                    if ui.button("Parametric Spur Gear...").clicked() {
                        open_cad_tool_tab(CadToolTab::SpurGear);
                        ui.close_menu();
                    }
                    if ui.button("Flanged Timing Pulley...").clicked() {
                        open_cad_tool_tab(CadToolTab::Pulley);
                        ui.close_menu();
                    }
                    if ui.button("ISO Deep-Groove Ball Bearing...").clicked() {
                        open_cad_tool_tab(CadToolTab::Bearing);
                        ui.close_menu();
                    }
                    if ui.button("Toroidal O-Ring / Gasket Seal...").clicked() {
                        open_cad_tool_tab(CadToolTab::ORing);
                        ui.close_menu();
                    }
                    if ui.button("Cantilever Snap-Fit Hook...").clicked() {
                        open_cad_tool_tab(CadToolTab::SnapFit);
                        ui.close_menu();
                    }
                    if ui.button("Finned Thermal Heatsink...").clicked() {
                        open_cad_tool_tab(CadToolTab::Heatsink);
                        ui.close_menu();
                    }
                    if ui.button("Project Enclosure Box...").clicked() {
                        open_cad_tool_tab(CadToolTab::Enclosure);
                        ui.close_menu();
                    }
                    if ui.button("Lipped Enclosure Lid...").clicked() {
                        open_cad_tool_tab(CadToolTab::EnclosureLid);
                        ui.close_menu();
                    }
                    if ui.button("Stepped Keyed Drive Shaft...").clicked() {
                        open_cad_tool_tab(CadToolTab::KeyedShaft);
                        ui.close_menu();
                    }
                    if ui.button("Rigid Shaft Coupler...").clicked() {
                        open_cad_tool_tab(CadToolTab::ShaftCoupler);
                        ui.close_menu();
                    }
                    if ui.button("Mounting L-Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::LBracket);
                        ui.close_menu();
                    }
                    if ui.button("Aluminum T-Slot Extrusion Rail...").clicked() {
                        open_cad_tool_tab(CadToolTab::TSlotRail);
                        ui.close_menu();
                    }
                    if ui.button("NEMA Stepper Motor Mount...").clicked() {
                        open_cad_tool_tab(CadToolTab::NemaMount);
                        ui.close_menu();
                    }
                    if ui.button("Pipe / Conduit Saddle Clamp...").clicked() {
                        open_cad_tool_tab(CadToolTab::SaddleClamp);
                        ui.close_menu();
                    }
                    if ui.button("Hex Standoff Spacer...").clicked() {
                        open_cad_tool_tab(CadToolTab::HexSpacer);
                        ui.close_menu();
                    }
                    if ui.button("DIN-35 Top-Hat Rail...").clicked() {
                        open_cad_tool_tab(CadToolTab::DinRail);
                        ui.close_menu();
                    }
                    if ui.button("Flanged Sleeve Bushing...").clicked() {
                        open_cad_tool_tab(CadToolTab::FlangedBushing);
                        ui.close_menu();
                    }
                    if ui.button("Parabolic Reflector Dish...").clicked() {
                        open_cad_tool_tab(CadToolTab::ParabolicDish);
                        ui.close_menu();
                    }
                    if ui.button("Belleville Disc Spring...").clicked() {
                        open_cad_tool_tab(CadToolTab::BellevilleSpring);
                        ui.close_menu();
                    }
                    if ui.button("Rotary Cam Lobe...").clicked() {
                        open_cad_tool_tab(CadToolTab::CamLobe);
                        ui.close_menu();
                    }
                    if ui.button("Perforated Vent Grille Plate...").clicked() {
                        open_cad_tool_tab(CadToolTab::VentGrille);
                        ui.close_menu();
                    }
                    if ui.button("Shaft Collar (Set Screw)...").clicked() {
                        open_cad_tool_tab(CadToolTab::ShaftCollar);
                        ui.close_menu();
                    }
                    if ui.button("Geneva Indexing Wheel...").clicked() {
                        open_cad_tool_tab(CadToolTab::GenevaWheel);
                        ui.close_menu();
                    }
                    if ui.button("Tapered Funnel / Reducer...").clicked() {
                        open_cad_tool_tab(CadToolTab::TaperedFunnel);
                        ui.close_menu();
                    }
                    if ui.button("Structural Gusset Rib & Mounting Boss...").clicked() {
                        open_cad_tool_tab(CadToolTab::RibBoss);
                        ui.close_menu();
                    }
                    if ui.button("Helical Coil / ISO Screw Thread...").clicked() {
                        open_cad_tool_tab(CadToolTab::HelixThread);
                        ui.close_menu();
                    }
                    if ui.button("Structural Weldment & Pipe Beams...").clicked() {
                        open_cad_tool_tab(CadToolTab::Weldment);
                        ui.close_menu();
                    }
                    if ui.button("Curved Pipe Elbow / Bend...").clicked() {
                        open_cad_tool_tab(CadToolTab::PipeElbow);
                        ui.close_menu();
                    }
                    if ui.button("Bolted Pipe Flange...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltedFlange);
                        ui.close_menu();
                    }
                    if ui.button("Knurled Control Knob...").clicked() {
                        open_cad_tool_tab(CadToolTab::KnurledKnob);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Sheet Metal Bend & K-Factor Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::SheetBend);
                        ui.close_menu();
                    }
                    if ui.button("Helical Compression Spring...").clicked() {
                        open_cad_tool_tab(CadToolTab::CompressionSpring);
                        ui.close_menu();
                    }
                    if ui.button("Snap Retaining Ring (Circlip)...").clicked() {
                        open_cad_tool_tab(CadToolTab::RetainingRing);
                        ui.close_menu();
                    }
                    if ui.button("Involute Splined Drive Shaft...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplineShaft);
                        ui.close_menu();
                    }
                    if ui.button("Spring Rate & Wahl Stress Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::SpringRate);
                        ui.close_menu();
                    }
                    if ui.button("Butterfly Valve Disc & Body...").clicked() {
                        open_cad_tool_tab(CadToolTab::ButterflyValve);
                        ui.close_menu();
                    }
                    if ui.button("Plate-Fin Heat Exchanger Core...").clicked() {
                        open_cad_tool_tab(CadToolTab::FinStack);
                        ui.close_menu();
                    }
                    if ui.button("Centrifugal Impeller Rotor...").clicked() {
                        open_cad_tool_tab(CadToolTab::CentrifugalImpeller);
                        ui.close_menu();
                    }
                    if ui.button("Dovetail Optical / Linear Slide...").clicked() {
                        open_cad_tool_tab(CadToolTab::DovetailSlide);
                        ui.close_menu();
                    }
                    if ui.button("Darcy-Weisbach Pipe Flow Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::PipeFlowLoss);
                        ui.close_menu();
                    }
                    if ui.button("Ball Screw & Flanged Nut...").clicked() {
                        open_cad_tool_tab(CadToolTab::BallScrew);
                        ui.close_menu();
                    }
                    if ui.button("Linear Guide Carriage Block...").clicked() {
                        open_cad_tool_tab(CadToolTab::LinearCarriage);
                        ui.close_menu();
                    }
                    if ui.button("Belt Idler Tensioner Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::IdlerBracket);
                        ui.close_menu();
                    }
                    if ui.button("Cycloidal Pin-Wheel Ring...").clicked() {
                        open_cad_tool_tab(CadToolTab::CycloidalPinWheel);
                        ui.close_menu();
                    }
                    if ui.button("Ball/Lead Screw Mechanics Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::LeadScrewCalc);
                        ui.close_menu();
                    }
                    if ui.button("Structural Angle Gusset Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::AngleGusset);
                        ui.close_menu();
                    }
                    if ui.button("2U Rack-Mount Ear Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::RackEar);
                        ui.close_menu();
                    }
                    if ui.button("T-Slot Hammer-Head Anchor Nut...").clicked() {
                        open_cad_tool_tab(CadToolTab::TSlotNut);
                        ui.close_menu();
                    }
                    if ui.button("2-Piece Split Tube Clamping Collar...").clicked() {
                        open_cad_tool_tab(CadToolTab::SplitTubeClamp);
                        ui.close_menu();
                    }
                    if ui.button("Press-Brake Sheet Bending Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::SheetBendingCalc);
                        ui.close_menu();
                    }
                    if ui.button("ISO-KF / ConFlat Vacuum Flange...").clicked() {
                        open_cad_tool_tab(CadToolTab::VacuumFlange);
                        ui.close_menu();
                    }
                    if ui.button("Optical Breadboard Plate...").clicked() {
                        open_cad_tool_tab(CadToolTab::OpticalPlate);
                        ui.close_menu();
                    }
                    if ui.button("Micrometer Linear Stage...").clicked() {
                        open_cad_tool_tab(CadToolTab::LinearStage);
                        ui.close_menu();
                    }
                    if ui.button("Kinematic Optics Ring Mount...").clicked() {
                        open_cad_tool_tab(CadToolTab::OpticsMount);
                        ui.close_menu();
                    }
                    if ui.button("Vacuum Conductance Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::VacuumCalc);
                        ui.close_menu();
                    }
                    if ui.button("ISO 15552 Pneumatic Cylinder...").clicked() {
                        open_cad_tool_tab(CadToolTab::PneumaticCylinder);
                        ui.close_menu();
                    }
                    if ui.button("Multi-Ridge Hose Barb Fitting...").clicked() {
                        open_cad_tool_tab(CadToolTab::HoseBarb);
                        ui.close_menu();
                    }
                    if ui.button("Precision Machinist V-Block...").clicked() {
                        open_cad_tool_tab(CadToolTab::VBlock);
                        ui.close_menu();
                    }
                    if ui.button("Knurled Thumb-Screw...").clicked() {
                        open_cad_tool_tab(CadToolTab::ThumbScrew);
                        ui.close_menu();
                    }
                    if ui.button("Pneumatic Cylinder Force Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::PneumaticCalc);
                        ui.close_menu();
                    }
                    if ui.button("Deep-Groove Ball Bearing...").clicked() {
                        open_cad_tool_tab(CadToolTab::DeepGrooveBearing);
                        ui.close_menu();
                    }
                    if ui.button("UCP Pillow Block Bearing...").clicked() {
                        open_cad_tool_tab(CadToolTab::PillowBlock);
                        ui.close_menu();
                    }
                    if ui.button("Stepped Precision Drive Shaft...").clicked() {
                        open_cad_tool_tab(CadToolTab::SteppedShaft);
                        ui.close_menu();
                    }
                    if ui.button("Clamping Shaft Collar...").clicked() {
                        open_cad_tool_tab(CadToolTab::ClampingCollar);
                        ui.close_menu();
                    }
                    if ui.button("Shaft Torsion & Shear Stress Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::ShaftTorsionCalc);
                        ui.close_menu();
                    }
                    if ui.button("Flanged Sheet-Metal Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::FlangedBracket);
                        ui.close_menu();
                    }
                    if ui.button("DIN-35 Rail Enclosure Clip...").clicked() {
                        open_cad_tool_tab(CadToolTab::DinRailClip);
                        ui.close_menu();
                    }
                    if ui.button("Slotted C-Channel Framing Strut...").clicked() {
                        open_cad_tool_tab(CadToolTab::SlottedChannel);
                        ui.close_menu();
                    }
                    if ui.button("Structural Corner Gusset Plate...").clicked() {
                        open_cad_tool_tab(CadToolTab::GussetPlate);
                        ui.close_menu();
                    }
                    if ui.button("Press-Brake Air-Bending Tonnage Calc...").clicked() {
                        open_cad_tool_tab(CadToolTab::PressBrakeTonnage);
                        ui.close_menu();
                    }
                    if ui.button("NEMA Stepper Motor...").clicked() {
                        open_cad_tool_tab(CadToolTab::StepperMotor);
                        ui.close_menu();
                    }
                    if ui.button("T-Slot Aluminum Extrusion (2020/3030)...").clicked() {
                        open_cad_tool_tab(CadToolTab::AluminumExtrusion);
                        ui.close_menu();
                    }
                    if ui.button("DIN-Rail Electronics Enclosure...").clicked() {
                        open_cad_tool_tab(CadToolTab::DinRailEnclosure);
                        ui.close_menu();
                    }
                    if ui.button("Extruded Finned Heatsink...").clicked() {
                        open_cad_tool_tab(CadToolTab::HeatSinkExtrusion);
                        ui.close_menu();
                    }
                    if ui.button("Heatsink Thermal Resistance (Rsa) Calc...").clicked() {
                        open_cad_tool_tab(CadToolTab::HeatsinkThermalCalc);
                        ui.close_menu();
                    }
                    if ui.button("Conveyor Idler Roller...").clicked() {
                        open_cad_tool_tab(CadToolTab::ConveyorRoller);
                        ui.close_menu();
                    }
                    if ui.button("Parallel-Jaw Robot Gripper Finger...").clicked() {
                        open_cad_tool_tab(CadToolTab::GripperFinger);
                        ui.close_menu();
                    }
                    if ui.button("Proximity Sensor L-Bracket...").clicked() {
                        open_cad_tool_tab(CadToolTab::SensorBracket);
                        ui.close_menu();
                    }
                    if ui.button("Cable Drag-Chain Link...").clicked() {
                        open_cad_tool_tab(CadToolTab::CableChainLink);
                        ui.close_menu();
                    }
                    if ui.button("Robot Joint Torque & Inertia Calc...").clicked() {
                        open_cad_tool_tab(CadToolTab::ServoTorqueCalc);
                        ui.close_menu();
                    }
                    if ui.button("NACA 4-Digit Airfoil Wing Segment...").clicked() {
                        open_cad_tool_tab(CadToolTab::NacaWing);
                        ui.close_menu();
                    }
                    if ui.button("UAV Carbon-Boom Motor Mount...").clicked() {
                        open_cad_tool_tab(CadToolTab::DroneMotorMount);
                        ui.close_menu();
                    }
                    if ui.button("Aerodynamic Propeller Nose Spinner...").clicked() {
                        open_cad_tool_tab(CadToolTab::PropellerSpinner);
                        ui.close_menu();
                    }
                    if ui.button("Fuselage Bulkhead Ring Frame...").clicked() {
                        open_cad_tool_tab(CadToolTab::BulkheadFrame);
                        ui.close_menu();
                    }
                    if ui.button("Aerodynamic Wing Lift/Drag & Stall Calc...").clicked() {
                        open_cad_tool_tab(CadToolTab::WingLiftDragCalc);
                        ui.close_menu();
                    }
                    if ui.button("ISO 286 Limits & Fits Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::IsoFits);
                        ui.close_menu();
                    }
                    if ui.button("ISO Metric Tap-Drill Reference...").clicked() {
                        open_cad_tool_tab(CadToolTab::TapDrill);
                        ui.close_menu();
                    }
                    if ui.button("Bolt-Circle (PCD) Coordinate Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltCircle);
                        ui.close_menu();
                    }
                    if ui.button("ISO Bolt Torque & Preload Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BoltTorque);
                        ui.close_menu();
                    }
                    if ui.button("Cantilever Beam Deflection Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BeamDeflection);
                        ui.close_menu();
                    }
                    if ui.button("Open Belt Drive & Length Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::BeltDrive);
                        ui.close_menu();
                    }
                    if ui.button("CNC Milling Feeds & Speeds Calculator...").clicked() {
                        open_cad_tool_tab(CadToolTab::FeedsSpeeds);
                        ui.close_menu();
                    }
                    if ui.button("Mass, Volume & Inertia Properties...").clicked() {
                        open_cad_tool_tab(CadToolTab::MassInertia);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Overhang Analyzer...").clicked() {
                        open_cad_tool_tab(CadToolTab::OverhangCheck);
                        ui.close_menu();
                    }
                    if ui.button("3D-Print Filament & Cost Estimator...").clicked() {
                        open_cad_tool_tab(CadToolTab::PrintCost);
                        ui.close_menu();
                    }
                    if ui.button("2D Cross-Section DXF Export...").clicked() {
                        open_cad_tool_tab(CadToolTab::SectionDxf);
                        ui.close_menu();
                    }
                    if ui.button("Bill of Materials (BOM) & CSV Export...").clicked() {
                        open_cad_tool_tab(CadToolTab::Bom);
                        ui.close_menu();
                    }
                });
}
