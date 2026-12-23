use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A moth of a dragon: feathery antennae, a fuzzy collar and broad patterned wings.
pub struct Tansy;

struct Down {
    fur: Colour,
    shade: Colour,
    pale: Colour,
    wing: Colour,
    rim: Colour,
    spot: Colour,
    line: Colour,
}

impl Down {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.love, pose.heat * 0.25)
        };
        Self {
            fur: mood(theme.gold.mix(theme.text, 0.12)),
            shade: mood(theme.gold.mix(theme.overlay, 0.42)),
            pale: mood(theme.text),
            wing: mood(theme.iris),
            rim: mood(theme.iris.mix(theme.overlay, 0.5)),
            spot: mood(theme.gold),
            line: theme.base,
        }
    }
}

impl Tansy {
    fn lift(pose: &Pose) -> f32 {
        pose.hop + pose.flight * (5.0 + pose.sway(0.8, 0.0) * 2.0)
    }

    fn chest(pose: &Pose) -> Point {
        blend((86.0, 88.0 + pose.droop * 5.0), (86.0, 109.0), pose.curl)
    }

    fn skull(pose: &Pose) -> Point {
        let awake = (
            105.0 + pose.gaze.0 * 2.5,
            64.0 + pose.gaze.1 * 3.0 + pose.droop * 17.0 - pose.breath,
        );
        blend(awake, (108.0, 110.0 - pose.breath * 0.7), pose.curl)
    }

    /// Fore and hind wing, hinged at the shoulder. Closed they stand up behind it, as
    /// a resting moth's do; asleep they lie over it like a blanket.
    fn wings(p: &mut Painter, at: Point, pose: &Pose, near: bool, down: &Down) {
        let beat = pose.wings;
        let idle = pose.sway(0.22, 0.0) * 3.0 * (1.0 - pose.curl);
        let turn = lerp(
            -6.0 - pose.flight * 14.0 - beat * 20.0 + idle,
            -52.0,
            pose.curl,
        ) - pose.droop * 34.0
            + if near { 0.0 } else { 13.0 };
        // seen edge on through the middle of a beat
        let spread = lerp(1.0, 0.72 + 0.28 * beat.abs(), pose.flight);
        let size = lerp(1.0, 0.86, pose.curl.max(pose.flight * 0.6));
        let tint = |c: Colour| if near { c } else { c.mix(down.line, 0.32) };
        p.posed(at, (0.0, 0.0), turn, (size, size * spread), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            let hind = blob(&[
                o(0.0, 0.0),
                o(-20.0, -10.0),
                o(-42.0, -9.0),
                o(-50.0, 4.0),
                o(-40.0, 15.0),
                o(-20.0, 13.0),
            ]);
            p.joined(&[&hind], tint(down.rim), down.line);
            p.fill(
                &blob(&[
                    o(-6.0, 1.0),
                    o(-22.0, -5.0),
                    o(-38.0, -3.0),
                    o(-41.0, 4.0),
                    o(-34.0, 9.5),
                    o(-19.0, 8.5),
                ]),
                tint(down.wing.mix(down.rim, 0.35)),
            );
            let fore = blob(&[
                o(2.0, 2.0),
                o(-3.0, -26.0),
                o(-16.0, -50.0),
                o(-35.0, -56.0),
                o(-46.0, -45.0),
                o(-44.0, -25.0),
                o(-24.0, -5.0),
            ]);
            p.joined(&[&fore], tint(down.rim), down.line);
            p.fill(
                &blob(&[
                    o(-2.0, -5.0),
                    o(-8.0, -26.0),
                    o(-19.0, -43.0),
                    o(-33.0, -48.0),
                    o(-39.0, -41.0),
                    o(-37.0, -26.0),
                    o(-22.0, -10.0),
                ]),
                tint(down.wing),
            );
            // a crescent moon, not an eyespot, and veins running to the edge
            let moon = o(-27.0, -34.0);
            p.dot(moon, 7.4, tint(down.spot));
            p.dot((moon.0 + 3.4, moon.1 - 1.8), 6.0, tint(down.wing));
            for (a, b) in [
                (o(-5.0, -8.0), o(-12.0, -28.0)),
                (o(-8.0, -7.0), o(-29.0, -20.0)),
                (o(-10.0, 0.5), o(-34.0, 1.5)),
            ] {
                p.stroke(&curve(&[a, b]), tint(down.rim), 1.8);
            }
        });
    }

    fn antenna(p: &mut Painter, root: Point, pose: &Pose, near: bool, down: &Down) {
        let limp = pose.droop.max(pose.curl * 0.75);
        let twitch = pose.sway(0.5, if near { 0.0 } else { 0.3 }) * 3.0 + pose.joy * 5.0;
        let stem: Vec<Point> = (0..6)
            .map(|i| {
                let t = i as f32 / 5.0;
                (
                    root.0 + t * 17.0 + (t * t) * 7.0 + twitch * t * 0.5,
                    root.1 - (t * 1.7).sin() * lerp(23.0, 7.0, limp) + limp * t * 9.0,
                )
            })
            .collect();
        let colour = if near { down.pale } else { down.shade };
        for pass in 0..2 {
            let (ink, extra) = if pass == 0 {
                (down.line, 2.6)
            } else {
                (colour, 0.0)
            };
            for (i, pair) in stem.windows(2).enumerate() {
                let heading = (pair[1].1 - pair[0].1).atan2(pair[1].0 - pair[0].0);
                let length = 8.0 - i as f32 * 1.0;
                for side in [-1.0, 1.0] {
                    let angle = heading + side * 1.0;
                    let tip = (
                        pair[1].0 + angle.cos() * length,
                        pair[1].1 + angle.sin() * length,
                    );
                    p.stroke(&curve(&[pair[1], tip]), ink, 1.6 + extra);
                }
            }
            p.stroke(&curve(&stem), ink, 2.0 + extra);
        }
    }

    fn collar(p: &mut Painter, at: Point, pose: &Pose, down: &Down) {
        let ruffle = pose.sway(0.4, 0.1) * 3.0;
        for (radius, count, colour) in [(14.0, 11, down.shade), (10.0, 9, down.pale)] {
            for i in 0..count {
                let degrees = i as f32 * 360.0 / count as f32 + ruffle;
                let tuft = leaf(at, radius + 5.0, 4.6, degrees);
                p.stroke(&tuft, down.line, 3.2);
            }
            for i in 0..count {
                let degrees = i as f32 * 360.0 / count as f32 + ruffle;
                p.fill(&leaf(at, radius + 5.0, 4.6, degrees), colour);
            }
            p.dot(at, radius * 0.8, colour);
        }
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, down: &Down, theme: &Theme) {
        let tilt = pose.gaze.1 * 8.0 * (1.0 - pose.curl)
            + pose.droop * 12.0
            + pose.joy * pose.sway(1.6, 0.0) * 7.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            Self::antenna(p, o(5.0, -9.0), pose, false, down);
            let face = blob(&[
                o(-12.0, 0.0),
                o(-8.0, -10.5),
                o(3.0, -13.0),
                o(12.0, -7.5),
                o(18.0, -1.0),
                o(17.0, 5.0),
                o(7.0, 9.5),
                o(-7.0, 9.0),
            ]);
            p.joined(&[&face], down.fur, down.line);
            let gape = pose
                .mouth
                .max(pose.heat * (0.5 + 0.3 * pose.sway(3.0, 0.0)));
            if gape > 0.03 {
                p.fill(&ellipse(o(12.0, 4.5), 3.6, 0.8 + gape * 3.0), down.line);
                p.fill(
                    &ellipse(o(12.0, 5.4 + gape * 0.6), 2.2, 0.2 + gape * 1.6),
                    theme.love,
                );
            } else {
                let smile = 1.4 + pose.joy * 2.0 - pose.droop * 2.6;
                p.stroke(
                    &curve(&[o(15.5, 3.0), o(12.0, 3.4 + smile), o(8.0, 3.0)]),
                    down.line,
                    1.5,
                );
            }
            p.dot(o(16.6, -1.0), 1.2, down.line);
            if pose.joy > 0.05 || pose.heat > 0.05 {
                p.fill(
                    &ellipse(o(-1.0, 4.4), 3.4, 2.0),
                    theme.love.alpha(pose.joy.max(pose.heat) * 0.65),
                );
            }
            eye(
                p,
                o(3.5, -2.5),
                5.0,
                theme.iris.mix(theme.pine, 0.45),
                pose,
                theme,
            );
            Self::antenna(p, o(-1.0, -10.0), pose, true, down);
        });
    }

    /// Under heavy load it sheds a cloud of bright dust.
    fn dust(p: &mut Painter, pose: &Pose, theme: &Theme) {
        let amount = pose.power.max(pose.flight * 0.25);
        if amount < 0.02 {
            return;
        }
        for i in 0..34 {
            let seed = i as f32 * 0.618_034;
            let t = (pose.time * (0.35 + seed.fract() * 0.3) + seed).fract();
            let angle = seed * std::f32::consts::TAU * 3.0 + pose.time * 0.4;
            let reach = lerp(18.0, 68.0, t);
            let at = (
                76.0 + angle.cos() * reach,
                72.0 + angle.sin() * reach * 0.7 + t * 9.0,
            );
            let colour = [theme.gold, theme.rose, theme.text][i % 3];
            let size = (1.2 + (seed * 7.0).fract() * 2.0) * amount.sqrt();
            let faded = (t * std::f32::consts::PI).sin() * amount;
            p.dot(at, size * 2.4, colour.alpha(faded * 0.22));
            p.dot(at, size, colour.alpha(faded));
        }
    }
}

impl Dragon for Tansy {
    fn name(&self) -> &'static str {
        "tansy"
    }

    fn about(&self) -> &'static str {
        "a moth dragon with feathery antennae and patterned wings"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let down = Down::new(theme, pose);
        let chest = Self::chest(pose);
        let skull = Self::skull(pose);
        let bob = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 1.6;

        p.posed(
            (0.0, 0.0),
            (0.0, -Self::lift(pose) - bob),
            0.0,
            (1.0, 1.0),
            |p| {
                let hinge = (chest.0 - 5.0, chest.1 - 8.0);
                Self::wings(p, (hinge.0 + 5.0, hinge.1), pose, false, &down);

                // six short legs would be a moth's; four is a dragon's
                if pose.curl < 0.6 {
                    for (i, x) in [-19.0f32, 3.0, -13.0, 8.0].into_iter().enumerate() {
                        let near = i >= 2;
                        let turn = (pose.gait + [0.5, 0.0, 0.0, 0.5][i]) * std::f32::consts::TAU;
                        let hip = (chest.0 + x, chest.1 + 8.0);
                        let stand = (
                            hip.0 + turn.cos() * 5.0 * pose.stride,
                            GROUND - 3.5 - turn.sin().max(0.0) * 5.0 * pose.stride,
                        );
                        let foot = blend(stand, (hip.0 - 5.0, hip.1 + 15.0), pose.flight);
                        let fill = if near { down.fur } else { down.shade };
                        p.joined(
                            &[
                                &tube(&[(hip.0, hip.1, 5.0), (foot.0, foot.1, 3.4)]),
                                &ellipse((foot.0 + 1.4, foot.1 + 0.6), 4.6, 2.9),
                            ],
                            fill,
                            down.line,
                        );
                    }
                }

                // a plump banded tail
                let round = 1.0 + pose.puff * 0.35;
                let wag = pose.sway(0.4, 0.0) * 2.0 + pose.joy * pose.sway(2.6, 0.0) * 4.0;
                let body = between(
                    [
                        (32.0, 104.0 + wag, 3.0),
                        (44.0, 102.0 + wag * 0.5, 8.0 * round),
                        (62.0, 96.0, 12.5 * round),
                        (chest.0, chest.1, 13.0 * round),
                    ],
                    [
                        (48.0, 118.0, 3.5),
                        (56.0, 115.0, 8.0 * round),
                        (70.0, 111.5, 11.5 * round),
                        (chest.0, chest.1 + 1.0, 12.5 * round),
                    ],
                    pose.curl,
                );
                p.joined(&[&tube(&body)], down.fur, down.line);
                for (x, y, r) in [body[1], body[2]] {
                    let band = curve(&[(x - 1.0, y - r * 0.86), (x + 3.0, y), (x, y + r * 0.86)]);
                    p.stroke(&band, down.shade, 3.4);
                }

                // over its back when awake, over all of it when asleep
                Self::wings(p, hinge, pose, true, &down);
                let nape = blend(chest, skull, 0.42);
                Self::collar(p, (nape.0 + 1.0, nape.1), pose, &down);
                Self::head(p, skull, pose, &down, theme);
            },
        );
        Self::dust(p, pose, theme);
    }
}
