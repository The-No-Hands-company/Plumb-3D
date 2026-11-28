//! CNC Tool Definitions, Speeds & Feeds, and Cutter Geometries.
//!
//! Provides standard milling cutters (Flat End Mill, Ball End Mill, Bull Nose,
//! Chamfer Mill, and Twist Drill) with machining physics: surface speed ($V_c$)
//! and feed-per-tooth ($f_z$) chip load calculations.

/// Supported CNC cutter geometry types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CncToolType {
    /// Cylindrical flat bottom mill for roughing, slotting, facing, and 2.5D clearing.
    FlatEndMill,
    /// Hemispherical tip mill (radius = diameter / 2) for 3D contoured surface finishing.
    BallEndMill,
    /// Toroidal / bull nose mill with corner radius for heavy roughing and fillet blending.
    BullNose,
    /// Conical chamfer mill for edge deburring, chamfering, and countersinking.
    ChamferMill,
    /// Standard twist drill with conical point for hole making.
    Drill,
}

/// CNC Cutter tool definition with geometric and machining parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct CncTool {
    /// Automatic Tool Changer (ATC) pocket / tool number (e.g. T1, T2).
    pub tool_number: u32,
    /// Human-readable tool label (e.g. "6mm 4-Flute Carbide Endmill").
    pub name: String,
    /// Cutter geometry type.
    pub tool_type: CncToolType,
    /// Cutting diameter in millimeters ($D$).
    pub diameter: f32,
    /// Corner radius in millimeters ($R_c$), used for Bull Nose cutters.
    pub corner_radius: f32,
    /// Included tip angle in degrees (e.g. 118° for drills, 90° for chamfer mills).
    pub point_angle_deg: f32,
    /// Usable flute cutting length in millimeters ($L_c$).
    pub flute_length: f32,
    /// Number of cutting flutes / teeth ($z$).
    pub flute_count: u32,
    /// Default spindle rotation speed in RPM ($S$).
    pub spindle_rpm: f32,
    /// Default linear cutting feed rate in mm/min ($F$).
    pub cutting_feed: f32,
    /// Default vertical plunge / helical ramp feed rate in mm/min ($F_z$).
    pub plunge_feed: f32,
    /// Machine rapid positioning traverse rate in mm/min ($F_{rapid}$).
    pub rapid_feed: f32,
}

impl CncTool {
    /// Creates a Flat End Mill with standard cutting parameters.
    pub fn flat_endmill(
        tool_number: u32,
        diameter: f32,
        flute_count: u32,
        spindle_rpm: f32,
        cutting_feed: f32,
    ) -> Self {
        let dia = diameter.max(0.1);
        let flutes = flute_count.max(1);
        Self {
            tool_number,
            name: format!("{:.1}mm Flat End Mill ({}F)", dia, flutes),
            tool_type: CncToolType::FlatEndMill,
            diameter: dia,
            corner_radius: 0.0,
            point_angle_deg: 180.0,
            flute_length: dia * 3.0,
            flute_count: flutes,
            spindle_rpm: spindle_rpm.max(100.0),
            cutting_feed: cutting_feed.max(10.0),
            plunge_feed: (cutting_feed * 0.35).max(10.0),
            rapid_feed: 5000.0,
        }
    }

    /// Creates a Ball End Mill for 3D surfacing and contour finishing.
    pub fn ball_endmill(
        tool_number: u32,
        diameter: f32,
        flute_count: u32,
        spindle_rpm: f32,
        cutting_feed: f32,
    ) -> Self {
        let dia = diameter.max(0.1);
        let flutes = flute_count.max(1);
        Self {
            tool_number,
            name: format!("{:.1}mm Ball End Mill ({}F)", dia, flutes),
            tool_type: CncToolType::BallEndMill,
            diameter: dia,
            corner_radius: dia * 0.5,
            point_angle_deg: 180.0,
            flute_length: dia * 2.5,
            flute_count: flutes,
            spindle_rpm: spindle_rpm.max(100.0),
            cutting_feed: cutting_feed.max(10.0),
            plunge_feed: (cutting_feed * 0.4).max(10.0),
            rapid_feed: 5000.0,
        }
    }

    /// Creates a Bull Nose / Toroidal End Mill with corner radius.
    pub fn bull_nose(
        tool_number: u32,
        diameter: f32,
        corner_radius: f32,
        flute_count: u32,
        spindle_rpm: f32,
        cutting_feed: f32,
    ) -> Self {
        let dia = diameter.max(0.1);
        let cr = corner_radius.clamp(0.0, dia * 0.5);
        let flutes = flute_count.max(1);
        Self {
            tool_number,
            name: format!("{:.1}mm Bull Nose R{:.1} ({}F)", dia, cr, flutes),
            tool_type: CncToolType::BullNose,
            diameter: dia,
            corner_radius: cr,
            point_angle_deg: 180.0,
            flute_length: dia * 2.5,
            flute_count: flutes,
            spindle_rpm: spindle_rpm.max(100.0),
            cutting_feed: cutting_feed.max(10.0),
            plunge_feed: (cutting_feed * 0.35).max(10.0),
            rapid_feed: 5000.0,
        }
    }

    /// Creates a Chamfer Mill for deburring and edge bevels.
    pub fn chamfer_mill(
        tool_number: u32,
        diameter: f32,
        point_angle_deg: f32,
        spindle_rpm: f32,
        cutting_feed: f32,
    ) -> Self {
        let dia = diameter.max(0.1);
        Self {
            tool_number,
            name: format!("{:.1}mm {:.0}° Chamfer Mill", dia, point_angle_deg),
            tool_type: CncToolType::ChamferMill,
            diameter: dia,
            corner_radius: 0.0,
            point_angle_deg: point_angle_deg.clamp(30.0, 150.0),
            flute_length: dia * 1.5,
            flute_count: 2,
            spindle_rpm: spindle_rpm.max(100.0),
            cutting_feed: cutting_feed.max(10.0),
            plunge_feed: (cutting_feed * 0.5).max(10.0),
            rapid_feed: 5000.0,
        }
    }

    /// Creates a Twist Drill for hole making.
    pub fn drill(
        tool_number: u32,
        diameter: f32,
        point_angle_deg: f32,
        spindle_rpm: f32,
        plunge_feed: f32,
    ) -> Self {
        let dia = diameter.max(0.1);
        Self {
            tool_number,
            name: format!("{:.1}mm Drill ({:.0}°)", dia, point_angle_deg),
            tool_type: CncToolType::Drill,
            diameter: dia,
            corner_radius: 0.0,
            point_angle_deg: point_angle_deg.clamp(60.0, 150.0),
            flute_length: dia * 5.0,
            flute_count: 2,
            spindle_rpm: spindle_rpm.max(100.0),
            cutting_feed: plunge_feed.max(10.0),
            plunge_feed: plunge_feed.max(10.0),
            rapid_feed: 5000.0,
        }
    }

    /// Calculates cutting surface speed $V_c$ in meters per minute ($\text{m/min}$).
    /// Formula: $V_c = \frac{\pi \cdot D \cdot S}{1000}$.
    pub fn surface_speed_m_per_min(&self) -> f32 {
        std::f32::consts::PI * self.diameter * self.spindle_rpm / 1000.0
    }

    /// Calculates feed per tooth (chip load) $f_z$ in millimeters per tooth ($\text{mm/tooth}$).
    /// Formula: $f_z = \frac{F}{S \cdot z}$.
    pub fn feed_per_tooth_mm(&self) -> f32 {
        if self.spindle_rpm > 0.0 && self.flute_count > 0 {
            self.cutting_feed / (self.spindle_rpm * self.flute_count as f32)
        } else {
            0.0
        }
    }

    /// Cutter effective radius ($D / 2$).
    pub fn radius(&self) -> f32 {
        self.diameter * 0.5
    }
}

impl Default for CncTool {
    fn default() -> Self {
        Self::flat_endmill(1, 6.0, 4, 12000.0, 1200.0)
    }
}
