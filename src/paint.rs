use tiny_skia::{
    FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke,
    Transform,
};

use crate::theme::Colour;

/// The space every dragon is drawn in, in design units; the ground is at `GROUND`.
/// At the default scale of 4 a unit is one logical pixel.
pub const WIDTH: f32 = 160.0;
pub const HEIGHT: f32 = 128.0;
pub const GROUND: f32 = 125.0;
/// Outline width, the same 2px as the borders on the rest of the desktop.
pub const LINE: f32 = 2.0;

pub type Point = (f32, f32);

pub struct Painter<'a> {
    pixmap: &'a mut Pixmap,
    transform: Transform,
    scale: f32,
    mirrored: bool,
}

impl<'a> Painter<'a> {
    /// Draws into `pixmap` with `scale` pixels to the design unit, facing left when `mirrored`.
    pub fn new(pixmap: &'a mut Pixmap, scale: f32, mirrored: bool) -> Self {
        let transform = if mirrored {
            Transform::from_row(-scale, 0.0, 0.0, scale, WIDTH * scale, 0.0)
        } else {
            Transform::from_scale(scale, scale)
        };
        Self {
            pixmap,
            transform,
            scale,
            mirrored,
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    pub fn mirrored(&self) -> bool {
        self.mirrored
    }

    /// Runs `draw` with everything moved, turned about `pivot` and scaled about it.
    pub fn posed(
        &mut self,
        pivot: Point,
        shift: Point,
        degrees: f32,
        scale: Point,
        draw: impl FnOnce(&mut Painter),
    ) {
        let transform = self
            .transform
            .pre_translate(pivot.0 + shift.0, pivot.1 + shift.1)
            .pre_concat(Transform::from_rotate(degrees))
            .pre_scale(scale.0, scale.1)
            .pre_translate(-pivot.0, -pivot.1);
        draw(&mut Painter {
            pixmap: self.pixmap,
            transform,
            scale: self.scale,
            mirrored: self.mirrored,
        });
    }

    /// Squeezes everything towards the middle of the frame: 1 is face on, 0 edge on
    /// and -1 facing the other way.
    pub fn twirled(&mut self, turn: f32, draw: impl FnOnce(&mut Painter)) {
        // never quite edge on, which would be nothing at all
        let across = turn.abs().max(0.06) * turn.signum();
        draw(&mut Painter {
            transform: self
                .transform
                .pre_translate(WIDTH / 2.0, 0.0)
                .pre_scale(across, 1.0)
                .pre_translate(-WIDTH / 2.0, 0.0),
            pixmap: self.pixmap,
            scale: self.scale,
            mirrored: self.mirrored != (across < 0.0),
        });
    }

    pub fn turned(&mut self, pivot: Point, degrees: f32, draw: impl FnOnce(&mut Painter)) {
        self.posed(pivot, (0.0, 0.0), degrees, (1.0, 1.0), draw);
    }

    pub fn fill(&mut self, path: &Path, colour: Colour) {
        self.pixmap.fill_path(
            path,
            &paint(colour),
            FillRule::Winding,
            self.transform,
            None,
        );
    }

    pub fn stroke(&mut self, path: &Path, colour: Colour, width: f32) {
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };
        self.pixmap
            .stroke_path(path, &paint(colour), &stroke, self.transform, None);
    }

    /// A stroke with square corners, for panels rather than dragons.
    pub fn border(&mut self, path: &Path, colour: Colour, width: f32) {
        let stroke = Stroke {
            width,
            ..Stroke::default()
        };
        self.pixmap
            .stroke_path(path, &paint(colour), &stroke, self.transform, None);
    }

    /// Shapes that read as one, with a single outline around the lot.
    pub fn joined(&mut self, shapes: &[&Path], fill: Colour, line: Colour) {
        // Round joins at every point of a smooth outline add an eighth to the cost of a
        // frame, and only show at a sharp tip, which a short mitre suits.
        let stroke = Stroke {
            width: LINE * 2.0,
            miter_limit: 2.0,
            line_join: LineJoin::Miter,
            ..Stroke::default()
        };
        for shape in shapes {
            self.pixmap
                .stroke_path(shape, &paint(line), &stroke, self.transform, None);
        }
        for shape in shapes {
            self.fill(shape, fill);
        }
    }

    pub fn dot(&mut self, at: Point, radius: f32, colour: Colour) {
        self.fill(&ellipse(at, radius, radius), colour);
    }

    /// A soft round light.
    pub fn glow(&mut self, at: Point, radius: f32, colour: Colour) {
        const RINGS: usize = 6;
        for ring in 0..RINGS {
            let t = (ring + 1) as f32 / RINGS as f32;
            self.dot(
                at,
                radius * (1.0 - t * 0.85),
                colour.alpha(colour.a * 0.3 * t),
            );
        }
    }

    /// Copies pixels straight in, with their bottom edge on the bottom of the frame.
    /// `pixels` are premultiplied RGBA.
    pub fn image(&mut self, pixels: Pixmap) {
        let y = self.pixmap.height() as i32 - pixels.height() as i32;
        self.pixmap.draw_pixmap(
            0,
            y,
            pixels.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
}

fn paint(colour: Colour) -> Paint<'static> {
    let mut paint = Paint {
        anti_alias: true,
        ..Paint::default()
    };
    let unit = |c: f32| c.clamp(0.0, 1.0);
    if let Some(colour) = tiny_skia::Color::from_rgba(
        unit(colour.r),
        unit(colour.g),
        unit(colour.b),
        unit(colour.a),
    ) {
        paint.set_color(colour);
    }
    paint
}

/// An empty path is an error in tiny-skia; a speck nobody sees is easier to pass around.
fn finish(builder: PathBuilder) -> Path {
    builder
        .finish()
        .unwrap_or_else(|| PathBuilder::from_rect(speck()))
}

fn speck() -> Rect {
    Rect::from_xywh(-1000.0, -1000.0, 0.01, 0.01).expect("a finite rectangle")
}

pub fn ellipse(at: Point, rx: f32, ry: f32) -> Path {
    Rect::from_xywh(at.0 - rx, at.1 - ry, rx * 2.0, ry * 2.0)
        .and_then(PathBuilder::from_oval)
        .unwrap_or_else(|| PathBuilder::from_rect(speck()))
}

pub fn rect(x: f32, y: f32, width: f32, height: f32) -> Path {
    PathBuilder::from_rect(Rect::from_xywh(x, y, width, height).unwrap_or_else(speck))
}

pub fn polygon(points: &[Point]) -> Path {
    let mut builder = PathBuilder::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        if i == 0 {
            builder.move_to(x, y);
        } else {
            builder.line_to(x, y);
        }
    }
    builder.close();
    finish(builder)
}

/// Straight strokes from point to point, left open.
pub fn zigzag(points: &[Point]) -> Path {
    let mut builder = PathBuilder::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        if i == 0 {
            builder.move_to(x, y);
        } else {
            builder.line_to(x, y);
        }
    }
    finish(builder)
}

/// A smooth open line through every point.
pub fn curve(points: &[Point]) -> Path {
    let mut builder = PathBuilder::new();
    if let Some(&(x, y)) = points.first() {
        builder.move_to(x, y);
    }
    let last = points.len().saturating_sub(1);
    for i in 0..last {
        let before = points[i.saturating_sub(1)];
        let after = points[(i + 2).min(last)];
        bend(&mut builder, before, points[i], points[i + 1], after);
    }
    finish(builder)
}

/// A smooth closed shape through every point.
pub fn blob(points: &[Point]) -> Path {
    let mut builder = PathBuilder::new();
    let n = points.len();
    if n > 2 {
        builder.move_to(points[0].0, points[0].1);
        for i in 0..n {
            bend(
                &mut builder,
                points[(i + n - 1) % n],
                points[i],
                points[(i + 1) % n],
                points[(i + 2) % n],
            );
        }
        builder.close();
    }
    finish(builder)
}

// one Catmull-Rom span from `a` to `b`, as a cubic
fn bend(builder: &mut PathBuilder, before: Point, a: Point, b: Point, after: Point) {
    builder.cubic_to(
        a.0 + (b.0 - before.0) / 6.0,
        a.1 + (b.1 - before.1) / 6.0,
        b.0 - (after.0 - a.0) / 6.0,
        b.1 - (after.1 - a.1) / 6.0,
        b.0,
        b.1,
    );
}

/// Points along the smooth line through `spine`, `steps` to each span. The third
/// number is carried along with them, for a width.
pub fn along(spine: &[(f32, f32, f32)], steps: usize) -> Vec<(f32, f32, f32)> {
    let last = spine.len().saturating_sub(1);
    let mut out = Vec::with_capacity(last * steps + 1);
    for i in 0..last {
        let (p0, p1, p2, p3) = (
            spine[i.saturating_sub(1)],
            spine[i],
            spine[i + 1],
            spine[(i + 2).min(last)],
        );
        for step in 0..steps {
            let t = step as f32 / steps as f32;
            let at = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t
                    + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((
                at(p0.0, p1.0, p2.0, p3.0),
                at(p0.1, p1.1, p2.1, p3.1),
                (p1.2 + (p2.2 - p1.2) * t).max(0.0),
            ));
        }
    }
    out.extend(spine.last());
    out
}

/// A tube along `spine` of (x, y, radius), round at both ends: bodies, necks, tails, legs.
pub fn tube(spine: &[(f32, f32, f32)]) -> Path {
    const STEPS: usize = 5;
    const CAP: usize = 5;
    let points = along(spine, STEPS);
    let n = points.len();
    if n < 2 {
        return PathBuilder::from_rect(speck());
    }

    let heading = |i: usize| {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(n - 1)]);
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    let edge = |i: usize, side: f32| {
        let (x, y, r) = points[i];
        let angle = heading(i) + side * std::f32::consts::FRAC_PI_2;
        (x + angle.cos() * r, y + angle.sin() * r)
    };
    let cap = |i: usize, from: f32| {
        let (x, y, r) = points[i];
        let start = heading(i) + from;
        (1..CAP).map(move |k| {
            let angle = start + std::f32::consts::PI * k as f32 / CAP as f32;
            (x + angle.cos() * r, y + angle.sin() * r)
        })
    };

    let mut outline: Vec<Point> = (0..n).map(|i| edge(i, -1.0)).collect();
    outline.extend(cap(n - 1, -std::f32::consts::FRAC_PI_2));
    outline.extend((0..n).rev().map(|i| edge(i, 1.0)));
    outline.extend(cap(0, std::f32::consts::FRAC_PI_2));
    polygon(&outline)
}

/// A pointed leaf from `base`, `length` long at `degrees` (0 ahead, -90 up).
pub fn leaf(base: Point, length: f32, width: f32, degrees: f32) -> Path {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let at = |along: f32, across: f32| {
        (
            base.0 + cos * along - sin * across,
            base.1 + sin * along + cos * across,
        )
    };
    let mut builder = PathBuilder::new();
    let tip = at(length, 0.0);
    builder.move_to(base.0, base.1);
    let (a, b) = (at(length * 0.25, -width), at(length * 0.7, -width * 0.8));
    builder.cubic_to(a.0, a.1, b.0, b.1, tip.0, tip.1);
    let (a, b) = (at(length * 0.7, width * 0.8), at(length * 0.25, width));
    builder.cubic_to(a.0, a.1, b.0, b.1, base.0, base.1);
    builder.close();
    finish(builder)
}

/// Rewrites tiny-skia's RGBA as the BGRA that wl_shm's ARGB8888 is in memory.
pub fn to_argb8888(pixels: &[u8], out: &mut [u8]) {
    for (from, to) in pixels.chunks_exact(4).zip(out.chunks_exact_mut(4)) {
        to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_red_and_blue() {
        let mut out = [0; 4];
        to_argb8888(&[1, 2, 3, 4], &mut out);
        assert_eq!([3, 2, 1, 4], out);
    }

    #[test]
    fn degenerate_shapes_are_harmless() {
        for path in [
            polygon(&[]),
            blob(&[(0.0, 0.0)]),
            curve(&[]),
            tube(&[(1.0, 1.0, 1.0)]),
            ellipse((0.0, 0.0), 0.0, 0.0),
        ] {
            assert!(!path.is_empty());
        }
    }

    #[test]
    fn mirroring_faces_it_the_other_way() {
        let lit = |mirrored: bool| {
            let mut pixmap = Pixmap::new(WIDTH as u32, HEIGHT as u32).unwrap();
            Painter::new(&mut pixmap, 1.0, mirrored).dot((20.0, 20.0), 5.0, Colour::rgb(0xffffff));
            (
                pixmap.pixel(20, 20).unwrap().alpha(),
                pixmap.pixel(140, 20).unwrap().alpha(),
            )
        };
        assert_eq!((255, 0), lit(false));
        assert_eq!((0, 255), lit(true));
    }
}
