use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A tall wader on heron legs, with a long beak and a lantern hung from its tail.
pub struct Flint;

struct Plumage {
    body: Colour,
    shade: Colour,
    pale: Colour,
    beak: Colour,
    flame: Colour,
    line: Colour,
}

impl Plumage {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.4)
                .mix(theme.gold, pose.heat * 0.2)
        };
        Self {
            body: mood(theme.love),
            shade: mood(theme.love.mix(theme.overlay, 0.5)),
            pale: mood(theme.rose),
            beak: mood(theme.gold.mix(theme.overlay, 0.15)),
            flame: theme.gold.mix(theme.text, 0.25),
            line: theme.base,
        }
    }
}

impl Flint {
    fn lift(pose: &Pose) -> f32 {
        let step = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 1.6;
        pose.hop + step + pose.flight * (4.0 + pose.sway(0.8, 0.0) * 2.0)
    }

    fn body(pose: &Pose) -> Point {
        blend(
            (72.0, 74.0 + pose.droop * 8.0 - pose.breath * 0.6),
            (72.0, 108.0 - pose.breath * 0.6),
            pose.curl,
        )
    }

    fn skull(pose: &Pose) -> Point {
        let awake = (
            106.0 + pose.gaze.0 * 3.0 + pose.flight * 6.0,
            32.0 + pose.gaze.1 * 4.0 + pose.droop * 34.0 + pose.flight * 14.0,
        );
        // asleep it turns its neck down and rests its beak on its breast
        blend(awake, (100.0, 100.0 - pose.breath * 0.6), pose.curl)
    }

    fn leg(p: &mut Painter, hip: Point, pose: &Pose, phase: f32, near: bool, plumage: &Plumage) {
        let turn = (pose.gait + phase) * std::f32::consts::TAU;
        let raise = turn.sin().max(0.0) * pose.stride;
        let stand = (
            hip.0 + 2.0 + turn.cos() * 11.0 * pose.stride,
            GROUND - 2.5 - raise * 12.0,
        );
        // legs trail out behind in the air
        let foot = blend(stand, (hip.0 - 30.0, hip.1 + 17.0), pose.flight);
        // a wader's backward knee
        let knee = (
            (hip.0 + foot.0) / 2.0 - 5.0 * (1.0 - pose.flight) + raise * 9.0,
            (hip.1 + foot.1) / 2.0 - raise * 3.0,
        );
        let fill = if near {
            plumage.beak
        } else {
            plumage.beak.mix(plumage.line, 0.35)
        };
        let toes = [
            curve(&[foot, (foot.0 + 10.0, foot.1 + 1.0)]),
            curve(&[foot, (foot.0 - 5.0, foot.1 + 1.0)]),
        ];
        let shin = [curve(&[hip, knee]), curve(&[knee, foot])];
        for part in shin.iter().chain(&toes) {
            p.stroke(part, plumage.line, 7.0);
        }
        for part in shin.iter().chain(&toes) {
            p.stroke(part, fill, 3.2);
        }
        p.dot(knee, 2.8, fill);
    }

    /// Where the lantern hangs. It swings behind on the end of the tail.
    fn lantern(p: &mut Painter, hook: Point, pose: &Pose, plumage: &Plumage, theme: &Theme) {
        let swing = pose.sway(0.45, 0.1) * 7.0 + pose.stride * pose.sway(1.4, 0.0) * 8.0;
        let level = lerp(0.75, 0.3, pose.curl.max(pose.droop)) + pose.sway(1.9, 0.0) * 0.06;
        let light = level + pose.power * 0.6 + pose.joy * 0.2;
        let at = (hook.0, hook.1 + 13.0);
        p.posed(hook, (0.0, 0.0), swing, (1.0, 1.0), |p| {
            p.glow(
                at,
                15.0 + light * 13.0,
                plumage.flame.alpha(light.min(1.0) * 0.75),
            );
            p.stroke(&curve(&[hook, (at.0, at.1 - 7.0)]), plumage.line, 2.4);
            let glass = blob(&[
                (at.0 - 6.0, at.1 - 6.0),
                (at.0 + 6.0, at.1 - 6.0),
                (at.0 + 8.0, at.1 + 1.0),
                (at.0 + 5.0, at.1 + 8.0),
                (at.0 - 5.0, at.1 + 8.0),
                (at.0 - 8.0, at.1 + 1.0),
            ]);
            p.joined(
                &[&glass],
                theme.overlay.mix(plumage.flame, light.min(1.0)),
                plumage.line,
            );
            let height = 4.0 + light * 4.0 + pose.sway(3.3, 0.0) * 0.8;
            p.fill(
                &leaf((at.0, at.1 + 6.0), height + 3.0, 2.8, -90.0),
                theme.love,
            );
            p.fill(&leaf((at.0, at.1 + 6.0), height, 1.7, -90.0), theme.text);
            for y in [-6.5, 8.0] {
                p.stroke(
                    &curve(&[(at.0 - 5.0, at.1 + y), (at.0 + 5.0, at.1 + y)]),
                    plumage.line,
                    5.2,
                );
                p.stroke(
                    &curve(&[(at.0 - 5.0, at.1 + y), (at.0 + 5.0, at.1 + y)]),
                    plumage.beak,
                    1.8,
                );
            }
        });
        // Under heavy load it throws sparks.
        if pose.power > 0.02 {
            for i in 0..14 {
                let seed = i as f32 * 0.618_034;
                let t = (pose.time * 1.1 + seed).fract();
                let angle = -std::f32::consts::FRAC_PI_2 + ((seed * 5.0).fract() - 0.5) * 2.6;
                let reach = t * 46.0 * pose.power;
                let spark = (
                    at.0 + angle.cos() * reach,
                    at.1 + angle.sin() * reach + t * t * 34.0,
                );
                let trail = (
                    spark.0 - angle.cos() * 5.0 * (1.0 - t),
                    spark.1 - angle.sin() * 5.0 * (1.0 - t),
                );
                let colour = if i % 3 == 0 { theme.text } else { theme.gold };
                p.stroke(
                    &curve(&[trail, spark]),
                    colour.alpha((1.0 - t) * pose.power),
                    2.2,
                );
            }
        }
    }

    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, plumage: &Plumage) {
        let angle = if pose.wings >= 0.0 {
            lerp(160.0, 262.0, pose.wings)
        } else {
            lerp(160.0, 118.0, -pose.wings)
        };
        let open = pose.wings.abs().max(pose.flight * 0.7);
        // long flight feathers under short coverts
        for (row, (count, length, width)) in
            [(5, 45.0, 5.4), (3, 26.0, 5.6)].into_iter().enumerate()
        {
            for i in 0..count {
                let t = i as f32 / (count - 1) as f32;
                let fan = (t - 0.5) * lerp(20.0, 72.0, open);
                let reach = length * (1.0 - (t - 0.35).abs() * 0.35);
                let mut colour = match (row, i % 2) {
                    (0, 0) => plumage.shade,
                    (0, _) => plumage.shade.mix(plumage.body, 0.4),
                    _ => plumage.pale,
                };
                if !near {
                    colour = colour.mix(plumage.line, 0.35);
                }
                p.joined(
                    &[&leaf(at, reach, width, angle - fan)],
                    colour,
                    plumage.line,
                );
            }
        }
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, plumage: &Plumage, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 20.0
            + pose.curl * 34.0
            + pose.joy * pose.sway(1.6, 0.0) * 6.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            // a pair of long head plumes
            for (i, degrees) in [198.0, 180.0].into_iter().enumerate() {
                let ruffle = pose.sway(0.5, i as f32 * 0.3) * 4.0 + pose.joy * 14.0;
                let limp = (pose.droop + pose.curl) * -18.0;
                let plume = leaf(
                    o(-4.0, -4.0 + i as f32 * 3.0),
                    25.0,
                    3.2,
                    degrees + ruffle + limp,
                );
                p.joined(
                    &[&plume],
                    if i == 0 { plumage.shade } else { plumage.pale },
                    plumage.line,
                );
            }
            let gape = pose
                .mouth
                .max(pose.heat * (0.45 + 0.25 * pose.sway(3.0, 0.0)));
            p.turned(o(6.0, 2.0), gape * 20.0, |p| {
                let lower = blob(&[
                    o(5.0, 1.5),
                    o(20.0, 2.6),
                    o(33.0, 4.6),
                    o(18.0, 6.0),
                    o(5.0, 6.0),
                ]);
                p.joined(
                    &[&lower],
                    plumage.beak.mix(plumage.line, 0.25),
                    plumage.line,
                );
            });
            p.turned(o(6.0, 1.0), gape * -7.0, |p| {
                let upper = blob(&[
                    o(5.0, -5.5),
                    o(20.0, -2.0),
                    o(37.0, 4.2),
                    o(20.0, 3.6),
                    o(5.0, 3.0),
                ]);
                p.joined(&[&upper], plumage.beak, plumage.line);
                p.dot(o(13.0, -1.4), 1.0, plumage.line);
            });
            p.joined(&[&ellipse(at, 10.5, 9.0)], plumage.body, plumage.line);
            // a pale mask round the eye
            p.fill(&ellipse(o(3.0, 0.6), 6.6, 5.6), plumage.pale);
            if pose.joy > 0.05 || pose.heat > 0.05 {
                p.fill(
                    &ellipse(o(-2.0, 5.0), 3.2, 1.9),
                    theme.gold.alpha(pose.joy.max(pose.heat) * 0.8),
                );
            }
            eye(p, o(3.0, -0.6), 3.7, theme.foam, pose, theme);
        });
    }
}

impl Dragon for Flint {
    fn name(&self) -> &'static str {
        "flint"
    }

    fn about(&self) -> &'static str {
        "a tall wading dragon with a lantern on its tail"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let plumage = Plumage::new(theme, pose);
        let body = Self::body(pose);
        let skull = Self::skull(pose);

        p.posed((0.0, 0.0), (0.0, -Self::lift(pose)), 0.0, (1.0, 1.0), |p| {
            let shoulder = (body.0 + 8.0, body.1 - 6.0);
            Self::wing(
                p,
                (shoulder.0 + 5.0, shoulder.1 - 1.0),
                pose,
                false,
                &plumage,
            );
            if pose.curl < 0.5 {
                let hip = (body.0, body.1 + 10.0 + pose.curl * 10.0);
                Self::leg(p, (hip.0 + 5.0, hip.1), pose, 0.5, false, &plumage);
                Self::leg(p, (hip.0 - 4.0, hip.1), pose, 0.0, true, &plumage);
            }

            // the tail arches up and over, with the lantern on its end
            let wag = pose.sway(0.35, 0.0) * 1.5 + pose.joy * pose.sway(2.2, 0.0) * 4.0;
            let sag = pose.droop * 16.0;
            let tail = between(
                [
                    (body.0 - 12.0, body.1 + 2.0, 8.0),
                    (44.0, 74.0 + sag, 4.6),
                    (32.0, 58.0 + sag + wag, 3.2),
                    (21.0, 56.0 + sag * 1.6 + wag, 2.4),
                    (17.0, 65.0 + sag * 1.6 + wag, 1.8),
                ],
                [
                    (body.0 - 12.0, body.1 + 3.0, 8.0),
                    (45.0, 107.0, 4.6),
                    (35.0, 94.0, 3.2),
                    (26.0, 90.0, 2.4),
                    (21.0, 96.0, 1.8),
                ],
                pose.curl,
            );
            let hook = (tail[4].0, tail[4].1);
            Self::lantern(p, hook, pose, &plumage, theme);
            p.joined(&[&tube(&tail)], plumage.body, plumage.line);

            let round = 1.0 + pose.puff * 0.35 + pose.breath * 0.02;
            let trunk = tube(&[
                (body.0 - 13.0, body.1 + 2.0, 9.0 * round),
                (body.0, body.1, 15.0 * round),
                (body.0 + 12.0, body.1 - 4.0, 12.0 * round),
            ]);
            let neck = between(
                [
                    (body.0 + 12.0, body.1 - 5.0, 10.0),
                    (95.0, 62.0 + pose.droop * 6.0, 6.2),
                    (92.0 + pose.flight * 8.0, 47.0 + pose.droop * 20.0, 5.2),
                    (skull.0 - 4.0, skull.1 + 3.0, 5.6),
                ],
                [
                    (body.0 + 12.0, body.1 - 3.0, 10.0),
                    (91.0, 97.0, 6.5),
                    (91.0, 91.0, 5.6),
                    (skull.0 - 4.0, skull.1 - 1.0, 5.6),
                ],
                pose.curl,
            );
            p.joined(&[&trunk, &tube(&neck)], plumage.body, plumage.line);
            // breast feathers
            for i in 0..3 {
                let at = (
                    body.0 + 17.0 - i as f32 * 5.0,
                    body.1 - 4.0 + i as f32 * 5.0,
                );
                let tuft = leaf(at, 13.0, 4.0, 98.0 + pose.sway(0.4, i as f32 * 0.2) * 4.0);
                p.joined(&[&tuft], plumage.pale, plumage.line);
            }
            Self::wing(p, shoulder, pose, true, &plumage);
            Self::head(p, skull, pose, &plumage, theme);
        });
    }
}
