use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A snail-shelled dragon with no wings, held up by the steam from its own shell.
pub struct Marzipan;

struct Icing {
    skin: Colour,
    shade: Colour,
    pale: Colour,
    shell: Colour,
    swirl: Colour,
    line: Colour,
}

impl Icing {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.love, pose.heat * 0.25)
        };
        Self {
            skin: mood(theme.rose),
            shade: mood(theme.rose.mix(theme.overlay, 0.35)),
            pale: mood(theme.rose.mix(theme.text, 0.6)),
            shell: mood(theme.gold),
            swirl: mood(theme.gold.mix(theme.love, 0.55)),
            line: theme.base,
        }
    }
}

const SHELL: f32 = 31.0;

impl Marzipan {
    fn lift(pose: &Pose) -> f32 {
        let float = 9.0 + pose.sway(0.45, 0.0) * 2.0 + pose.flight * 6.0;
        pose.hop + float * (1.0 - pose.curl) * (1.0 - pose.droop * 0.75)
    }

    fn shell(pose: &Pose) -> Point {
        blend((66.0, 80.0), (74.0, 92.0), pose.curl)
    }

    fn skull(pose: &Pose) -> Point {
        let awake = (
            119.0 + pose.gaze.0 * 3.0,
            73.0 + pose.gaze.1 * 4.0 + pose.droop * 22.0 - pose.breath,
        );
        // asleep it pulls in until only its face shows
        blend(awake, (108.0, 111.0 - pose.breath * 0.6), pose.curl)
    }

    fn cloud(p: &mut Painter, at: Point, t: f32, size: f32, colour: Colour) {
        let r = size * lerp(0.5, 1.3, t);
        for (dx, dy, k) in [(0.0, 0.0, 1.0), (-0.8, 0.25, 0.7), (0.8, 0.2, 0.75)] {
            p.dot((at.0 + dx * r, at.1 + dy * r), r * k, colour);
        }
    }

    /// The steam it rides on, streaming out from underneath.
    fn steam(p: &mut Painter, pose: &Pose, theme: &Theme) {
        let strength = (1.0 - pose.curl) * (1.0 - pose.droop * 0.6);
        if strength < 0.05 {
            return;
        }
        for i in 0..7 {
            let t = (pose.time * 0.8 + i as f32 / 7.0).fract();
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = (
                72.0 + side * (6.0 + t * 32.0),
                GROUND - 7.0 - (t * 3.0).sin() * 2.0,
            );
            let faded = (1.0 - t) * (t * 6.0).min(1.0) * 0.5 * strength;
            Self::cloud(p, at, t, 5.0, theme.text.alpha(faded));
        }
    }

    /// Under heavy load the shell boils over like a kettle.
    fn boil(p: &mut Painter, pose: &Pose, vents: &[Point], theme: &Theme) {
        let force = pose.power.max(pose.heat * 0.5);
        if force < 0.02 {
            return;
        }
        for (v, vent) in vents.iter().enumerate() {
            for i in 0..5 {
                let t = (pose.time * 1.5 + i as f32 / 5.0 + v as f32 * 0.13).fract();
                let lean = v as f32 - 1.0;
                let at = (
                    vent.0 + lean * t * 16.0 + (t * 9.0 + v as f32).sin() * 2.0,
                    vent.1 - t * 32.0 * force,
                );
                let colour = theme.text.mix(theme.love, (1.0 - t) * 0.5);
                Self::cloud(p, at, t, 5.5 * force, colour.alpha((1.0 - t) * 0.75));
            }
        }
    }

    fn draw_shell(p: &mut Painter, at: Point, pose: &Pose, icing: &Icing) {
        let swell = 1.0 + pose.breath * 0.02 + pose.puff * 0.16 + pose.power * 0.04;
        let shake = pose.power * pose.sway(11.0, 0.0) * 2.5;
        let rock = pose.sway(0.45, 0.25) * 2.5 * (1.0 - pose.curl) + shake;
        p.posed(at, (0.0, 0.0), rock, (swell, swell), |p| {
            // the vents steam comes out of, along the crown
            for (degrees, length) in [(-125.0f32, 9.0), (-92.0, 11.0), (-58.0, 9.0)] {
                let (sin, cos) = degrees.to_radians().sin_cos();
                let rim = |r: f32| (at.0 + cos * r, at.1 + sin * r);
                let (a, b) = (rim(SHELL - 4.0), rim(SHELL + length));
                p.joined(
                    &[&tube(&[(a.0, a.1, 6.5), (b.0, b.1, 4.2)])],
                    icing.swirl,
                    icing.line,
                );
                p.dot(b, 2.2, icing.line);
            }
            p.joined(
                &[&ellipse(at, SHELL, SHELL * 0.96)],
                icing.shell,
                icing.line,
            );
            // the swirl winds in to the middle
            let swirl: Vec<Point> = (0..=30)
                .map(|i| {
                    let t = i as f32 / 30.0;
                    let angle = 0.7 - t * 2.35 * std::f32::consts::TAU;
                    let r = (SHELL - 3.0) * (1.0 - t).powf(0.85);
                    (at.0 + angle.cos() * r, at.1 + angle.sin() * r * 0.96)
                })
                .collect();
            p.stroke(&curve(&swirl), icing.swirl, 5.0);
            p.fill(
                &ellipse((at.0 - 11.0, at.1 - 17.0), 7.0, 3.6),
                icing.pale.alpha(0.55),
            );
        });
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, icing: &Icing, theme: &Theme) {
        let tilt = pose.gaze.1 * 8.0 * (1.0 - pose.curl)
            + pose.droop * 12.0
            + pose.joy * pose.sway(1.6, 0.0) * 7.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            // soft feelers with round ends, laid back when it sleeps
            for (x, colour) in [(6.0, icing.shade), (-3.0, icing.skin)] {
                let wave = pose.sway(0.6, x * 0.1) * 2.5;
                let drop = pose.curl * 9.0 + pose.droop * 12.0;
                let tip = o(x - 5.0 + wave - drop * 0.6, -26.0 + drop);
                let mid = o(x - 1.0, -17.0 + drop * 0.4);
                let root = o(x, -7.0);
                p.joined(
                    &[
                        &tube(&[
                            (root.0, root.1, 3.0),
                            (mid.0, mid.1, 2.2),
                            (tip.0, tip.1, 2.0),
                        ]),
                        &ellipse(tip, 4.2, 4.2),
                    ],
                    colour,
                    icing.line,
                );
            }
            let gape = pose
                .mouth
                .max(pose.heat * (0.5 + 0.3 * pose.sway(3.0, 0.0)));
            let face = blob(&[
                o(-13.0, 0.0),
                o(-8.0, -11.0),
                o(4.0, -13.0),
                o(14.0, -7.0),
                o(18.0, 1.0),
                o(14.0, 9.0),
                o(2.0, 12.0),
                o(-9.0, 9.0),
            ]);
            p.joined(&[&face], icing.skin, icing.line);
            if gape > 0.03 {
                let mouth = ellipse(o(11.0, 6.0), 4.2, 1.0 + gape * 3.6);
                p.fill(&mouth, icing.line);
                p.fill(
                    &ellipse(o(11.0, 7.0 + gape), 2.6, gape * 2.0 + 0.2),
                    theme.love,
                );
            } else {
                let smile = 2.0 + pose.joy * 2.0 - pose.droop * 3.0;
                p.stroke(
                    &curve(&[o(6.0, 5.0), o(10.5, 5.0 + smile), o(15.0, 4.0)]),
                    icing.line,
                    1.6,
                );
            }
            p.dot(o(16.0, -2.0), 1.1, icing.line);
            p.fill(
                &ellipse(o(-1.0, 5.0), 4.0, 2.4),
                theme.love.alpha(0.35 + pose.joy.max(pose.heat) * 0.4),
            );
            eye(
                p,
                o(4.0, -3.0),
                4.6,
                theme.pine.mix(theme.foam, 0.4),
                pose,
                theme,
            );
        });
    }
}

impl Dragon for Marzipan {
    fn name(&self) -> &'static str {
        "marzipan"
    }

    fn about(&self) -> &'static str {
        "a snail-shelled dragon that floats on its own steam"
    }

    fn hovers(&self) -> bool {
        true
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let icing = Icing::new(theme, pose);
        let shell = Self::shell(pose);
        let skull = Self::skull(pose);
        Self::steam(p, pose, theme);

        // it leans into the direction it's going
        let lean = pose.stride * 5.0;
        p.posed(shell, (0.0, -Self::lift(pose)), lean, (1.0, 1.0), |p| {
            let vents = [-125.0f32, -92.0, -58.0].map(|degrees| {
                let (sin, cos) = degrees.to_radians().sin_cos();
                (shell.0 + cos * (SHELL + 9.0), shell.1 + sin * (SHELL + 9.0))
            });
            Self::boil(p, pose, &vents, theme);

            let wag = pose.sway(0.5, 0.3) * 3.0 + pose.joy * pose.sway(2.5, 0.0) * 5.0;
            let foot = between(
                [
                    (18.0, 98.0 + wag, 2.0),
                    (34.0, 103.0 + wag * 0.4, 6.0),
                    (62.0, 107.0, 10.0),
                    (92.0, 104.0, 11.0),
                    (108.0, 92.0, 10.5),
                    (skull.0 - 2.0, skull.1 + 3.0, 9.5),
                ],
                [
                    (42.0, 118.0, 3.0),
                    (50.0, 118.0, 5.0),
                    (68.0, 117.0, 7.0),
                    (86.0, 117.0, 7.5),
                    (98.0, 115.0, 8.0),
                    (skull.0 - 2.0, skull.1 + 2.0, 8.0),
                ],
                pose.curl,
            );
            // a frill of soft fins under the foot
            for i in 0..5 {
                let x = lerp(42.0, 94.0, i as f32 / 4.0);
                let flutter = pose.sway(0.9, i as f32 * 0.17) * 9.0;
                let fin = leaf(
                    (x, lerp(108.0, 114.0, pose.curl)),
                    13.0 * (1.0 - pose.curl),
                    4.0,
                    104.0 + flutter,
                );
                p.joined(&[&fin], icing.shade, icing.line);
            }
            p.joined(&[&tube(&foot)], icing.skin, icing.line);
            Self::draw_shell(p, shell, pose, &icing);
            Self::head(p, skull, pose, &icing, theme);
        });
    }
}
