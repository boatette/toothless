use std::f32::consts::TAU;

use super::{Dragon, blend, eye};
use crate::paint::{Painter, Point, along, blob, curve, ellipse, leaf, tube};
use crate::rig::{Pose, lerp};
use crate::theme::{Colour, Theme};

/// A long ribbon of a dragon that swims through the air, whiskers streaming.
pub struct Halyard;

const LINKS: usize = 15;

struct Silk {
    body: Colour,
    back: Colour,
    belly: Colour,
    fin: Colour,
    line: Colour,
}

impl Silk {
    fn new(theme: &Theme, pose: &Pose) -> Self {
        let mood = |c: Colour| {
            c.mix(theme.muted, pose.droop * 0.35)
                .mix(theme.love, pose.heat * 0.25)
        };
        Self {
            body: mood(theme.iris),
            back: mood(theme.iris.mix(theme.pine, 0.5)),
            belly: mood(theme.text),
            fin: mood(theme.foam),
            line: theme.base,
        }
    }
}

impl Halyard {
    /// Its spine from tail to neck: swimming, asleep in a coil, or tied in a knot.
    fn spine(pose: &Pose) -> Vec<(f32, f32, f32)> {
        let speed = 0.4 + pose.stride * 0.5 + pose.joy * 0.6;
        (0..LINKS)
            .map(|i| {
                let t = i as f32 / (LINKS - 1) as f32;
                let radius = (3.0 + (t * std::f32::consts::PI * 0.62).sin() * 7.5)
                    * (1.0 + pose.puff * 0.45 * (t * std::f32::consts::PI).sin())
                    + pose.breath * 0.5;

                let wave = ((1.35 * t - pose.time * speed) * TAU).sin();
                let swim = (
                    lerp(22.0, 110.0, t),
                    78.0 + wave * lerp(17.0, 8.0, t) * (1.0 - pose.droop * 0.6) + pose.droop * 24.0
                        - pose.flight * 6.0,
                );
                // two turns of a coil on the ground, its head laid on top
                let turn = t * 1.75 * TAU + 0.6;
                let coil = (
                    76.0 + turn.cos() * lerp(38.0, 17.0, t),
                    113.0 - t * 20.0 + turn.sin() * lerp(6.0, 4.0, t) - pose.breath * t,
                );
                // a trefoil, turning slowly
                let loops = t * TAU * 0.94 + pose.time * 0.25 * TAU;
                let knot = (
                    76.0 + (loops.sin() + 2.0 * (2.0 * loops).sin()) * 13.5,
                    72.0 + (loops.cos() - 2.0 * (2.0 * loops).cos()) * 13.5,
                );
                let at = blend(blend(swim, coil, pose.curl), knot, pose.power);
                (at.0, at.1, radius * (1.0 - pose.power * 0.25))
            })
            .collect()
    }

    fn skull(pose: &Pose) -> Point {
        let end = Self::spine(pose)[LINKS - 1];
        let reach = lerp(12.0, 9.0, pose.curl);
        let awake = (
            end.0 + reach + pose.gaze.0 * 2.0,
            end.1 - 4.0 + pose.gaze.1 * 3.0,
        );
        // the knot turns under its head rather than swinging it about
        blend(
            blend(awake, (102.0, 96.0 - pose.breath), pose.curl),
            (126.0, 58.0 + pose.sway(0.6, 0.0) * 2.0),
            pose.power,
        )
    }

    /// Streamers that trail back from its face.
    fn streamer(
        p: &mut Painter,
        from: Point,
        pose: &Pose,
        phase: f32,
        colour: Colour,
        line: Colour,
    ) {
        let limp = pose.curl.max(pose.droop);
        let points: Vec<Point> = (0..7)
            .map(|i| {
                let t = i as f32 / 6.0;
                let wave = ((t * 1.1 - pose.time * 0.7 + phase) * TAU).sin();
                (
                    from.0 - t * lerp(38.0, 22.0, limp),
                    from.1
                        + wave * t * 5.0 * (1.0 - limp * 0.7)
                        + t * lerp(13.0, 9.0, limp)
                        + phase * t * 16.0,
                )
            })
            .collect();
        let path = curve(&points);
        p.stroke(&path, line, 4.4);
        p.stroke(&path, colour, 1.8);
    }

    fn head(p: &mut Painter, at: Point, pose: &Pose, silk: &Silk, theme: &Theme) {
        let tilt = pose.gaze.1 * 9.0 * (1.0 - pose.curl)
            + pose.droop * 14.0
            + pose.joy * pose.sway(1.6, 0.0) * 6.0;
        p.posed(at, (0.0, 0.0), tilt, (1.0, 1.0), |p| {
            let o = |x: f32, y: f32| (at.0 + x, at.1 + y);
            // whiskers first, so they stream from under its chin and leave its face clear
            Self::streamer(p, o(17.0, 5.0), pose, 0.0, silk.fin, silk.line);
            Self::streamer(p, o(14.0, 6.0), pose, 0.45, silk.fin, silk.line);
            // a crest of three long feathers swept back
            for (i, degrees) in [214.0, 196.0, 178.0].into_iter().enumerate() {
                let ruffle = pose.sway(0.6, i as f32 * 0.2) * 4.0;
                let droop = (pose.curl + pose.droop) * -14.0;
                let plume = leaf(
                    o(-3.0, -5.0 + i as f32 * 3.0),
                    24.0 - i as f32 * 3.0,
                    4.4,
                    degrees + ruffle + droop,
                );
                p.joined(
                    &[&plume],
                    if i == 1 { silk.back } else { silk.fin },
                    silk.line,
                );
            }
            let gape = pose
                .mouth
                .max(pose.heat * (0.5 + 0.3 * pose.sway(3.0, 0.0)));
            if gape > 0.03 {
                p.turned(o(2.0, 4.0), gape * 24.0, |p| {
                    let jaw = blob(&[
                        o(0.0, 2.0),
                        o(17.0, 3.0),
                        o(20.0, 5.5),
                        o(12.0, 8.5),
                        o(1.0, 8.0),
                    ]);
                    p.joined(&[&jaw], silk.back, silk.line);
                    p.fill(&ellipse(o(11.0, 4.0), 6.5, 1.8), theme.love);
                });
            }
            let face = blob(&[
                o(-10.0, 0.0),
                o(-6.0, -8.5),
                o(3.0, -9.5),
                o(12.0, -5.5),
                o(22.0, -4.0),
                o(25.0, 0.5),
                o(20.0, 5.0),
                o(6.0, 7.0),
                o(-6.0, 6.5),
            ]);
            p.joined(&[&face], silk.body, silk.line);
            p.fill(
                &blob(&[
                    o(8.0, 2.0),
                    o(21.0, 0.5),
                    o(22.5, 2.0),
                    o(18.0, 4.2),
                    o(6.0, 5.6),
                ]),
                silk.belly,
            );
            p.dot(o(21.0, -1.8), 1.2, silk.line);
            let smile = pose.joy * 2.0 - pose.droop * 1.5;
            p.stroke(
                &curve(&[o(21.0, 3.2), o(13.0, 4.0 + smile), o(7.0, 2.6)]),
                silk.line,
                1.4,
            );
            if pose.joy > 0.05 || pose.heat > 0.05 {
                p.fill(
                    &ellipse(o(0.0, 3.4), 3.2, 1.9),
                    theme.love.alpha(pose.joy.max(pose.heat) * 0.65),
                );
            }
            eye(p, o(3.0, -2.5), 4.2, theme.gold, pose, theme);
        });
    }
}

impl Dragon for Halyard {
    fn name(&self) -> &'static str {
        "halyard"
    }

    fn about(&self) -> &'static str {
        "a ribbon-bodied dragon that swims through the air"
    }

    fn hovers(&self) -> bool {
        true
    }

    fn head(&self, pose: &Pose) -> Point {
        let (x, y) = Self::skull(pose);
        (x, y - pose.hop)
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme) {
        let silk = Silk::new(theme, pose);
        let skull = Self::skull(pose);
        let mut spine = Self::spine(pose);
        spine.push((skull.0 - 3.0, skull.1 + 1.0, 7.0));

        p.posed((0.0, 0.0), (0.0, -pose.hop), 0.0, (1.0, 1.0), |p| {
            if pose.power > 0.02 {
                let pulse = 0.75 + pose.sway(1.4, 0.0) * 0.25;
                p.glow(
                    (76.0, 72.0),
                    50.0,
                    theme.foam.alpha(pose.power * pulse * 0.8),
                );
            }

            // a forked tail like a pennant
            let (a, b) = (spine[0], spine[1]);
            let back = (a.1 - b.1).atan2(a.0 - b.0).to_degrees();
            for side in [-26.0, 26.0] {
                let flick = pose.sway(0.8, side * 0.01) * 6.0;
                let size = 1.0 - pose.curl * 0.35;
                let fork = leaf((a.0, a.1), 14.0 * size, 4.0, back + side + flick);
                p.joined(&[&fork], silk.fin, silk.line);
            }

            // Drawn link by link, so where it crosses itself the later part passes over.
            let points = along(&spine, 4);
            const SPAN: usize = 6;
            let mut start = 0;
            while start + 1 < points.len() {
                let end = (start + SPAN).min(points.len() - 1);
                let link = &points[start..=end];
                let path = tube(link);
                p.stroke(&path, silk.line, 4.0);
                // cover the outline's round end where this link carries on from the last
                let from = start.saturating_sub(SPAN / 2);
                p.fill(&tube(&points[from..=end]), silk.body);
                start = end;
            }
            // the ridge along its back, and pale bands that show how it's turning
            for (i, pair) in points.windows(2).enumerate().skip(3).step_by(4) {
                let (a, b) = (pair[0], pair[1]);
                if i + 6 > points.len() {
                    break;
                }
                let heading = (b.1 - a.1).atan2(b.0 - a.0);
                let across = heading + std::f32::consts::FRAC_PI_2;
                let (sin, cos) = across.sin_cos();
                let band = curve(&[
                    (a.0 + cos * a.2 * 0.1, a.1 + sin * a.2 * 0.1),
                    (a.0 + cos * a.2 * 0.72, a.1 + sin * a.2 * 0.72),
                ]);
                p.stroke(&band, silk.belly.alpha(0.75), 2.2);
                let fin = leaf(
                    (a.0 - cos * a.2 * 0.8, a.1 - sin * a.2 * 0.8),
                    7.5,
                    2.6,
                    heading.to_degrees() - 128.0,
                );
                p.joined(&[&fin], silk.fin, silk.line);
            }

            // small paddling fins where forelegs would be
            if pose.curl < 0.5 && pose.power < 0.5 {
                let shoulder = points[points.len() * 7 / 10];
                let paddle = pose.sway(0.9, 0.0) * 16.0 + pose.wings * -46.0;
                let fin = leaf(
                    (shoulder.0, shoulder.1 + 3.0),
                    24.0 + pose.wings.abs() * 6.0,
                    7.0,
                    138.0 + paddle,
                );
                p.joined(&[&fin], silk.fin, silk.line);
            }
            Self::head(p, skull, pose, &silk, theme);
        });
    }
}
