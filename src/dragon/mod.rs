//! Every dragon, each drawn from the same `Pose`.

mod classic;
mod flint;
mod halyard;
mod juniper;
mod marzipan;
mod tansy;

use crate::paint::{self, Painter, Point};
use crate::rig::Pose;
use crate::theme::{Colour, Theme};

pub trait Dragon {
    fn name(&self) -> &'static str;
    fn about(&self) -> &'static str;
    /// Whether it gets about in the air rather than on foot.
    fn hovers(&self) -> bool {
        false
    }
    /// Roughly where its head is, for the snores and sparkles that rise off it.
    fn head(&self, pose: &Pose) -> Point;
    fn draw(&self, p: &mut Painter, pose: &Pose, theme: &Theme);
}

/// The name of every dragon, in the order scrolling goes through them.
pub const NAMES: [&str; 6] = [
    "juniper",
    "marzipan",
    "halyard",
    "tansy",
    "flint",
    classic::NAME,
];

/// Every dragon there is, in the order of `NAMES`.
pub fn all() -> anyhow::Result<Vec<Box<dyn Dragon>>> {
    Ok(vec![
        Box::new(juniper::Juniper),
        Box::new(marzipan::Marzipan),
        Box::new(halyard::Halyard),
        Box::new(tansy::Tansy),
        Box::new(flint::Flint),
        Box::new(classic::Classic::load()?),
    ])
}

/// Draws `dragon` with whatever its mood puts in the air around it.
pub fn draw(dragon: &dyn Dragon, p: &mut Painter, pose: &Pose, theme: &Theme) {
    // a twirl is the whole dragon turning on the spot, so it narrows and comes back reversed
    let turn = (pose.twirl * std::f32::consts::TAU).cos();
    p.twirled(turn, |p| dragon.draw(p, pose, theme));
    if pose.snack > 0.0 {
        snack(p, dragon.head(pose), pose, theme);
    }
    // the pixel sprite brings its own snores
    if dragon.name() == classic::NAME {
        return;
    }
    let head = dragon.head(pose);
    if pose.curl > 0.8 {
        snores(p, head, pose, theme);
    }
    if pose.joy > 0.05 {
        sparkles(p, head, pose, theme);
    }
    if pose.heat > 0.05 {
        shimmer(p, head, pose, theme);
    }
}

/// A berry, dropped from above and caught.
fn snack(p: &mut Painter, head: Point, pose: &Pose, theme: &Theme) {
    let t = pose.snack;
    let at = (
        head.0 + 34.0 - t * 14.0,
        (head.1 - 44.0).max(8.0) * (1.0 - t * t) + (head.1 + 5.0) * t * t,
    );
    p.joined(&[&paint::ellipse(at, 4.6, 4.6)], theme.love, theme.base);
    p.dot((at.0 - 1.4, at.1 - 1.6), 1.3, theme.text.alpha(0.8));
    let sprig = paint::leaf((at.0, at.1 - 4.0), 6.5, 2.2, -50.0);
    p.joined(&[&sprig], theme.foam, theme.base);
}

fn snores(p: &mut Painter, head: Point, pose: &Pose, theme: &Theme) {
    let faded = ((pose.curl - 0.8) * 5.0).clamp(0.0, 1.0);
    for i in 0..3 {
        let t = (pose.time * 0.16 + i as f32 / 3.0).fract();
        let size = 2.5 + t * 3.5;
        let at = (
            head.0 + 14.0 + t * 14.0 + (t * 7.0).sin() * 2.0,
            head.1 - 14.0 - t * 44.0,
        );
        let colour = theme
            .subtle
            .alpha(faded * (t * 5.0).min(1.0) * (1.0 - t).min(0.4) * 2.5);
        // a mirrored z reads backwards, so turn it back around
        let flip = if p.mirrored() { -1.0 } else { 1.0 };
        let z = paint::zigzag(&[
            (at.0 - size * flip, at.1 - size),
            (at.0 + size * flip, at.1 - size),
            (at.0 - size * flip, at.1 + size),
            (at.0 + size * flip, at.1 + size),
        ]);
        p.stroke(&z, colour, 1.8);
    }
}

fn sparkles(p: &mut Painter, head: Point, pose: &Pose, theme: &Theme) {
    for i in 0..5 {
        let t = (pose.time * 0.7 + i as f32 * 0.21).fract();
        let angle = i as f32 * 2.4;
        let at = (
            head.0 + angle.cos() * (14.0 + t * 12.0),
            head.1 - 8.0 - t * 24.0 + angle.sin() * 8.0,
        );
        let size = (t * std::f32::consts::PI).sin() * 4.0 * pose.joy;
        let colour = if i % 2 == 0 { theme.rose } else { theme.gold };
        p.fill(&star(at, size), colour);
    }
}

fn shimmer(p: &mut Painter, head: Point, pose: &Pose, theme: &Theme) {
    for i in 0..3 {
        let t = (pose.time * 0.5 + i as f32 / 3.0).fract();
        let x = head.0 - 10.0 + i as f32 * 9.0;
        let y = head.1 - 20.0 - t * 18.0;
        let wave = |k: f32| (x + (k * 2.6 + pose.time * 5.0).sin() * 2.0, y - k * 4.0);
        let line = paint::curve(&[wave(0.0), wave(1.0), wave(2.0), wave(3.0)]);
        let colour = theme
            .love
            .alpha(pose.heat * (t * std::f32::consts::PI).sin() * 0.8);
        p.stroke(&line, colour, 1.8);
    }
}

/// A four-pointed twinkle.
fn star(at: Point, size: f32) -> tiny_skia::Path {
    let points: Vec<Point> = (0..8)
        .map(|i| {
            let r = if i % 2 == 0 { size } else { size * 0.32 };
            let angle = i as f32 * std::f32::consts::FRAC_PI_4;
            (at.0 + angle.cos() * r, at.1 + angle.sin() * r)
        })
        .collect();
    paint::polygon(&points)
}

/// An eye that looks about, blinks, and creases up when its owner is happy.
fn eye(p: &mut Painter, at: Point, radius: f32, iris: Colour, pose: &Pose, theme: &Theme) {
    let ink = theme.base;
    let shut = pose.lids.max(pose.curl).max(pose.droop * 0.45);
    if pose.joy > 0.5 || shut > 0.85 {
        // a crease: arched when it's happy, sagging when it's asleep
        let bow = if pose.joy > 0.5 {
            -radius
        } else {
            radius * 0.6
        };
        let crease = paint::curve(&[
            (at.0 - radius, at.1),
            (at.0, at.1 + bow),
            (at.0 + radius, at.1),
        ]);
        p.stroke(&crease, ink, 2.0);
        return;
    }
    let open = (1.0 - shut).max(0.1);
    p.fill(
        &paint::ellipse(at, radius + 1.2, (radius + 1.2) * open),
        ink,
    );
    p.fill(&paint::ellipse(at, radius, radius * open), iris);
    let look = (
        at.0 + pose.gaze.0 * radius * 0.35,
        at.1 + pose.gaze.1 * radius * 0.35 * open,
    );
    p.fill(
        &paint::ellipse(look, radius * 0.55, radius * 0.68 * open),
        ink,
    );
    p.dot(
        (look.0 + radius * 0.25, look.1 - radius * 0.35 * open),
        radius * 0.24 * open,
        theme.text,
    );
}

/// `a` in one stance and `b` in the other, `t` of the way between.
fn between<const N: usize>(
    a: [(f32, f32, f32); N],
    b: [(f32, f32, f32); N],
    t: f32,
) -> [(f32, f32, f32); N] {
    use crate::rig::lerp;
    std::array::from_fn(|i| {
        (
            lerp(a[i].0, b[i].0, t),
            lerp(a[i].1, b[i].1, t),
            lerp(a[i].2, b[i].2, t),
        )
    })
}

fn blend(a: Point, b: Point, t: f32) -> Point {
    use crate::rig::lerp;
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::{HEIGHT, WIDTH};
    use tiny_skia::Pixmap;

    fn frame(dragon: &dyn Dragon, pose: Pose, mirrored: bool) -> Pixmap {
        let mut pixmap = Pixmap::new(WIDTH as u32, HEIGHT as u32).unwrap();
        draw(
            dragon,
            &mut Painter::new(&mut pixmap, 1.0, mirrored),
            &pose,
            &Theme::default(),
        );
        pixmap
    }

    #[test]
    fn names_match_the_dragons() {
        let names: Vec<_> = all().unwrap().iter().map(|d| d.name()).collect();
        assert_eq!(NAMES.as_slice(), names);
    }

    #[test]
    fn every_dragon_shows_its_moods() {
        let awake = Pose::default();
        let moods = [
            Pose { curl: 1.0, ..awake },
            Pose { joy: 1.0, ..awake },
            Pose { lids: 1.0, ..awake },
            Pose {
                flight: 1.0,
                wings: 1.0,
                ..awake
            },
            Pose {
                power: 1.0,
                ..awake
            },
        ];
        for dragon in all().unwrap() {
            let plain = frame(&*dragon, awake, false);
            assert!(plain.data().iter().any(|&b| b != 0), "{}", dragon.name());
            for pose in moods {
                assert_ne!(
                    plain.data(),
                    frame(&*dragon, pose, false).data(),
                    "{} {pose:?}",
                    dragon.name()
                );
            }
        }
    }

    #[test]
    fn every_dragon_keeps_off_the_sides_of_its_frame() {
        let poses = [
            Pose::default(),
            Pose {
                curl: 1.0,
                ..Pose::default()
            },
            Pose {
                wings: 1.0,
                flight: 1.0,
                ..Pose::default()
            },
            Pose {
                wings: -1.0,
                flight: 1.0,
                ..Pose::default()
            },
        ];
        for dragon in all().unwrap() {
            for pose in poses {
                let pixmap = frame(&*dragon, pose, false);
                // a lantern's faint glow may reach the edge; a solid outline may not
                let clipped: Vec<_> = (0..HEIGHT as u32)
                    .flat_map(|y| [(0, y), (WIDTH as u32 - 1, y)])
                    .chain((0..WIDTH as u32).map(|x| (x, 0)))
                    .filter(|&(x, y)| pixmap.pixel(x, y).unwrap().alpha() > 128)
                    .collect();
                assert!(clipped.is_empty(), "{} {pose:?} {clipped:?}", dragon.name());
            }
        }
    }
}
