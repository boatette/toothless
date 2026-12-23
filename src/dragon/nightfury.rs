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
            eyes: theme.foam.mix(theme.gold, 0.18),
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
            [(58.0, 92.0, 12.5), (78.0, 90.0, 13.5), (96.0, 86.0, 13.0)],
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
            116.0 + pose.gaze.0 * 2.2 + pose.flight * 5.0,
            60.0 + pose.gaze.1 * 3.0 + pose.droop * 22.0 - pose.breath + pose.flight * 6.0,
        );
        blend(awake, (112.0, 111.0 - pose.breath * 0.5), pose.curl)
    }

    fn tail(p: &mut Painter, pose: &Pose, scales: &Scales) {
        let wag = pose.sway(0.45, 0.1) * 3.0 + pose.joy * pose.sway(2.6, 0.0) * 5.5;
        let sag = pose.droop * 18.0;
        let spine = between(
            [
                (50.0, 94.0, 8.5),
                (36.0, 98.0, 5.8),
                (23.0 + wag * 0.4, 91.0 + sag * 0.5, 4.0),
                (17.0 + wag * 0.9, 77.0 + sag * 0.8, 3.0),
                (21.0 + wag, 66.0 + sag, 2.2),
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

        // Twin tailfins: sleek dark fin + iconic red prosthetic fin
        let left_fin = leaf((tip.0, tip.1), 16.0, 6.5, heading - 34.0);
        let right_fin = leaf((tip.0, tip.1), 16.0, 6.5, heading + 34.0);
        p.joined(&[&left_fin], scales.body, scales.line);
        p.joined(&[&right_fin], scales.prosthetic, scales.line);

        // little emblem stripe on the prosthetic fin
        let (sin, cos) = (heading + 34.0).to_radians().sin_cos();
        let rib = curve(&[
            (tip.0 + cos * 3.0, tip.1 + sin * 3.0),
            (tip.0 + cos * 12.0, tip.1 + sin * 12.0),
        ]);
        p.stroke(&rib, scales.line.alpha(0.6), 1.3);

        p.joined(&[&tube(&spine)], scales.body, scales.line);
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
                    (hip.0, hip.1, 7.2),
                    (knee.0, knee.1, 5.2),
                    (foot.0, foot.1, 4.0),
                ]),
                &ellipse((foot.0 + 2.5, foot.1 + 0.8), 6.2, 3.2),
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
        let span = lerp(42.0, 56.0, open);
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
        let fill = if near {
            scales.membrane
        } else {
            scales.shade
        };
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
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            let perk = -pose.droop * 22.0 + pose.joy * 10.0;

            // Signature wide rounded ear-plates + small outer nubs
            let far_ear = leaf(o(2.0, -7.0), 21.0, 4.8, 224.0 + perk * 0.5);
            let near_ear = leaf(o(-6.0, -6.0), 22.0, 5.2, 206.0 + perk);
            let nub_hi = leaf(o(-8.0, -1.0), 11.0, 2.8, 190.0 + perk);
            let nub_lo = leaf(o(-8.0, 4.0), 9.0, 2.4, 174.0 + perk);
            p.joined(&[&far_ear], scales.shade, scales.line);
            p.joined(&[&near_ear, &nub_hi, &nub_lo], scales.body, scales.line);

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
                o(-11.0, 0.0),
                o(-8.0, -9.5),
                o(4.0, -11.0),
                o(16.0, -5.5),
                o(25.0, 1.0),
                o(22.0, 6.5),
                o(10.0, 8.5),
                o(-6.0, 8.0),
            ]);
            p.joined(&[&skull], scales.body, scales.line);

            // Subtle snout highlight & nostril
            p.dot(o(21.5, 1.0), 1.4, scales.line);
            let smile = 1.0 + pose.joy * 2.2 - pose.droop * 1.8;
            p.stroke(
                &curve(&[o(22.0, 5.0), o(15.0, 5.0 + smile), o(8.0, 4.2)]),
                scales.line,
                1.4,
            );
            // Large expressive Night Fury eye
            eye(p, o(7.0, -2.5), 4.9, scales.eyes, pose, theme);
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
                (chest.0 + 1.0, chest.1 - 3.0, 10.5),
                (
                    (chest.0 + skull.0) / 2.0,
                    (chest.1 + skull.1) / 2.0,
                    8.5,
                ),
                (skull.0 - 2.0, skull.1 + 1.0, 7.8),
            ];
            p.joined(&[&tube(&body), &tube(&neck)], scales.body, scales.line);

            // Dorsal spikes that light up under heavy load
            let ridge_colour = scales.body.mix(scales.plasma, pose.power * 0.9);
            for (x, y, size, deg) in [
                (hips.0 - 2.0, hips.1 - hips.2 + 2.0, 8.0, -108.0),
                (body[1].0, body[1].1 - body[1].2 + 2.0, 9.0, -102.0),
                (chest.0 - 2.0, chest.1 - chest.2 + 2.0, 8.5, -96.0),
            ] {
                let fin = leaf((x, y), size, 3.0, deg);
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
