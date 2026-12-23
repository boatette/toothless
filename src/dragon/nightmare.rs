use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, polygon, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A Monstrous Nightmare: sweeping curved horns, crimson scales, and a fiery heavy-load aura.
pub struct Nightmare;

struct Scales {
    body: Colour,
    shade: Colour,
    belly: Colour,
    horn: Colour,
    flame: Colour,
    line: Colour,
}

impl Scales {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.gold, pose.heat * 0.2)
        };
        Self {
            body: mood(theme.love.mix(theme.base, 0.14)),
            shade: mood(theme.love.mix(theme.base, 0.42)),
            belly: mood(theme.gold.mix(theme.rose, 0.3)),
            horn: theme.gold.mix(theme.text, 0.25),
            flame: theme.gold.mix(theme.love, 0.35),
            line: theme.base,
        }
    }
}

impl Nightmare {
    fn lift(pose: &Pose) -> f32 {
        let bob = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 2.5;
        pose.hop + bob + pose.flight * (10.0 + pose.sway(0.85, 0.3) * 2.5)
    }

    fn body(pose: &Pose) -> [(f32, f32, f32); 3] {
        let breath = pose.breath * lerp(1.0, 2.2, pose.curl);
        let round = 1.0 + pose.puff * 0.26;
        let sag = pose.droop * 5.0;
        let mut body = between(
            [(58.0, 92.0, 13.0), (76.0, 86.0, 15.0), (94.0, 80.0, 15.5)],
            [
                (58.0, 109.0, 13.0),
                (77.0, 105.0, 17.0),
                (95.0, 108.0, 14.0),
            ],
            pose.curl,
        );
        for (_, y, r) in &mut body {
            *y += sag * (1.0 - pose.curl) - breath * 0.5;
            *r = (*r + breath) * round;
        }
        body
    }

    fn skull(pose: &Pose) -> Point {
        let awake = (
            116.0 + pose.gaze.0 * 2.5 + pose.flight * 4.0,
            52.0 + pose.gaze.1 * 3.0 + pose.droop * 24.0 - pose.breath + pose.flight * 6.0,
        );
        blend(awake, (114.0, 111.0 - pose.breath * 0.5), pose.curl)
    }

    fn tail(p: &mut Painter, pose: &Pose, scales: &Scales) {
        let wag = pose.sway(0.38, 0.2) * 3.5 + pose.joy * pose.sway(2.2, 0.0) * 5.5;
        let sag = pose.droop * 19.0;
        let spine = between(
            [
                (50.0, 93.0, 9.0),
                (34.0, 97.0, 6.2),
                (21.0 + wag * 0.4, 86.0 + sag * 0.5, 4.4),
                (19.0 + wag * 0.8, 68.0 + sag, 3.0),
                (27.0 + wag, 57.0 + sag, 2.0),
            ],
            [
                (48.0, 112.0, 9.0),
                (44.0, 119.0, 6.2),
                (62.0, 120.5, 4.5),
                (82.0, 121.0, 3.4),
                (96.0, 118.0, 2.2),
            ],
            pose.curl,
        );
        let tip = spine[4];
        let prev = spine[3];
        let heading = (tip.1 - prev.1).atan2(tip.0 - prev.0).to_degrees();
        let blade = leaf((tip.0, tip.1), 11.0, 4.2, heading);
        p.joined(&[&blade], scales.horn, scales.line);
        p.joined(&[&tube(&spine)], scales.body, scales.line);
    }

    fn leg(p: &mut Painter, pose: &Pose, hip: Point, phase: f32, near: bool, scales: &Scales) {
        let turn = (pose.gait + phase) * std::f32::consts::TAU;
        let reach = turn.cos() * 8.5 * pose.stride;
        let raise = turn.sin().max(0.0) * 6.0 * pose.stride;
        let standing = (hip.0 + reach, GROUND - 4.0 - raise);
        let tucked = (hip.0 - 9.0, hip.1 + 17.0);
        let foot = blend(standing, tucked, pose.flight);
        let knee = (
            (hip.0 + foot.0) / 2.0 + lerp(-2.5, 3.0, pose.flight),
            (hip.1 + foot.1) / 2.0,
        );
        let fill = if near { scales.body } else { scales.shade };
        p.joined(
            &[
                &tube(&[
                    (hip.0, hip.1, 7.6),
                    (knee.0, knee.1, 5.2),
                    (foot.0, foot.1, 4.0),
                ]),
                &ellipse((foot.0 + 2.5, foot.1 + 0.8), 6.4, 3.2),
            ],
            fill,
            scales.line,
        );
    }

    /// Big wyvern wing with an arched claw at the wrist.
    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, scales: &Scales) {
        let angle = if pose.wings >= 0.0 {
            lerp(156.0, 252.0, pose.wings)
        } else {
            lerp(156.0, 126.0, -pose.wings)
        };
        let open = pose.wings.abs().max(pose.flight * 0.7);
        let (sin, cos) = angle.to_radians().sin_cos();
        let pt = |along: f32, across: f32| {
            (
                at.0 + cos * along - sin * across,
                at.1 + sin * along + cos * across,
            )
        };
        let span = lerp(42.0, 56.0, open);
        let droop = lerp(16.0, 28.0, open);
        let wrist = pt(span * 0.48, -droop * 0.45);
        let wing = polygon(&[
            at,
            wrist,
            pt(span, -droop * 0.14),
            pt(span * 0.72, droop * 0.28),
            pt(span * 0.56, droop * 0.14),
            pt(span * 0.36, droop * 0.42),
            pt(span * 0.16, droop * 0.28),
        ]);
        let fill = if near {
            scales.body.mix(scales.belly, 0.25)
        } else {
            scales.shade
        };
        p.joined(&[&wing], fill, scales.line);

        let claw = leaf(wrist, 8.0, 2.3, angle - 70.0);
        p.joined(&[&claw], scales.horn, scales.line);
        p.stroke(&curve(&[at, wrist]), scales.body, 2.2);
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, scales: &Scales, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 15.0
            + pose.curl * 6.0
            + pose.joy * pose.sway(1.5, 0.0) * 5.5;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);

            // Long sweeping curved ram-like horns
            for (dx, colour) in [(3.0, scales.horn.mix(scales.line, 0.3)), (-4.0, scales.horn)] {
                let horn = curve(&[
                    o(dx, -7.0),
                    o(dx - 8.0, -18.0),
                    o(dx - 18.0, -21.0),
                    o(dx - 23.0, -14.0),
                ]);
                p.stroke(&horn, scales.line, 7.0);
                p.stroke(&horn, colour, 3.6);
            }

            let gape = pose
                .mouth
                .max(pose.heat * (0.45 + 0.25 * pose.sway(3.0, 0.0)));
            if gape > 0.03 {
                p.turned(o(6.0, 5.0), gape * 28.0, |p| {
                    let jaw = blob(&[
                        o(2.0, 3.0),
                        o(21.0, 4.0),
                        o(24.0, 7.0),
                        o(15.0, 10.5),
                        o(3.0, 10.0),
                    ]);
                    p.joined(&[&jaw], scales.shade, scales.line);
                    p.fill(&ellipse(o(14.0, 5.2), 7.5, 2.5), scales.flame);
                });
            }

            let skull = blob(&[
                o(-11.0, 0.0),
                o(-8.0, -10.5),
                o(4.0, -11.0),
                o(15.0, -6.0),
                o(25.0, 0.5),
                o(23.0, 6.8),
                o(10.0, 9.0),
                o(-7.0, 8.2),
            ]);
            p.joined(&[&skull], scales.body, scales.line);

            // Chin & nasal horn nubs
            let nose_horn = leaf(o(20.0, -2.5), 7.0, 2.4, -70.0);
            p.joined(&[&nose_horn], scales.horn, scales.line);
            p.fill(&ellipse(o(14.0, 5.0), 7.2, 2.8), scales.belly);
            p.dot(o(21.5, 1.0), 1.3, scales.line);
            p.stroke(
                &curve(&[o(22.0, 4.5), o(15.0, 5.0 + pose.joy * 1.8), o(8.0, 4.2)]),
                scales.line,
                1.4,
            );
            eye(p, o(5.5, -2.5), 4.2, theme.gold, pose, theme);
        });
    }

    /// Under heavy load, the Monstrous Nightmare sets itself alight.
    fn flames(p: &mut Painter, pose: &Pose, scales: &Scales, theme: &Theme, front: bool) {
        if pose.power < 0.02 {
            return;
        }
        for i in 0..10 {
            if (i % 2 == 0) != front {
                continue;
            }
            let t = (pose.time * 1.6 + i as f32 / 10.0).fract();
            let x = 36.0 + i as f32 * 9.5;
            let y = (if front { 86.0 } else { 78.0 })
                - t * 44.0 * pose.power
                + (t * 8.0 + i as f32).sin() * 2.5;
            let lick = leaf(
                (x, y),
                16.0 * pose.power * (1.0 - t * 0.35),
                5.4 * pose.power,
                -90.0,
            );
            p.fill(&lick, scales.flame.alpha((1.0 - t) * 0.85));
            let core = leaf(
                (x, y + 2.0),
                9.0 * pose.power * (1.0 - t * 0.35),
                2.8 * pose.power,
                -90.0,
            );
            p.fill(&core, theme.text.alpha((1.0 - t) * 0.8));
        }
    }
}

impl Dragon for Nightmare {
    fn name(&self) -> &'static str {
        "nightmare"
    }

    fn about(&self) -> &'static str {
        "a Monstrous Nightmare with sweeping horns and a fiery temper"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let scales = Scales::new(theme, pose);
        Self::flames(p, pose, &scales, theme, false);

        let body = Self::body(pose);
        let (hips, chest) = (body[0], body[2]);
        let skull = Self::skull(pose);
        let shoulder = (chest.0 - 7.0, chest.1 - 7.0);

        p.posed((0.0, 0.0), (0.0, -Self::lift(pose)), 0.0, (1.0, 1.0), |p| {
            Self::wing(p, (shoulder.0 + 4.0, shoulder.1 - 1.0), pose, false, &scales);
            let afoot = pose.curl < 0.6;
            if afoot {
                let drop = 5.0 + pose.curl * 9.0;
                Self::leg(p, pose, (hips.0 + 8.0, hips.1 + drop), 0.5, false, &scales);
                Self::leg(p, pose, (chest.0 + 5.0, chest.1 + drop), 0.0, false, &scales);
            }
            if pose.curl <= 0.5 {
                Self::tail(p, pose, &scales);
            }

            let neck = [
                (chest.0 + 1.0, chest.1 - 3.0, 11.5),
                (
                    (chest.0 + skull.0) / 2.0 + 1.0,
                    (chest.1 + skull.1) / 2.0,
                    9.2,
                ),
                (skull.0 - 2.0, skull.1 + 1.5, 8.2),
            ];
            p.joined(&[&tube(&body), &tube(&neck)], scales.body, scales.line);

            // Dorsal spikes along back
            for (x, y, size) in [
                (hips.0 - 1.0, hips.1 - hips.2 + 2.0, 9.0),
                (body[1].0, body[1].1 - body[1].2 + 2.0, 11.0),
                (chest.0 - 2.0, chest.1 - chest.2 + 2.0, 10.0),
            ] {
                let spike = leaf((x, y), size, 2.8, -104.0);
                p.joined(&[&spike], scales.horn, scales.line);
            }

            if afoot {
                let belly = tube(&[
                    (hips.0 + 5.0, hips.1 + hips.2 * 0.6, 2.8),
                    (body[1].0, body[1].1 + body[1].2 * 0.65, 3.8),
                    (chest.0 + 1.0, chest.1 + chest.2 * 0.58, 3.8),
                ]);
                p.fill(&belly, scales.belly);
                let drop = 5.0 + pose.curl * 9.0;
                Self::leg(p, pose, (hips.0 - 3.0, hips.1 + drop), 0.0, true, &scales);
                Self::leg(p, pose, (chest.0 - 4.0, chest.1 + drop), 0.5, true, &scales);
            }

            Self::wing(p, shoulder, pose, true, &scales);
            Self::head(p, skull, pose, &scales, theme);
            if pose.curl > 0.5 {
                Self::tail(p, pose, &scales);
            }
        });
        Self::flames(p, pose, &scales, theme, true);
    }
}
