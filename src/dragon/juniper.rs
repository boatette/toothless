use super::{Dragon, between, blend, eye};
use crate::paint::{GROUND, Painter, Point, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A small shaggy forest drake: twig antlers, a wing of leaves, a fern-curl tail.
pub struct Juniper;

struct Coat {
    fur: Colour,
    shade: Colour,
    pale: Colour,
    leaf: Colour,
    twig: Colour,
    line: Colour,
}

impl Coat {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        // it greys when it's worn out and flushes when it's hot
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.love, pose.heat * 0.22)
        };
        Self {
            fur: mood(theme.pine.mix(theme.foam, 0.18)),
            shade: mood(theme.pine.mix(theme.base, 0.3)),
            pale: mood(theme.foam.mix(theme.text, 0.35)),
            leaf: mood(theme.foam),
            twig: theme.gold.mix(theme.overlay, 0.38),
            line: theme.base,
        }
    }
}

impl Juniper {
    fn lift(pose: &Pose) -> f32 {
        let bob = (pose.gait * std::f32::consts::TAU * 2.0).sin().abs() * pose.stride * 2.0;
        pose.hop + bob + pose.flight * (6.0 + pose.sway(0.9, 0.0) * 2.0)
    }

    fn body(pose: &Pose) -> [(f32, f32, f32); 3] {
        let breath = pose.breath * lerp(1.0, 2.2, pose.curl);
        let round = 1.0 + pose.puff * 0.3;
        let sag = pose.droop * 5.0;
        let mut body = between(
            [(56.0, 90.0, 15.0), (76.0, 89.0, 16.0), (95.0, 85.0, 15.5)],
            [
                (58.0, 108.0, 15.0),
                (77.0, 105.0, 18.0),
                (95.0, 109.0, 14.0),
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
            119.0 + pose.gaze.0 * 2.0 + pose.flight * 4.0,
            52.0 + pose.gaze.1 * 3.0 + pose.droop * 26.0 - pose.breath + pose.flight * 8.0,
        );
        blend(awake, (117.0, 112.0 - pose.breath * 0.6), pose.curl)
    }

    fn tail(p: &mut Painter, pose: &Pose, coat: &Coat) {
        let wag = pose.sway(0.35, 0.0) * 2.0 + pose.joy * pose.sway(2.5, 0.0) * 5.0;
        let sag = pose.droop * 22.0;
        let spine = between(
            [
                (48.0, 92.0, 10.0),
                (33.0, 98.0, 7.0),
                (21.0 + wag * 0.3, 88.0 + sag * 0.5, 5.0),
                (19.0 + wag * 0.7, 71.0 + sag, 4.0),
                (28.0 + wag, 60.0 + sag * 1.3, 3.2),
                (37.0 + wag, 67.0 + sag * 1.3, 2.6),
                (32.0 + wag, 74.0 + sag * 1.2, 2.2),
                (28.0 + wag, 70.0 + sag * 1.2, 1.6),
            ],
            [
                (46.0, 112.0, 10.0),
                (44.0, 119.0, 7.0),
                (60.0, 120.5, 5.0),
                (78.0, 121.0, 4.4),
                (94.0, 119.0, 3.6),
                (98.0, 111.0, 2.8),
                (91.0, 108.0, 2.2),
                (89.0, 113.0, 1.6),
            ],
            pose.curl,
        );
        // fronds down the outside of the curl; they flatten away when it lies on them
        let along = crate::paint::along(&spine, 3);
        for (i, pair) in along.windows(2).enumerate().skip(4).step_by(2) {
            let (a, b) = (pair[0], pair[1]);
            let heading = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
            let length = (13.0 - i as f32 * 0.35) * (1.0 - pose.curl * 0.55);
            let frond = leaf((a.0, a.1), a.2 + length, 3.0, heading - 58.0);
            p.stroke(&frond, coat.line, 2.4);
            p.fill(&frond, coat.leaf);
        }
        p.joined(&[&tube(&spine)], coat.fur, coat.line);
    }

    fn leg(p: &mut Painter, pose: &Pose, hip: Point, phase: f32, near: bool, coat: &Coat) {
        let turn = (pose.gait + phase) * std::f32::consts::TAU;
        let reach = turn.cos() * 8.0 * pose.stride;
        let raise = turn.sin().max(0.0) * 6.0 * pose.stride;
        let standing = (hip.0 + reach, GROUND - 4.0 - raise);
        // tucked up behind in the air
        let tucked = (hip.0 - 9.0, hip.1 + 19.0);
        let foot = blend(standing, tucked, pose.flight);
        let knee = (
            (hip.0 + foot.0) / 2.0 + lerp(-2.5, 3.0, pose.flight),
            (hip.1 + foot.1) / 2.0,
        );
        let fill = if near { coat.fur } else { coat.shade };
        p.joined(
            &[
                &tube(&[
                    (hip.0, hip.1, 8.0),
                    (knee.0, knee.1, 5.6),
                    (foot.0, foot.1, 4.2),
                ]),
                &ellipse((foot.0 + 2.0, foot.1 + 0.8), 6.0, 3.4),
            ],
            fill,
            coat.line,
        );
    }

    /// One wing: three leaves fanned from the shoulder.
    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, coat: &Coat) {
        let angle = if pose.wings >= 0.0 {
            lerp(168.0, 258.0, pose.wings)
        } else {
            lerp(168.0, 128.0, -pose.wings)
        };
        let open = pose.wings.abs().max(pose.flight * 0.6);
        let (fill, vein) = if near {
            (coat.leaf, coat.fur)
        } else {
            (coat.leaf.mix(coat.shade, 0.55), coat.shade)
        };
        for (i, length) in [40.0, 46.0, 40.0].into_iter().enumerate() {
            let fan = (i as f32 - 1.0) * lerp(9.0, 25.0, open);
            let degrees = angle + fan;
            let blade = leaf(at, length, lerp(7.0, 9.5, open), degrees);
            p.joined(&[&blade], fill, coat.line);
            let (sin, cos) = degrees.to_radians().sin_cos();
            let rib = curve(&[
                (at.0 + cos * 7.0, at.1 + sin * 7.0),
                (at.0 + cos * length * 0.8, at.1 + sin * length * 0.8),
            ]);
            p.stroke(&rib, vein, 1.4);
        }
    }

    fn mane(p: &mut Painter, chest: Point, skull: Point, pose: &Pose, coat: &Coat) {
        let ruffle = pose.sway(0.5, 0.2) * 3.0;
        // a ruff down the front of its chest, then tufts up the back of its neck
        for i in 0..5 {
            let t = i as f32 / 4.0;
            let at = blend(
                (skull.0 - 4.0, skull.1 + 6.0),
                (chest.0 + 5.0, chest.1 - 3.0),
                t,
            );
            let tuft = leaf(at, 15.0 + t * 3.0, 5.0, lerp(72.0, 58.0, t) + ruffle);
            p.joined(&[&tuft], coat.pale, coat.line);
        }
        for i in 0..4 {
            let t = i as f32 / 3.0;
            let at = blend(
                (skull.0 - 7.0, skull.1 - 1.0),
                (chest.0 - 10.0, chest.1 - 11.0),
                t,
            );
            let tuft = leaf(at, 13.0, 4.0, lerp(196.0, 206.0, t) + ruffle);
            p.joined(&[&tuft], coat.leaf, coat.line);
        }
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, coat: &Coat, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 16.0
            + pose.curl * 6.0
            + pose.joy * pose.sway(1.6, 0.0) * 6.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);

            // the far antler, then the near one over it
            for (x, colour) in [(5.0, coat.twig.mix(coat.line, 0.35)), (-2.0, coat.twig)] {
                let twigs = [
                    curve(&[o(x, -8.0), o(x - 4.0, -18.0), o(x - 3.0, -29.0)]),
                    curve(&[o(x - 3.6, -17.0), o(x + 3.0, -22.0), o(x + 5.0, -28.0)]),
                    curve(&[o(x - 3.8, -21.0), o(x - 10.0, -26.0)]),
                ];
                for twig in &twigs {
                    p.stroke(twig, coat.line, 6.4);
                }
                for twig in &twigs {
                    p.stroke(twig, colour, 2.8);
                }
                for (bud, degrees) in [(o(x + 5.0, -28.0), -50.0), (o(x - 10.0, -26.0), 205.0)] {
                    let bud = leaf(bud, 7.0, 2.4, degrees);
                    p.joined(&[&bud], coat.leaf, coat.line);
                }
            }

            let ear = leaf(
                o(-7.0, -4.0),
                19.0,
                5.5,
                200.0 + pose.droop * -34.0 - pose.joy * 12.0,
            );
            p.joined(&[&ear], coat.fur, coat.line);

            // the lower jaw drops away under the muzzle
            let gape = pose
                .mouth
                .max(pose.heat * (0.5 + 0.3 * pose.sway(3.0, 0.0)));
            if gape > 0.03 {
                p.turned(o(6.0, 5.0), gape * 26.0, |p| {
                    let jaw = blob(&[
                        o(3.0, 3.0),
                        o(20.0, 4.0),
                        o(23.0, 7.0),
                        o(16.0, 10.0),
                        o(4.0, 10.0),
                    ]);
                    p.joined(&[&jaw], coat.shade, coat.line);
                    p.fill(&ellipse(o(14.0, 5.0), 7.5, 2.4), theme.love);
                });
            }
            let skull = blob(&[
                o(-11.0, -1.0),
                o(-7.0, -10.0),
                o(3.0, -11.5),
                o(12.0, -6.0),
                o(22.0, -2.5),
                o(26.0, 2.0),
                o(22.0, 7.0),
                o(8.0, 9.0),
                o(-6.0, 8.5),
            ]);
            p.joined(&[&skull], coat.fur, coat.line);
            // pale muzzle, nose, and the line of its mouth
            p.fill(
                &blob(&[
                    o(11.0, 2.0),
                    o(21.0, 0.5),
                    o(24.0, 3.0),
                    o(20.5, 6.0),
                    o(10.0, 7.5),
                ]),
                coat.pale,
            );
            p.fill(&ellipse(o(24.0, -0.4), 2.6, 1.9), coat.line);
            let smile = 1.0 + pose.joy * 2.0 - pose.droop * 2.0;
            p.stroke(
                &curve(&[o(22.0, 5.0), o(15.0, 5.0 + smile), o(9.0, 4.0)]),
                coat.line,
                1.4,
            );
            if pose.joy > 0.05 || pose.heat > 0.05 {
                p.fill(
                    &ellipse(o(2.0, 4.0), 3.6, 2.2),
                    theme.love.alpha(pose.joy.max(pose.heat) * 0.65),
                );
            }
            eye(p, o(5.0, -3.0), 4.2, theme.gold, pose, theme);
        });
    }

    /// Under heavy load it whips up a spiral of leaves. Half of them go behind it.
    fn whirl(p: &mut Painter, pose: &Pose, coat: &Coat, theme: &Theme, front: bool) {
        if pose.power < 0.02 {
            return;
        }
        const LEAVES: usize = 16;
        for i in 0..LEAVES {
            let t = i as f32 / LEAVES as f32;
            let turn = (t * 2.5 + pose.time * 0.9) * std::f32::consts::TAU;
            if (turn.sin() > 0.0) != front {
                continue;
            }
            let reach = lerp(66.0, 40.0, t) * lerp(0.4, 1.0, pose.power);
            let at = (
                80.0 + turn.cos() * reach,
                112.0 - t * 88.0 + turn.sin() * 9.0,
            );
            let colour = [coat.leaf, theme.gold, coat.pale][i % 3];
            let spin = turn.to_degrees() + 90.0;
            let blade = leaf(at, 10.0 * pose.power, 3.2 * pose.power, spin);
            p.stroke(&blade, coat.line, 2.0);
            p.fill(&blade, colour);
        }
    }
}

impl Dragon for Juniper {
    fn name(&self) -> &'static str {
        "juniper"
    }

    fn about(&self) -> &'static str {
        "a shaggy forest drake with twig antlers and wings of leaves"
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let coat = Coat::new(theme, pose);
        Self::whirl(p, pose, &coat, theme, false);

        let body = Self::body(pose);
        let (hips, chest) = (body[0], body[2]);
        let skull = Self::skull(pose);
        let shoulder = (chest.0 - 9.0, chest.1 - 8.0);

        p.posed((0.0, 0.0), (0.0, -Self::lift(pose)), 0.0, (1.0, 1.0), |p| {
            Self::wing(p, (shoulder.0 + 5.0, shoulder.1 - 2.0), pose, false, &coat);
            let afoot = pose.curl < 0.6;
            if afoot {
                let drop = 6.0 + pose.curl * 10.0;
                Self::leg(p, pose, (hips.0 + 8.0, hips.1 + drop), 0.5, false, &coat);
                Self::leg(p, pose, (chest.0 + 5.0, chest.1 + drop), 0.0, false, &coat);
            }
            if pose.curl <= 0.5 {
                Self::tail(p, pose, &coat);
            }

            let neck = [
                (chest.0 + 1.0, chest.1 - 4.0, 12.0),
                (
                    (chest.0 + skull.0) / 2.0 + 1.0,
                    (chest.1 + skull.1) / 2.0,
                    9.5,
                ),
                (skull.0 - 2.0, skull.1 + 1.0, 8.5),
            ];
            p.joined(&[&tube(&body), &tube(&neck)], coat.fur, coat.line);
            // a paler belly, tucked away when it lies down
            if afoot {
                let belly = tube(&[
                    (hips.0 + 6.0, hips.1 + hips.2 * 0.62, 3.0),
                    (body[1].0, body[1].1 + body[1].2 * 0.66, 4.0),
                    (chest.0, chest.1 + chest.2 * 0.6, 4.0),
                ]);
                p.fill(&belly, coat.pale.mix(coat.fur, 0.35));
                let drop = 6.0 + pose.curl * 10.0;
                Self::leg(p, pose, (hips.0 - 3.0, hips.1 + drop), 0.0, true, &coat);
                Self::leg(p, pose, (chest.0 - 4.0, chest.1 + drop), 0.5, true, &coat);
            }

            Self::mane(p, (chest.0, chest.1), skull, pose, &coat);
            Self::wing(p, shoulder, pose, true, &coat);
            Self::head(p, skull, pose, &coat, theme);
            if pose.curl > 0.5 {
                Self::tail(p, pose, &coat);
            }
        });

        Self::whirl(p, pose, &coat, theme, true);
    }
}
