/// A value pulled towards a target, overshooting a little on the way.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub target: f32,
    velocity: f32,
    stiffness: f32,
    damping: f32,
}

/// The longest step integrated in one go; stiff springs blow up on longer ones.
const STEP: f32 = 1.0 / 240.0;
const SETTLED: f32 = 0.002;

impl Spring {
    /// `damping` is a ratio: below 1 it overshoots, at 1 it doesn't.
    pub const fn new(value: f32, damping: f32, stiffness: f32) -> Self {
        Self {
            value,
            target: value,
            velocity: 0.0,
            stiffness,
            damping,
        }
    }

    pub fn jump(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn kick(&mut self, velocity: f32) {
        self.velocity += velocity;
    }

    pub fn step(&mut self, seconds: f32) {
        let friction = 2.0 * self.damping * self.stiffness.sqrt();
        // after a long sleep he should simply be there, not replay the gap
        let mut left = seconds.min(1.0);
        while left > 0.0 {
            let dt = left.min(STEP);
            let pull = (self.target - self.value) * self.stiffness - self.velocity * friction;
            self.velocity += pull * dt;
            self.value += self.velocity * dt;
            left -= dt;
        }
        if self.settled() {
            self.jump(self.target);
        }
    }

    pub fn settled(&self) -> bool {
        (self.target - self.value).abs() < SETTLED && self.velocity.abs() < SETTLED * 10.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settles_exactly_on_the_target() {
        let mut spring = Spring::new(0.0, 0.92, 900.0);
        spring.target = 1.0;
        for _ in 0..60 {
            spring.step(1.0 / 60.0);
        }
        assert!(spring.settled());
        assert_eq!(1.0, spring.value);
    }

    #[test]
    fn a_loose_spring_overshoots() {
        let mut spring = Spring::new(0.0, 0.4, 200.0);
        spring.target = 1.0;
        let highest = (0..120)
            .map(|_| {
                spring.step(1.0 / 60.0);
                spring.value
            })
            .fold(0.0, f32::max);
        assert!(highest > 1.05, "{highest}");
    }

    #[test]
    fn a_long_gap_does_not_blow_up() {
        let mut spring = Spring::new(0.0, 0.92, 900.0);
        spring.target = 1.0;
        spring.step(3600.0);
        assert!((spring.value - 1.0).abs() < 0.01);
    }
}
