use anyhow::Result;
use tiny_skia::{IntSize, Pixmap};

use super::Dragon;
use crate::art::{self, Art, Face, SNORE_STEPS};
use crate::paint::{self, Painter, Point};
use crate::rig::Pose;
use crate::sprite::BYTES_PER_PIXEL;
use crate::theme::Theme;

pub const NAME: &str = "toothless";
/// Design units to a sprite pixel.
const CELL: f32 = 4.0;

/// The original pixel sprite, drawn by `art` exactly as it always was.
pub struct Classic(Art);

impl Classic {
    pub fn load() -> Result<Self> {
        Ok(Self(Art::load()?))
    }
}

/// The sprite's nearest match for a pose.
fn sprite_pose(pose: &Pose) -> art::Pose {
    if pose.curl > 0.5 {
        return art::Pose::Sleep {
            breath: pose.breath > 0.5,
            snore: ((pose.time / 0.6) as u32 % SNORE_STEPS as u32) as u8,
        };
    }
    if pose.power > 0.5 {
        const PULSE: [i32; 4] = [1, 2, 3, 2];
        return art::Pose::Charge {
            glow: PULSE[(pose.time / 0.12) as usize % PULSE.len()],
        };
    }
    let step = if pose.stride > 0.5 && pose.gait.fract() > 0.5 {
        1
    } else {
        0
    };
    art::Pose::Sit {
        face: if pose.joy > 0.5 {
            Face::Happy
        } else if pose.lids > 0.5 || pose.droop > 0.5 {
            Face::Blink
        } else {
            Face::Plain
        },
        wing: pose.wings > 0.3,
        // the frame has four cells of room above him
        hop: ((pose.hop / CELL).round() as i32 + step).clamp(0, 4),
    }
}

impl Dragon for Classic {
    fn name(&self) -> &'static str {
        NAME
    }

    fn about(&self) -> &'static str {
        "the original pixel sprite"
    }

    fn head(&self, pose: &Pose) -> Point {
        if pose.curl > 0.5 {
            (104.0, 96.0)
        } else {
            (104.0, 52.0)
        }
    }

    fn draw(&self, p: &mut Painter, pose: &Pose, _theme: &Theme) {
        let cell = ((CELL * p.scale()).round() as usize).max(1);
        let (width, height) = (art::WIDTH * cell, art::HEIGHT * cell);
        let mut argb = vec![0; width * height * BYTES_PER_PIXEL];
        self.0
            .render(sprite_pose(pose))
            .blit(&mut argb, cell, p.mirrored());
        // swapping red and blue goes both ways
        let mut rgba = vec![0; argb.len()];
        paint::to_argb8888(&argb, &mut rgba);
        if let Some(pixels) = IntSize::from_wh(width as u32, height as u32)
            .and_then(|size| Pixmap::from_vec(rgba, size))
        {
            p.image(pixels);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::{HEIGHT, WIDTH};

    #[test]
    fn draws_the_sprite_pixel_for_pixel() {
        let classic = Classic::load().unwrap();
        for mirrored in [false, true] {
            let mut pixmap = Pixmap::new(WIDTH as u32, HEIGHT as u32).unwrap();
            classic.draw(
                &mut Painter::new(&mut pixmap, 1.0, mirrored),
                &Pose::default(),
                &Theme::default(),
            );
            let mut drawn = vec![0; pixmap.data().len()];
            paint::to_argb8888(pixmap.data(), &mut drawn);

            let mut sprite = vec![0; art::WIDTH * art::HEIGHT * 16 * BYTES_PER_PIXEL];
            Art::load()
                .unwrap()
                .render(sprite_pose(&Pose::default()))
                .blit(&mut sprite, 4, mirrored);
            assert!(drawn.ends_with(&sprite), "mirrored {mirrored}");
        }
    }
}
