use tiny_skia::Path;

use crate::paint::{self, LINE, Painter};
use crate::sense::Readings;
use crate::text::{Font, wrap};
use crate::theme::{Colour, Theme};

/// The strip a speech bubble is drawn in, in design units: above the dragon, or
/// below it when it sits in a top corner.
pub const WIDTH: f32 = paint::WIDTH;
pub const HEIGHT: f32 = 92.0;

const TAIL: f32 = 8.0;
const PADDING: f32 = 9.0;
const SIZE: f32 = 11.0;
const ROW: f32 = 16.0;
/// Room for "memory" and for "100%".
const LABEL: f32 = 48.0;
const VALUE: f32 = 33.0;
/// More than this is cut short with an ellipsis.
const LINES: usize = 4;

/// What a bubble has in it.
#[derive(Debug, Clone, PartialEq)]
pub enum Words {
    Said(String),
    Meters(Vec<Meter>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Meter {
    label: &'static str,
    value: String,
    /// 0 to 1, in whole hundredths so the bubble only redraws when it would look different.
    full: f32,
    level: Level,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Level {
    Fine,
    High,
    Critical,
}

impl Meter {
    fn new(label: &'static str, percent: f32, unit: &str, (high, critical): (f32, f32)) -> Self {
        // iowait can run backwards, which can nudge a reading past 100
        let percent = percent.clamp(0.0, 100.0).round();
        // a battery is worse the lower it gets
        let past = |limit: f32| {
            if high <= critical {
                percent >= limit
            } else {
                percent <= limit
            }
        };
        Self {
            label,
            value: format!("{percent:.0}{unit}"),
            full: percent / 100.0,
            level: if past(critical) {
                Level::Critical
            } else if past(high) {
                Level::High
            } else {
                Level::Fine
            },
        }
    }
}

/// Where each reading starts to look worrying, for the colour of its meter.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub busy: f32,
    pub charging: f32,
    pub memory: f32,
    pub hot: f32,
    pub battery: f32,
}

/// Everything he knows about how the computer is doing.
pub fn meters(readings: &Readings, limits: &Limits) -> Words {
    let mut meters = Vec::new();
    if let Some(cpu) = readings.cpu {
        meters.push(Meter::new("cpu", cpu, "%", (limits.busy, limits.charging)));
    }
    if let Some(memory) = readings.memory {
        let high = (limits.memory - 15.0).max(0.0);
        meters.push(Meter::new("memory", memory, "%", (high, limits.memory)));
    }
    if let Some(temperature) = readings.temperature {
        let high = limits.hot - 15.0;
        meters.push(Meter::new("temp", temperature, "°", (high, limits.hot)));
    }
    if let Some(battery) = readings.battery {
        let label = if battery.plugged {
            "plugged"
        } else {
            "battery"
        };
        // it can't be running out while it's plugged in
        let limits = if battery.plugged {
            (-1.0, -2.0)
        } else {
            (limits.battery + 15.0, limits.battery)
        };
        meters.push(Meter::new(label, battery.level, "%", limits));
    }
    if meters.is_empty() {
        return Words::Said("...".to_owned());
    }
    Words::Meters(meters)
}

/// A rectangle in the strip: x, y, width, height.
pub type Area = (f32, f32, f32, f32);

fn columns(font: &Font) -> usize {
    let room = WIDTH - LINE - PADDING * 2.0;
    (room / font.width("m", SIZE).max(1.0)) as usize
}

/// The panel itself, without its tail, which is what gets blurred behind.
pub fn panel(words: &Words, font: &Font, below: bool) -> Area {
    let (width, height) = match words {
        Words::Said(text) => {
            let lines = wrap(text, columns(font), LINES);
            let widest = lines
                .iter()
                .map(|line| font.width(line, SIZE))
                .fold(0.0, f32::max);
            (
                (widest + PADDING * 2.0 + LINE).max(40.0),
                lines.len().max(1) as f32 * ROW,
            )
        }
        Words::Meters(meters) => (WIDTH, meters.len() as f32 * ROW),
    };
    let width = width.min(WIDTH);
    let height = height + PADDING * 1.4;
    let y = if below { TAIL } else { HEIGHT - TAIL - height };
    (
        ((WIDTH - width) / 2.0).round(),
        y.round(),
        width.round(),
        height.round(),
    )
}

/// Draws a square-cornered panel with its tail towards the dragon. `p` must not be
/// mirrored, or the text would be too; `mirrored` says which way the dragon faces.
pub fn draw(
    p: &mut Painter,
    words: &Words,
    font: &Font,
    theme: &Theme,
    opacity: f32,
    below: bool,
    mirrored: bool,
) {
    let (x, y, width, height) = panel(words, font, below);
    let inset = LINE / 2.0;
    let (left, right) = (x + inset, x + width - inset);
    let (top, bottom) = (y + inset, y + height - inset);
    // over its head, which is ahead of the middle of the frame
    let ahead = if mirrored { -1.0 } else { 1.0 };
    let tail = (WIDTH / 2.0 + ahead * 28.0).clamp(left + 14.0, right - 14.0);
    let outline = if below {
        [
            (left, top),
            (tail - 7.0, top),
            (tail + ahead * 3.0, top - TAIL + LINE),
            (tail + 7.0, top),
            (right, top),
            (right, bottom),
            (left, bottom),
        ]
    } else {
        [
            (left, bottom),
            (tail - 7.0, bottom),
            (tail + ahead * 3.0, bottom + TAIL - LINE),
            (tail + 7.0, bottom),
            (right, bottom),
            (right, top),
            (left, top),
        ]
    };
    let outline = paint::polygon(&outline);
    p.fill(&outline, theme.base.alpha(opacity));
    p.border(&outline, theme.accent(), LINE);

    let baseline = |row: usize| y + PADDING * 0.7 + ROW * row as f32 + ROW * 0.72;
    let write = |p: &mut Painter, text: &str, x: f32, row: usize, colour: Colour| {
        if let Some(path) = font.outline(text, x, baseline(row), SIZE) {
            p.fill(&path, colour);
        }
    };
    match words {
        Words::Said(text) => {
            for (row, line) in wrap(text, columns(font), LINES).iter().enumerate() {
                let x = (WIDTH - font.width(line, SIZE)) / 2.0;
                write(p, line, x, row, theme.text);
            }
        }
        Words::Meters(meters) => {
            for (row, meter) in meters.iter().enumerate() {
                let start = x + PADDING;
                write(p, meter.label, start, row, theme.subtle);
                let end = x + width - PADDING;
                let value = end - font.width(&meter.value, SIZE);
                write(p, &meter.value, value, row, theme.text);

                let from = start + LABEL + 6.0;
                let room = end - VALUE - from;
                let colour = match meter.level {
                    Level::Fine => theme.accent(),
                    Level::High => theme.gold,
                    Level::Critical => theme.love,
                };
                let bar = |width: f32| -> Path {
                    paint::rect(from, baseline(row) - 6.0, width.max(0.01), 4.0)
                };
                p.fill(&bar(room), theme.muted.alpha(0.45));
                p.fill(&bar(room * meter.full), colour);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sense::Battery;

    const LIMITS: Limits = Limits {
        busy: 50.0,
        charging: 85.0,
        memory: 90.0,
        hot: 85.0,
        battery: 20.0,
    };

    fn list(readings: Readings) -> Vec<Meter> {
        match meters(&readings, &LIMITS) {
            Words::Meters(meters) => meters,
            Words::Said(_) => Vec::new(),
        }
    }

    #[test]
    fn shows_only_what_the_computer_has() {
        assert_eq!(
            Words::Said("...".to_owned()),
            meters(&Readings::default(), &LIMITS)
        );
        let cpu = list(Readings {
            cpu: Some(100.3),
            ..Readings::default()
        });
        assert_eq!(1, cpu.len());
        assert_eq!("100%", cpu[0].value);
        assert_eq!(Level::Critical, cpu[0].level);
    }

    #[test]
    fn a_battery_worries_it_low_not_high() {
        let level = |level: f32, plugged: bool| {
            let battery = Some(Battery { level, plugged });
            list(Readings {
                battery,
                ..Readings::default()
            })[0]
                .level
        };
        assert_eq!(Level::Fine, level(90.0, false));
        assert_eq!(Level::High, level(30.0, false));
        assert_eq!(Level::Critical, level(10.0, false));
        assert_eq!(Level::Fine, level(10.0, true));
    }

    #[test]
    fn four_rows_fit_the_strip() {
        const { assert!(4.0 * ROW + PADDING * 1.4 + TAIL <= HEIGHT) };
    }
}
