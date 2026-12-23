/// How a dragon is holding itself this instant. Every dragon draws from the same
/// pose, so moods, walking and tricks work for all of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Seconds since it woke up on the desktop, for anything that drifts.
    pub time: f32,
    /// 0 breathed out, 1 breathed in.
    pub breath: f32,
    /// Where it looks: -1 to 1 on each axis, x positive ahead, y positive down.
    pub gaze: (f32, f32),
    /// 0 eyes open, 1 shut.
    pub lids: f32,
    /// 0 up on its feet, 1 curled up asleep.
    pub curl: f32,
    /// 0 wings folded, 1 raised, down to -1 at the bottom of a beat.
    pub wings: f32,
    /// 0 standing on the ground, 1 up in the air.
    pub flight: f32,
    /// Where in its step it is, in turns.
    pub gait: f32,
    /// How far it strides, 0 standing still to 1 walking.
    pub stride: f32,
    /// Pixels off the ground in a hop.
    pub hop: f32,
    /// 0 mouth shut, 1 wide open.
    pub mouth: f32,
    /// 0 to 1, pleased with life.
    pub joy: f32,
    /// 0 to 1, worn out: low battery.
    pub droop: f32,
    /// 0 to 1, overheating.
    pub heat: f32,
    /// 0 to 1, overstuffed: memory pressure.
    pub puff: f32,
    /// 0 to 1, how far its heavy-load display has built up.
    pub power: f32,
    /// How far through a twirl it is, 0 to 1; 0 when it isn't doing one.
    pub twirl: f32,
    /// How far a snack has got on its way to its mouth, 0 to 1; 0 when there isn't one.
    pub snack: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            time: 0.0,
            breath: 0.0,
            gaze: (0.0, 0.0),
            lids: 0.0,
            curl: 0.0,
            wings: 0.0,
            flight: 0.0,
            gait: 0.0,
            stride: 0.0,
            hop: 0.0,
            mouth: 0.0,
            joy: 0.0,
            droop: 0.0,
            heat: 0.0,
            puff: 0.0,
            power: 0.0,
            twirl: 0.0,
            snack: 0.0,
        }
    }
}

impl Pose {
    /// A slow wave, `turns` per second and offset by `phase` turns.
    pub fn sway(&self, turns: f32, phase: f32) -> f32 {
        ((self.time * turns + phase) * std::f32::consts::TAU).sin()
    }
}

/// `a`, `t` of the way to `b`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
