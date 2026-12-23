use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, polygon, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A sleek obsidian Night Fury: wide ear-plates, sweeping bat wings, and a red prosthetic tailfin.
pub struct NightFury;

struct Scales {
    body: Colour,
    shade: Colour,
    belly: Colour,
    membrane: Colour,
    prosthetic: Colour,
    eyes: Colour,
    plasma: Colour,
    line: Colour,
}

impl Scales {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.25)
                .mix(theme.love, pose.heat * 0.14)
        };
        Self {
            body: mood(theme.surface.mix(theme.overlay, 0.55)),
            shade: mood(theme.base.mix(theme.surface, 0.65)),
            belly: mood(theme.overlay.mix(theme.muted, 0.28)),
            membrane: mood(theme.surface.mix(theme.iris, 0.12)),
            prosthetic: mood(theme.love),
            // a Night Fury's eyes are a yellow-green the theme doesn't have, so make one
            eyes: Colour {
                r: theme.foam.r * 0.85,
                g: theme.gold.g.max(theme.foam.g),
                b: theme.gold.b * 0.45,
                a: 1.0,
            },
            plasma: theme.iris.mix(theme.foam, 0.35),
            line: theme.base,
        }
    }
}

impl NightFury {
    fn lift(pose: &Pose) -> f32 {
        let bob = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 2.2;
        pose.hop + bob + pose.flight * (10.0 + pose.sway(1.0, 0.0) * 2.5)
    }

    fn body(pose: &Pose) -> [(f32, f32, f32); 3] {
        let breath = pose.breath * lerp(0.9, 2.0, pose.curl);
        let round = 1.0 + pose.puff * 0.26;
        let sag = pose.droop * 4.5;
        let mut body = between(
            [(58.0, 99.0, 13.5), (78.0, 98.0, 14.5), (96.0, 95.0, 13.5)],
            [
                (58.0, 108.0, 13.0),
                (78.0, 106.0, 15.5),
                (96.0, 109.0, 12.5),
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
            117.0 + pose.gaze.0 * 2.2 + pose.flight * 5.0,
            70.0 + pose.gaze.1 * 3.0 + pose.droop * 22.0 - pose.breath + pose.flight * 6.0,
        );
        blend(awake, (112.0, 111.0 - pose.breath * 0.5), pose.curl)
    }

    fn tail(p: &mut Painter, pose: &Pose, scales: &Scales) {
        let wag = pose.sway(0.45, 0.1) * 3.0 + pose.joy * pose.sway(2.6, 0.0) * 5.5;
        let sag = pose.droop * 18.0;
        let spine = between(
            [
                (52.0, 100.0, 10.0),
                (39.0, 108.0, 7.6),
                (27.0 + wag * 0.4, 108.0 + sag * 0.3, 5.4),
                (19.0 + wag * 0.8, 100.0 + sag * 0.6, 4.0),
                (21.0 + wag, 87.0 + sag, 2.8),
            ],
            [
                (48.0, 111.0, 8.5),
                (45.0, 118.0, 6.0),
                (62.0, 120.5, 4.5),
                (82.0, 121.0, 3.5),
                (96.0, 118.0, 2.4),
            ],
            pose.curl,
        );
        let tip = spine[4];
        let prev = spine[3];
        let heading = (tip.1 - prev.1).atan2(tip.0 - prev.0).to_degrees();

        // the far one of each pair of fins, behind the tail
        let fins = |p: &mut Painter, side: f32, fill: Colour| {
            let mid = spine[2];
            let before = spine[1];
            let along = (mid.1 - before.1).atan2(mid.0 - before.0).to_degrees();
            let small = leaf((mid.0, mid.1), 11.0, 4.6, along + 180.0 + side * 40.0);
            p.joined(&[&small], fill, scales.line);
            let big = leaf((tip.0, tip.1), 17.0, 7.5, heading + side * 38.0);
            p.joined(&[&big], fill, scales.line);
        };
        fins(p, 1.0, scales.shade);
        p.joined(&[&tube(&spine)], scales.body, scales.line);

        // the near fins: the left tailfin is the red prosthetic, struts and all
        let mid = spine[2];
        let before = spine[1];
        let along = (mid.1 - before.1).atan2(mid.0 - before.0).to_degrees();
        let small = leaf((mid.0, mid.1), 11.0, 4.6, along + 180.0 - 40.0);
        p.joined(&[&small], scales.body, scales.line);
        let fin = leaf((tip.0, tip.1), 17.0, 7.5, heading - 38.0);
        p.joined(&[&fin], scales.prosthetic, scales.line);
        for (spread, reach) in [(-14.0_f32, 13.0), (0.0, 15.0), (14.0, 12.0)] {
            let (sin, cos) = (heading - 38.0 + spread).to_radians().sin_cos();
            let strut = curve(&[
                (tip.0 + cos * 2.5, tip.1 + sin * 2.5),
                (tip.0 + cos * reach, tip.1 + sin * reach),
            ]);
            p.stroke(&strut, scales.line.alpha(0.55), 1.1);
        }
    }

    fn leg(p: &mut Painter, pose: &Pose, hip: Point, phase: f32, near: bool, scales: &Scales) {
        let turn = (pose.gait + phase) * std::f32::consts::TAU;
        let reach = turn.cos() * 8.0 * pose.stride;
        let raise = turn.sin().max(0.0) * 6.0 * pose.stride;
        let standing = (hip.0 + reach, GROUND - 4.0 - raise);
        let tucked = (hip.0 - 10.0, hip.1 + 17.0);
        let foot = blend(standing, tucked, pose.flight);
        let knee = (
            (hip.0 + foot.0) / 2.0 + lerp(-2.0, 3.0, pose.flight),
            (hip.1 + foot.1) / 2.0,
        );
        let fill = if near { scales.body } else { scales.shade };
        p.joined(
            &[
                &tube(&[
                    (hip.0, hip.1, 8.4),
                    (knee.0, knee.1, 6.4),
                    (foot.0, foot.1, 5.0),
                ]),
                &ellipse((foot.0 + 3.0, foot.1 + 0.6), 7.4, 3.8),
            ],
            fill,
            scales.line,
        );
    }

    /// Broad sweeping bat wing with scalloped trailing edge.
    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, scales: &Scales) {
        let angle = if pose.wings >= 0.0 {
            lerp(158.0, 248.0, pose.wings)
        } else {
            lerp(158.0, 126.0, -pose.wings)
        };
        let open = pose.wings.abs().max(pose.flight * 0.7);
        let (sin, cos) = angle.to_radians().sin_cos();
        let pt = |along: f32, across: f32| {
            (
                at.0 + cos * along - sin * across,
                at.1 + sin * along + cos * across,
            )
        };
        let span = lerp(44.0, 60.0, open);
        let droop = lerp(16.0, 28.0, open);
        let wing = polygon(&[
            at,
            pt(span * 0.45, -droop * 0.45),
            pt(span, -droop * 0.15),
            pt(span * 0.72, droop * 0.28),
            pt(span * 0.62, droop * 0.12),
            pt(span * 0.42, droop * 0.42),
            pt(span * 0.3, droop * 0.2),
            pt(span * 0.14, droop * 0.36),
        ]);
        let fill = if near { scales.membrane } else { scales.shade };
        p.joined(&[&wing], fill, scales.line);

        // wing fingers radiating from the wrist
        let wrist = pt(span * 0.45, -droop * 0.45);
        for tip in [
            pt(span, -droop * 0.15),
            pt(span * 0.72, droop * 0.28),
            pt(span * 0.42, droop * 0.42),
        ] {
            p.stroke(&curve(&[wrist, tip]), scales.body, 1.5);
        }
        p.stroke(&curve(&[at, wrist]), scales.body, 2.2);
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, scales: &Scales, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 15.0
            + pose.curl * 6.0
            + pose.joy * pose.sway(1.6, 0.0) * 6.0;
        p.posed(at, (0.0, 0.0), tilt, (1.18, 1.18), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            let perk = -pose.droop * 22.0 + pose.joy * 10.0;

            // Signature wide rounded ear-plates + small outer nubs
            let far_ear = leaf(o(1.0, -9.0), 22.0, 6.0, 222.0 + perk * 0.5);
            let near_ear = leaf(o(-5.0, -8.0), 24.0, 6.4, 204.0 + perk);
            let nub_hi = leaf(o(-9.0, -2.0), 12.0, 3.4, 186.0 + perk);
            let nub_lo = leaf(o(-8.0, 4.0), 10.0, 2.8, 168.0 + perk);
            let jowl = leaf(o(-3.0, 7.0), 8.0, 2.4, 150.0 + perk * 0.5);
            p.joined(&[&far_ear], scales.shade, scales.line);
            p.joined(
                &[&near_ear, &nub_hi, &nub_lo, &jowl],
                scales.body,
                scales.line,
            );

            let gape = pose
                .mouth
                .max(pose.heat * (0.4 + 0.25 * pose.sway(3.0, 0.0)))
                .max(pose.power * 0.55);
            if gape > 0.03 {
                p.turned(o(6.0, 5.0), gape * 26.0, |p| {
                    let jaw = blob(&[
                        o(2.0, 3.0),
                        o(19.0, 4.0),
                        o(22.0, 7.0),
                        o(15.0, 10.0),
                        o(3.0, 10.0),
                    ]);
                    p.joined(&[&jaw], scales.shade, scales.line);
                    let glow = if pose.power > 0.15 {
                        scales.plasma
                    } else {
                        theme.love
                    };
                    p.fill(&ellipse(o(13.0, 5.0), 7.0, 2.4), glow);
                });
            }

            // Wide sleek rounded skull
            let skull = blob(&[
                o(-11.0, 1.0),
                o(-8.0, -10.0),
                o(4.0, -12.5),
                o(15.0, -8.0),
                o(23.0, -1.5),
                o(23.0, 5.5),
                o(11.0, 9.0),
                o(-6.0, 9.0),
            ]);
            p.joined(&[&skull], scales.body, scales.line);

            // Subtle snout highlight & nostril
            p.dot(o(21.0, -0.5), 1.1, scales.line);
            p.dot(o(19.0, -1.8), 0.9, scales.line.alpha(0.7));
            let smile = 1.0 + pose.joy * 2.6 - pose.droop * 1.8;
            p.stroke(
                &curve(&[o(22.5, 4.5), o(14.0, 5.0 + smile), o(5.0, 3.6)]),
                scales.line,
                1.4,
            );
            // big eyes whose pupils narrow to slits when it's worked up
            let wary = pose.power.max(pose.heat * 0.6).max(pose.puff * 0.5);
            eye(
                p,
                o(8.0, -3.0),
                5.8,
                scales.eyes,
                lerp(0.44, 0.15, wary),
                pose,
                theme,
            );
        });
    }

    /// Under heavy load, dorsal ridges glow blue-violet and plasma sparks crackle from the mouth.
    fn plasma(p: &mut Painter, head: Point, pose: &Pose, scales: &Scales, theme: &Theme) {
        if pose.power < 0.02 {
            return;
        }
        let mouth = (head.0 + 24.0, head.1 + 4.0);
        p.glow(mouth, 18.0 * pose.power, scales.plasma);
        for i in 0..6 {
            let t = (pose.time * 1.4 + i as f32 / 6.0).fract();
            let angle = (i as f32 - 2.5) * 0.24;
            let dist = 8.0 + t * 24.0 * pose.power;
            let at = (mouth.0 + angle.cos() * dist, mouth.1 + angle.sin() * dist);
            let r = (1.0 - t) * 4.2 * pose.power;
            p.dot(at, r, scales.plasma.alpha(1.0 - t * 0.7));
            p.dot(at, r * 0.45, theme.text.alpha(1.0 - t));
        }
    }
}

impl Dragon for NightFury {
    fn name(&self) -> &'static str {
        "nightfury"
    }

    fn about(&self) -> &'static str {
        "a sleek Night Fury with wide ear-plates and a red prosthetic tailfin"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let scales = Scales::new(theme, pose);
        let body = Self::body(pose);
        let (hips, chest) = (body[0], body[2]);
        let skull = Self::skull(pose);
        let shoulder = (chest.0 - 8.0, chest.1 - 7.0);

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
                let drop = 5.0 + pose.curl * 9.0;
                Self::leg(p, pose, (hips.0 + 8.0, hips.1 + drop), 0.5, false, &scales);
                Self::leg(
                    p,
                    pose,
                    (chest.0 + 5.0, chest.1 + drop),
                    0.0,
                    false,
                    &scales,
                );
            }
            if pose.curl <= 0.5 {
                Self::tail(p, pose, &scales);
            }

            let neck = [
                (chest.0 + 1.0, chest.1 - 3.0, 10.5),
                ((chest.0 + skull.0) / 2.0, (chest.1 + skull.1) / 2.0, 8.5),
                (skull.0 - 2.0, skull.1 + 1.0, 7.8),
            ];
            p.joined(&[&tube(&body), &tube(&neck)], scales.body, scales.line);

            // Dorsal spikes that light up under heavy load
            let ridge_colour = scales.body.mix(scales.plasma, pose.power * 0.9);
            for (x, y, size, deg) in [
                (hips.0 - 8.0, hips.1 - hips.2 + 3.0, 5.5, -124.0),
                (hips.0 + 1.0, hips.1 - hips.2 + 1.5, 6.5, -112.0),
                (body[1].0 - 4.0, body[1].1 - body[1].2 + 1.5, 7.0, -104.0),
                (body[1].0 + 6.0, body[1].1 - body[1].2 + 1.5, 7.0, -100.0),
                (chest.0 - 1.0, chest.1 - chest.2 + 2.0, 6.5, -96.0),
            ] {
                let fin = leaf((x, y), size, 2.6, deg);
                p.joined(&[&fin], ridge_colour, scales.line);
            }

            if afoot {
                let belly = tube(&[
                    (hips.0 + 5.0, hips.1 + hips.2 * 0.62, 2.5),
                    (body[1].0, body[1].1 + body[1].2 * 0.65, 3.4),
                    (chest.0, chest.1 + chest.2 * 0.6, 3.2),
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
            Self::plasma(p, skull, pose, &scales, theme);
        });
    }
}
