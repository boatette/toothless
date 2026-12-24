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
    /// 0 to 1, moonwalking: it faces away from where it's going, and its feet slide.
    pub moonwalk: f32,
    /// 0 to 1, seeing stars.
    pub dizzy: f32,
    /// How far through a meltdown it is, 0 to 1; 0 when it isn't having one.
    pub meltdown: f32,
    /// Whether it's snowing on it, for Snoggletog.
    pub festive: bool,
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
            moonwalk: 0.0,
            dizzy: 0.0,
            meltdown: 0.0,
            festive: false,
        }
    }
}

impl Pose {
    /// A slow wave, `turns` per second and offset by `phase` turns.
    pub fn sway(&self, turns: f32, phase: f32) -> f32 {
        ((self.time * turns + phase) * std::f32::consts::TAU).sin()
    }

    /// Where a foot `phase` turns through its step is: how far ahead of its hip, -1 to 1,
    /// and how far off the ground, 0 to 1.
    ///
    /// A planted foot stays put on the ground, so under a dragon going forwards it drifts
    /// steadily back, and it's the raised one that swings ahead. A moonwalk goes backwards,
    /// so there it's the other way about, with the moving foot sliding rather than stepping.
    pub fn tread(&self, phase: f32) -> (f32, f32) {
        let turn = (self.gait + phase).rem_euclid(1.0);
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        let walk = if turn < 0.5 {
            (1.0 - turn * 4.0, 0.0)
        } else {
            (cos, -sin)
        };
        let slide = if turn < 0.5 {
            (cos, sin * 0.15)
        } else {
            (turn * 4.0 - 3.0, 0.0)
        };
        (
            lerp(walk.0, slide.0, self.moonwalk) * self.stride,
            lerp(walk.1, slide.1, self.moonwalk).max(0.0) * self.stride,
        )
    }

    /// How far its body rises with each step, 0 to 1. A moonwalk is nearly level.
    pub fn bob(&self) -> f32 {
        let rise = (self.gait * std::f32::consts::TAU * 2.0).sin().abs();
        rise * self.stride * lerp(1.0, 0.2, self.moonwalk)
    }
}

/// `a`, `t` of the way to `b`.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a foot goes, relative to the body, while it's on the ground and off it.
    fn strides(moonwalk: f32) -> (f32, f32) {
        let at = |gait| {
            Pose {
                gait,
                stride: 1.0,
                moonwalk,
                ..Pose::default()
            }
            .tread(0.0)
        };
        let (mut planted, mut raised) = (0.0, 0.0);
        for i in 0..100 {
            let (from, to) = (at(i as f32 / 100.0), at((i + 1) as f32 / 100.0));
            if from.1.max(to.1) > 0.001 {
                raised += to.0 - from.0;
            } else {
                planted += to.0 - from.0;
            }
        }
        (planted, raised)
    }

    #[test]
    fn a_planted_foot_goes_back_and_a_raised_one_forward() {
        let (planted, raised) = strides(0.0);
        assert!(planted < -1.9 && raised > 1.9, "{planted} {raised}");
    }

    #[test]
    fn a_moonwalk_is_the_other_way_about() {
        let (planted, raised) = strides(1.0);
        assert!(planted > 1.9 && raised < -1.9, "{planted} {raised}");
    }
}
