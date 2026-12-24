//! Draws every dragon in every mood to a PNG, for looking at the art without a
//! compositor: `cargo run --example preview -- sheet.png [dragon|bubbles|eggs] [scale]`

use anyhow::{Context, Result};
use tiny_skia::{Color, Pixmap, PixmapPaint, Transform};
use toothless::bubble::{self, Words};
use toothless::config::Config;
use toothless::dragon;
use toothless::paint::{HEIGHT, Painter, WIDTH};
use toothless::rig::Pose;
use toothless::sense::{Battery, Readings};
use toothless::text::Font;
use toothless::theme::Theme;

fn poses() -> Vec<Pose> {
    let awake = Pose {
        time: 1.3,
        ..Pose::default()
    };
    vec![
        Pose { curl: 1.0, ..awake },
        awake,
        Pose {
            stride: 1.0,
            gait: 0.12,
            gaze: (0.8, -0.6),
            ..awake
        },
        Pose {
            wings: 1.0,
            flight: 1.0,
            ..awake
        },
        Pose {
            wings: -0.8,
            flight: 1.0,
            ..awake
        },
        Pose {
            joy: 1.0,
            hop: 6.0,
            ..awake
        },
        Pose {
            droop: 1.0,
            ..awake
        },
        Pose {
            heat: 1.0,
            wings: 0.4,
            ..awake
        },
        Pose {
            puff: 1.0,
            lids: 0.3,
            ..awake
        },
        Pose {
            power: 1.0,
            wings: 0.7,
            mouth: 0.8,
            ..awake
        },
    ]
}

/// A walk and a moonwalk a step at a time, then the other easter eggs.
fn eggs() -> Vec<Pose> {
    let awake = Pose {
        time: 1.3,
        ..Pose::default()
    };
    let steps = |moonwalk: f32| {
        (0..5).map(move |i| Pose {
            time: 1.3 + i as f32 * 0.15,
            stride: 1.0,
            gait: i as f32 / 5.0,
            moonwalk,
            ..awake
        })
    };
    let melting = [0.3, 0.6, 0.67, 0.8, 0.98].map(|meltdown| Pose {
        time: meltdown * 6.0,
        heat: 1.0,
        meltdown,
        ..awake
    });
    steps(0.0)
        .chain(steps(1.0))
        .chain(melting)
        .chain([
            Pose {
                dizzy: 1.0,
                gaze: (0.7, -0.7),
                ..awake
            },
            Pose {
                festive: true,
                ..awake
            },
        ])
        .collect()
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "sheet.png".to_owned());
    let only = args.next().filter(|name| name != "all");
    let scale: f32 = args.next().map_or(Ok(2.0), |s| s.parse())?;

    if only.as_deref() == Some("bubbles") {
        return bubbles(&path, scale);
    }
    let theme = Theme::default();
    let dragons: Vec<_> = dragon::all()?
        .into_iter()
        .filter(|d| {
            only.as_deref()
                .is_none_or(|name| name == "eggs" || d.name() == name)
        })
        .collect();
    let (w, h) = ((WIDTH * scale) as u32, (HEIGHT * scale) as u32);
    let poses = if only.as_deref() == Some("eggs") {
        eggs()
    } else {
        poses()
    };
    // one dragon wraps onto two rows; a crowd gets a row each
    let columns = if dragons.len() == 1 { 5 } else { poses.len() };
    let rows = (dragons.len() * poses.len()).div_ceil(columns);

    let mut sheet = Pixmap::new(w * columns as u32, h * rows as u32).context("an empty sheet")?;
    sheet.fill(Color::from_rgba8(0x26, 0x23, 0x3a, 0xff));
    for (i, (dragon, pose)) in dragons
        .iter()
        .flat_map(|d| poses.iter().map(move |pose| (d, pose)))
        .enumerate()
    {
        let mut cell = Pixmap::new(w, h).context("an empty cell")?;
        // alternate cells sit on a light wallpaper
        if (i / columns + i % columns) % 2 == 1 {
            cell.fill(Color::from_rgba8(0x8c, 0x93, 0xa8, 0xff));
        }
        dragon::draw(
            &**dragon,
            &mut Painter::new(&mut cell, scale, false),
            pose,
            &theme,
        );
        sheet.draw_pixmap(
            (i % columns) as i32 * w as i32,
            (i / columns) as i32 * h as i32,
            cell.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
    }
    sheet.save_png(path)?;
    Ok(())
}

/// Every kind of speech bubble, over a dragon and under one.
fn bubbles(path: &str, scale: f32) -> Result<()> {
    let config = Config::default();
    let font = Font::find(&config.font)?;
    let readings = Readings {
        cpu: Some(27.0),
        memory: Some(81.0),
        temperature: Some(92.0),
        battery: Some(Battery {
            level: 64.0,
            plugged: false,
        }),
        ..Readings::default()
    };
    let said = |text: &str| Words::Said(text.to_owned());
    let words = [
        bubble::meters(&readings, &config.limits()),
        said("hello"),
        said(
            "the build finished, and every one of the tests passed, so go and have a cup of tea before the next one",
        ),
    ];
    let dragons = dragon::all()?;
    let (w, strip, frame) = (
        (WIDTH * scale) as u32,
        (bubble::HEIGHT * scale) as u32,
        (HEIGHT * scale) as u32,
    );
    let columns = words.len() as u32 * 2;
    let mut sheet = Pixmap::new(w * columns, strip + frame).context("an empty sheet")?;
    sheet.fill(Color::from_rgba8(0x56, 0x52, 0x6e, 0xff));
    for i in 0..columns {
        let below = i >= words.len() as u32;
        let mut cell = Pixmap::new(w, strip).context("an empty cell")?;
        bubble::draw(
            &mut Painter::new(&mut cell, scale, false),
            &words[i as usize % words.len()],
            &font,
            &config.colors,
            config.opacity,
            below,
            below,
        );
        let mut dragon = Pixmap::new(w, frame).context("an empty cell")?;
        dragon::draw(
            &*dragons[i as usize % dragons.len()],
            &mut Painter::new(&mut dragon, scale, below),
            &Pose::default(),
            &config.colors,
        );
        let (bubble_y, dragon_y) = if below { (frame, 0) } else { (0, strip) };
        for (pixels, y) in [(cell, bubble_y), (dragon, dragon_y)] {
            sheet.draw_pixmap(
                (i * w) as i32,
                y as i32,
                pixels.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
        }
    }
    sheet.save_png(path)?;
    Ok(())
}
