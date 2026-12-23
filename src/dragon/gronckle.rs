use super::{Dragon, blend, eye};
use crate::paint::{Painter, Point, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A plump boulder-class Gronckle: pebbled hide, stubby club tail, and buzzy little wings.
pub struct Gronckle;

struct Stone {
    hide: Colour,
    shade: Colour,
    bump: Colour,
    belly: Colour,
    lava: Colour,
    line: Colour,
}

impl Stone {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.3)
                .mix(theme.love, pose.heat * 0.2)
        };
        Self {
            hide: mood(theme.muted.mix(theme.gold, 0.22)),
            shade: mood(theme.overlay.mix(theme.muted, 0.55)),
            bump: mood(theme.gold.mix(theme.muted, 0.45)),
            belly: mood(theme.gold.mix(theme.text, 0.35)),
            lava: theme.love.mix(theme.gold, 0.45),
            line: theme.base,
        }
    }
}

impl Gronckle {
    fn lift(pose: &Pose) -> f32 {
        let hover = 10.0 + pose.sway(1.1, 0.0) * 2.5 + pose.flight * 7.0;
        pose.hop + hover * (1.0 - pose.curl) * (1.0 - pose.droop * 0.7)
    }

    fn body_centre(pose: &Pose) -> Point {
        blend((74.0, 86.0), (74.0, 99.0), pose.curl)
    }

    fn skull(pose: &Pose) -> Point {
        let awake = (
            106.0 + pose.gaze.0 * 2.0,
            68.0 + pose.gaze.1 * 3.0 + pose.droop * 18.0 - pose.breath,
        );
        blend(awake, (103.0, 108.0 - pose.breath * 0.5), pose.curl)
    }

    /// Tiny, fast-beating rounded wings that somehow keep it airborne.
    fn wing(p: &mut Painter, at: Point, pose: &Pose, near: bool, stone: &Stone) {
        let buzz = if pose.curl < 0.7 {
            pose.sway(9.0, 0.0) * 24.0 * (1.0 - pose.curl)
        } else {
            0.0
        };
        let flap = pose.wings * 32.0;
        let degrees = 218.0 + buzz + flap;
        let blade = leaf(at, 24.0, 12.0, degrees);
        let fill = if near {
            stone.bump.mix(stone.belly, 0.35)
        } else {
            stone.shade
        };
        p.joined(&[&blade], fill, stone.line);
        for spread in [-16.0_f32, 0.0, 16.0] {
            let (sin, cos) = (degrees + spread).to_radians().sin_cos();
            let reach = 17.0 - spread.abs() * 0.25;
            let vein = curve(&[at, (at.0 + cos * reach, at.1 + sin * reach)]);
            p.stroke(&vein, stone.line.alpha(0.35), 1.1);
        }
    }

    fn tail(p: &mut Painter, body: Point, pose: &Pose, stone: &Stone) {
        let wag = pose.sway(0.7, 0.0) * 3.0 + pose.joy * pose.sway(3.0, 0.0) * 5.0;
        let base = (body.0 - 20.0, body.1 + 4.0);
        let tip = (body.0 - 38.0 + wag * 0.4, body.1 - 6.0 + wag * 0.6);
        p.joined(
            &[
                &tube(&[(base.0, base.1, 7.5), (tip.0, tip.1, 5.2)]),
                &ellipse(tip, 8.5, 7.2),
            ],
            stone.hide,
            stone.line,
        );
        // knobbed all over, like a mace
        let studs: Vec<_> = [150.0_f32, 200.0, 250.0, 100.0]
            .iter()
            .map(|&deg| {
                let (sin, cos) = deg.to_radians().sin_cos();
                leaf((tip.0 + cos * 6.0, tip.1 + sin * 5.0), 6.5, 2.6, deg)
            })
            .collect();
        for stud in &studs {
            p.joined(&[stud], stone.bump, stone.line);
        }
        p.joined(&[&ellipse(tip, 8.5, 7.2)], stone.hide, stone.line);
        p.dot((tip.0 - 2.0, tip.1 - 2.0), 2.0, stone.bump);
        p.dot((tip.0 + 3.0, tip.1 + 2.0), 1.6, stone.bump);
    }

    fn legs(p: &mut Painter, body: Point, pose: &Pose, stone: &Stone) {
        if pose.curl > 0.7 {
            return;
        }
        let tuck = pose.curl * 6.0;
        for (dx, dy, near) in [
            (-11.0, 19.0, false),
            (10.0, 19.0, false),
            (-14.0, 21.0, true),
            (6.0, 21.0, true),
        ] {
            let at = (body.0 + dx, body.1 + dy - tuck);
            let fill = if near { stone.hide } else { stone.shade };
            let foot = (at.0 + 1.0, at.1 + 6.0);
            p.joined(
                &[
                    &tube(&[(at.0, at.1 - 3.0, 6.0), (foot.0, foot.1, 4.6)]),
                    &ellipse((foot.0 + 1.5, foot.1 + 1.5), 6.0, 3.4),
                ],
                fill,
                stone.line,
            );
            for toe in [-2.0, 2.0, 6.0] {
                p.dot((foot.0 + toe, foot.1 + 4.4), 1.1, stone.belly);
            }
        }
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, stone: &Stone, theme: &Theme) {
        let tilt = pose.gaze.1 * 8.0 * (1.0 - pose.curl)
            + pose.droop * 14.0
            + pose.curl * 5.0
            + pose.joy * pose.sway(1.4, 0.0) * 5.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);

            // knobs over the crown and down the back of the head
            for (dx, dy, r) in [
                (-7.0, -12.0, 3.4),
                (0.0, -13.5, 3.0),
                (-12.5, -7.0, 3.2),
                (-14.5, 0.0, 2.8),
            ] {
                p.joined(&[&ellipse(o(dx, dy), r, r * 0.9)], stone.bump, stone.line);
            }

            let gape = pose
                .mouth
                .max(pose.heat * (0.4 + 0.25 * pose.sway(3.0, 0.0)))
                .max(pose.power * 0.45);

            // a blunt boulder of a head
            let skull = blob(&[
                o(-14.0, 0.0),
                o(-10.0, -11.5),
                o(4.0, -12.5),
                o(15.0, -8.5),
                o(20.0, -2.0),
                o(18.0, 4.0),
                o(4.0, 6.0),
                o(-10.0, 8.0),
            ]);
            p.joined(&[&skull], stone.hide, stone.line);
            p.dot(o(17.0, -2.5), 1.3, stone.line);
            p.dot(o(10.0, -8.5), 1.9, stone.bump);
            p.dot(o(14.5, -5.0), 1.5, stone.bump);

            if gape > 0.03 {
                p.fill(&ellipse(o(12.0, 5.5), 8.0, 1.0 + gape * 5.0), stone.lava);
            }
            // the jutting underbite, with a pair of tusks turned up over the lip
            p.turned(o(-2.0, 5.0), gape * 22.0, |p| {
                for (x, len) in [(20.5, 6.5), (13.5, 5.0)] {
                    let tusk = leaf(o(x, 4.0), len, 1.8, -96.0);
                    p.joined(&[&tusk], stone.belly, stone.line);
                }
                let jaw = blob(&[
                    o(-6.0, 4.5),
                    o(8.0, 4.0),
                    o(21.5, 3.0),
                    o(24.0, 6.0),
                    o(19.5, 10.0),
                    o(4.0, 10.5),
                    o(-6.0, 9.0),
                ]);
                p.joined(&[&jaw], stone.hide, stone.line);
                p.stroke(
                    &curve(&[o(21.5, 4.5), o(12.0, 5.3 + pose.joy * 1.5), o(1.0, 5.3)]),
                    stone.line.alpha(0.6),
                    1.2,
                );
                p.dot(o(7.0, 8.0), 1.4, stone.bump);
                p.dot(o(14.0, 8.0), 1.2, stone.bump);
            });

            eye(p, o(6.0, -2.5), 3.9, theme.gold, 0.55, pose, theme);
            // a craggy brow, low over the eye
            let brow = blob(&[
                o(-1.0, -8.0),
                o(6.0, -11.0 - pose.joy * 1.5),
                o(12.0, -8.5),
                o(7.0, -7.6),
            ]);
            p.joined(&[&brow], stone.hide, stone.line);
        });
    }

    /// Under heavy load, it spits glowing lava blobs.
    fn lava(p: &mut Painter, head: Point, pose: &Pose, stone: &Stone, theme: &Theme) {
        if pose.power < 0.02 {
            return;
        }
        let mouth = (head.0 + 22.0, head.1 + 6.0);
        for i in 0..5 {
            let t = (pose.time * 1.2 + i as f32 / 5.0).fract();
            let arc_x = mouth.0 + t * 22.0 * pose.power;
            let arc_y = mouth.1 - (t * std::f32::consts::PI).sin() * 14.0 + t * 18.0;
            let r = (1.0 - t * 0.5) * 4.2 * pose.power;
            p.dot((arc_x, arc_y), r, stone.lava.alpha(1.0 - t * 0.5));
            p.dot((arc_x, arc_y), r * 0.45, theme.gold.alpha(1.0 - t));
        }
    }
}

impl Dragon for Gronckle {
    fn name(&self) -> &'static str {
        "gronckle"
    }

    fn about(&self) -> &'static str {
        "a plump Gronckle with pebbled hide and buzzy little wings"
    }

    fn hovers(&self) -> bool {
        true
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - Self::lift(pose))
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let stone = Stone::new(theme, pose);
        let body = Self::body_centre(pose);
        let skull = Self::skull(pose);
        let swell = 1.0 + pose.puff * 0.2 + pose.breath * 0.03;

        p.posed((0.0, 0.0), (0.0, -Self::lift(pose)), 0.0, (1.0, 1.0), |p| {
            Self::wing(p, (body.0 + 2.0, body.1 - 14.0), pose, false, &stone);
            Self::tail(p, body, pose, &stone);
            Self::legs(p, body, pose, &stone);

            // Round boulder body
            let rx = 26.0 * swell;
            let ry = lerp(22.0, 19.0, pose.curl) * swell;
            p.joined(&[&ellipse(body, rx, ry)], stone.hide, stone.line);
            p.fill(
                &ellipse((body.0 + 2.0, body.1 + ry * 0.42), rx * 0.65, ry * 0.36),
                stone.belly,
            );
            // Pebbled bumps across the back
            for (dx, dy, r) in [
                (-10.0, -10.0, 4.2),
                (1.0, -12.0, 4.8),
                (-16.0, -1.0, 3.6),
                (-4.0, -2.0, 3.2),
            ] {
                p.dot((body.0 + dx, body.1 + dy), r, stone.bump);
            }

            Self::wing(p, (body.0 - 4.0, body.1 - 12.0), pose, true, &stone);
            Self::head(p, skull, pose, &stone, theme);
            Self::lava(p, skull, pose, &stone, theme);
        });
    }
}
