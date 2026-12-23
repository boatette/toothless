use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, polygon, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A Deadly Nadder: bipedal bird-like stance, fanned crown of spines, and a nasal horn.
pub struct Nadder;

struct Scales {
    body: Colour,
    shade: Colour,
    belly: Colour,
    crown: Colour,
    accent: Colour,
    line: Colour,
}

impl Scales {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.love, pose.heat * 0.2)
        };
        Self {
            body: mood(theme.pine.mix(theme.foam, 0.32)),
            shade: mood(theme.pine.mix(theme.base, 0.28)),
            belly: mood(theme.gold.mix(theme.text, 0.35)),
            crown: mood(theme.gold.mix(theme.love, 0.18)),
            accent: mood(theme.love),
            line: theme.base,
        }
    }
}

impl Nadder {
    fn lift(pose: &Pose) -> f32 {
        let bob = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 2.8;
        pose.hop + bob + pose.flight * (9.0 + pose.sway(0.95, 0.2) * 2.5)
    }

    fn body(pose: &Pose) -> [(f32, f32, f32); 3] {
        let breath = pose.breath * lerp(1.0, 2.0, pose.curl);
        let round = 1.0 + pose.puff * 0.28;
        let sag = pose.droop * 5.0;
        let mut body = between(
            [(62.0, 88.0, 14.5), (76.0, 81.0, 16.0), (89.0, 74.0, 13.5)],
            [
                (60.0, 108.0, 14.5),
                (76.0, 105.0, 17.5),
                (92.0, 108.0, 13.0),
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
            114.0 + pose.gaze.0 * 2.5 + pose.flight * 3.0,
            48.0 + pose.gaze.1 * 3.5 + pose.droop * 24.0 - pose.breath + pose.flight * 6.0,
        );
        blend(awake, (112.0, 110.0 - pose.breath * 0.5), pose.curl)
    }

    fn tail(p: &mut Painter, pose: &Pose, scales: &Scales) {
        let wag = pose.sway(0.5, 0.0) * 3.5 + pose.joy * pose.sway(2.8, 0.0) * 6.0;
        let sag = pose.droop * 18.0;
        let spine = between(
            [
                (54.0, 90.0, 9.5),
                (38.0, 95.0, 6.8),
                (23.0 + wag * 0.4, 84.0 + sag * 0.5, 5.0),
                (17.0 + wag * 0.8, 66.0 + sag, 3.6),
                (23.0 + wag, 52.0 + sag * 1.1, 2.2),
            ],
            [
                (50.0, 111.0, 9.0),
                (44.0, 118.0, 6.5),
                (62.0, 120.5, 4.8),
                (82.0, 120.5, 3.6),
                (96.0, 116.0, 2.2),
            ],
            pose.curl,
        );
        // the spikes thicken towards the end of the tail into a bristling club, on both sides
        let along = crate::paint::along(&spine, 3);
        let spikes: Vec<_> = along
            .windows(2)
            .enumerate()
            .skip(4)
            .step_by(2)
            .map(|(i, pair)| {
                let (a, b) = (pair[0], pair[1]);
                let heading = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
                let grown = (i as f32 - 4.0) / (along.len() as f32 - 5.0);
                let length = 7.0 + grown * 10.0 + pose.power * 3.0;
                (a, heading, length)
            })
            .collect();
        // all behind the tail, so only the points stand out from its edges
        for &(a, heading, length) in &spikes {
            let under = leaf((a.0, a.1), length * 0.8 + a.2, 1.8, heading + 58.0);
            p.joined(&[&under], scales.shade, scales.line);
            let over = leaf((a.0, a.1), length + a.2, 2.2, heading - 52.0);
            p.joined(&[&over], scales.crown, scales.line);
        }
        p.joined(&[&tube(&spine)], scales.body, scales.line);
        let tip = spine[4];
        let prev = spine[3];
        let heading = (tip.1 - prev.1).atan2(tip.0 - prev.0).to_degrees();
        let end = leaf((tip.0, tip.1), 9.0 + pose.power * 3.0, 2.4, heading);
        p.joined(&[&end], scales.crown, scales.line);
    }

    /// Strong bipedal hind legs.
    fn leg(p: &mut Painter, pose: &Pose, hip: Point, phase: f32, near: bool, scales: &Scales) {
        let turn = (pose.gait + phase) * std::f32::consts::TAU;
        let reach = turn.cos() * 10.0 * pose.stride;
        let raise = turn.sin().max(0.0) * 7.0 * pose.stride;
        let standing = (hip.0 + reach, GROUND - 4.0 - raise);
        let tucked = (hip.0 - 8.0, hip.1 + 18.0);
        let foot = blend(standing, tucked, pose.flight);
        let knee = (
            (hip.0 + foot.0) / 2.0 + lerp(-4.0, 2.0, pose.flight),
            (hip.1 + foot.1) / 2.0,
        );
        let fill = if near { scales.body } else { scales.shade };
        p.joined(
            &[
                &tube(&[
                    (hip.0, hip.1, 8.2),
                    (knee.0, knee.1, 5.4),
                    (foot.0, foot.1, 3.8),
                ]),
                &ellipse((foot.0 + 3.0, foot.1 + 0.8), 6.8, 3.0),
            ],
            fill,
            scales.line,
        );
    }

    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, scales: &Scales) {
        let angle = if pose.wings >= 0.0 {
            lerp(164.0, 250.0, pose.wings)
        } else {
            lerp(164.0, 128.0, -pose.wings)
        };
        let open = pose.wings.abs().max(pose.flight * 0.7);
        let (sin, cos) = angle.to_radians().sin_cos();
        let pt = |along: f32, across: f32| {
            (
                at.0 + cos * along - sin * across,
                at.1 + sin * along + cos * across,
            )
        };
        let span = lerp(40.0, 52.0, open);
        let droop = lerp(15.0, 25.0, open);
        let wrist = pt(span * 0.42, -droop * 0.45);
        let fingers = [
            pt(span, -droop * 0.12),
            pt(span * 0.78, droop * 0.3),
            pt(span * 0.48, droop * 0.42),
        ];
        let wing = polygon(&[
            at,
            wrist,
            fingers[0],
            pt(span * 0.78, droop * 0.1),
            fingers[1],
            pt(span * 0.6, droop * 0.22),
            fingers[2],
            pt(span * 0.3, droop * 0.2),
            pt(span * 0.14, droop * 0.3),
        ]);
        let fill = if near {
            scales.body.mix(scales.crown, 0.3)
        } else {
            scales.shade
        };
        p.joined(&[&wing], fill, scales.line);
        for tip in fingers {
            p.stroke(&curve(&[wrist, tip]), scales.body, 1.5);
        }
        p.stroke(&curve(&[at, wrist, fingers[0]]), scales.crown, 2.2);
        // a hooked claw at the wrist
        let claw = leaf(wrist, 5.0, 1.4, angle - 70.0);
        p.joined(&[&claw], scales.belly, scales.line);
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, scales: &Scales, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 16.0
            + pose.curl * 6.0
            + pose.joy * pose.sway(1.7, 0.0) * 6.5;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);

            // a crown of long spines fanned out behind the head, the far half in shade
            let lay = -pose.droop * 14.0 + pose.joy * 6.0 + pose.power * 8.0;
            for (deg, len) in [(256.0, 15.0), (236.0, 22.0), (218.0, 27.0)] {
                let spine = leaf(o(-2.0, -6.0), len, 2.4, deg + lay);
                p.joined(&[&spine], scales.crown.mix(scales.shade, 0.3), scales.line);
            }
            for (deg, len) in [
                (246.0, 19.0),
                (227.0, 25.0),
                (208.0, 29.0),
                (190.0, 24.0),
                (172.0, 17.0),
                (156.0, 11.0),
            ] {
                let spine = leaf(o(-5.0, -2.0), len, 2.6, deg + lay);
                p.joined(&[&spine], scales.crown, scales.line);
            }

            // Lower jaw (slightly hooked parrot beak shape)
            let gape = pose
                .mouth
                .max(pose.heat * (0.45 + 0.25 * pose.sway(3.0, 0.0)));
            if gape > 0.03 {
                p.turned(o(6.0, 5.0), gape * 24.0, |p| {
                    let jaw = blob(&[
                        o(2.0, 3.0),
                        o(19.0, 3.5),
                        o(22.0, 6.5),
                        o(14.0, 9.0),
                        o(3.0, 8.5),
                    ]);
                    p.joined(&[&jaw], scales.belly, scales.line);
                    p.fill(&ellipse(o(12.0, 4.5), 6.8, 2.1), theme.love);
                });
            }

            // the nasal horn, behind the snout so it rises out of it
            let horn = leaf(o(15.0, -4.0), 12.0, 2.8, -78.0);
            p.joined(&[&horn], scales.crown, scales.line);

            let skull = blob(&[
                o(-9.0, 0.0),
                o(-6.0, -9.0),
                o(5.0, -9.5),
                o(15.0, -5.5),
                o(23.0, -2.0),
                o(27.5, 2.5),
                o(24.0, 6.0),
                o(10.0, 7.0),
                o(-6.0, 7.0),
            ]);
            p.joined(&[&skull], scales.body, scales.line);

            // the hooked tip of the beak
            let beak = blob(&[
                o(19.0, -1.8),
                o(24.0, -1.4),
                o(27.5, 2.5),
                o(25.0, 6.0),
                o(20.0, 5.0),
            ]);
            p.joined(&[&beak], scales.belly, scales.line);
            // a little spike on each cheek
            let cheek = leaf(o(-1.0, 5.0), 9.0, 2.2, 150.0 - pose.droop * 10.0);
            p.joined(&[&cheek], scales.crown, scales.line);

            p.dot(o(18.0, -1.5), 1.1, scales.line);
            p.stroke(
                &curve(&[o(20.5, 4.6), o(13.0, 4.8 + pose.joy * 1.8), o(6.0, 3.6)]),
                scales.line,
                1.4,
            );
            eye(p, o(5.5, -2.5), 4.2, theme.gold, 0.24, pose, theme);

            if pose.joy > 0.05 {
                p.fill(
                    &ellipse(o(1.5, 4.0), 3.4, 2.0),
                    scales.accent.alpha(pose.joy * 0.55),
                );
            }
        });
    }

    /// Under heavy load, it launches glowing magnesium spines into the air.
    fn spines_burst(p: &mut Painter, pose: &Pose, scales: &Scales) {
        if pose.power < 0.02 {
            return;
        }
        for i in 0..8 {
            let t = (pose.time * 1.3 + i as f32 / 8.0).fract();
            let angle = -135.0 + i as f32 * 28.0;
            let (sin, cos) = angle.to_radians().sin_cos();
            let dist = 26.0 + t * 44.0 * pose.power;
            let at = (76.0 + cos * dist, 80.0 + sin * dist);
            let dart = leaf(at, 9.0 * pose.power, 2.0 * pose.power, angle);
            p.stroke(&dart, scales.line, 1.6);
            p.fill(&dart, scales.crown.alpha(1.0 - t * 0.6));
        }
    }
}

impl Dragon for Nadder {
    fn name(&self) -> &'static str {
        "nadder"
    }

    fn about(&self) -> &'static str {
        "a Deadly Nadder with a fanned crown of spines and a nasal horn"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let scales = Scales::new(theme, pose);
        Self::spines_burst(p, pose, &scales);

        let body = Self::body(pose);
        let (hips, chest) = (body[0], body[2]);
        let skull = Self::skull(pose);
        let shoulder = (chest.0 - 6.0, chest.1 - 6.0);

        p.posed((0.0, 0.0), (0.0, -Self::lift(pose)), 0.0, (1.0, 1.0), |p| {
            Self::wing(
                p,
                (shoulder.0 + 4.0, shoulder.1 - 1.0),
                pose,
                false,
                &scales,
            );
            let afoot = pose.curl < 0.6;
            if afoot {
                Self::leg(p, pose, (hips.0 + 9.0, hips.1 + 6.0), 0.5, false, &scales);
            }
            if pose.curl <= 0.5 {
                Self::tail(p, pose, &scales);
            }

            let neck = [
                (chest.0 + 2.0, chest.1 - 3.0, 10.5),
                (
                    (chest.0 + skull.0) / 2.0 + 1.0,
                    (chest.1 + skull.1) / 2.0,
                    8.0,
                ),
                (skull.0 - 2.0, skull.1 + 2.0, 7.2),
            ];
            // a row of spikes down the back of the neck and along the spine, behind the body
            let ridge = crate::paint::along(
                &[
                    (skull.0 - 8.0, skull.1 + 2.0, 8.0),
                    (neck[1].0 - 5.0, neck[1].1 - 3.0, 10.0),
                    (chest.0 - 3.0, chest.1 - chest.2 + 2.0, 11.0),
                    (body[1].0, body[1].1 - body[1].2 + 2.0, 10.0),
                    (hips.0 - 6.0, hips.1 - hips.2 + 4.0, 8.0),
                ],
                2,
            );
            for (i, &(x, y, len)) in ridge.iter().enumerate().skip(1) {
                // pointing up and back, towards the tail
                let aft = (x - ridge[i - 1].0, y - ridge[i - 1].1);
                let deg = aft.1.atan2(aft.0).to_degrees() + 48.0;
                let spike = leaf((x, y), len, 2.0, deg);
                p.joined(&[&spike], scales.crown, scales.line);
            }
            p.joined(&[&tube(&body), &tube(&neck)], scales.body, scales.line);

            if afoot {
                let belly = tube(&[
                    (hips.0 + 5.0, hips.1 + hips.2 * 0.55, 3.0),
                    (body[1].0 + 2.0, body[1].1 + body[1].2 * 0.55, 4.0),
                    (chest.0 + 3.0, chest.1 + chest.2 * 0.45, 3.6),
                ]);
                p.fill(&belly, scales.belly);
                Self::leg(p, pose, (hips.0 - 2.0, hips.1 + 6.0), 0.0, true, &scales);
            }

            Self::wing(p, shoulder, pose, true, &scales);
            Self::head(p, skull, pose, &scales, theme);
            if pose.curl > 0.5 {
                Self::tail(p, pose, &scales);
            }
        });
    }
}
