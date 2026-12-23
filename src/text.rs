use anyhow::{Context, Result};
use fontdb::{Database, Family, Query};
use tiny_skia::{Path, PathBuilder, Transform};
use ttf_parser::{Face, OutlineBuilder};

/// A font, for drawing text as shapes.
pub struct Font {
    data: Vec<u8>,
    index: u32,
}

impl Font {
    /// `family` if it's installed, else whatever the system uses for monospace.
    pub fn find(family: &str) -> Result<Self> {
        let mut fonts = Database::new();
        fonts.load_system_fonts();
        let id = fonts
            .query(&Query {
                families: &[Family::Name(family), Family::Monospace],
                ..Query::default()
            })
            .or_else(|| {
                fonts
                    .faces()
                    .find(|face| face.monospaced)
                    .map(|face| face.id)
            })
            .with_context(|| format!("neither {family} nor any monospace font is installed"))?;
        if let Some(face) = fonts.face(id)
            && !face.families.iter().any(|(name, _)| name == family)
        {
            log::warn!(
                "font {family} is not installed, using {}",
                face.families.first().map_or("another", |(name, _)| name)
            );
        }
        let (data, index) = fonts
            .with_face_data(id, |data, index| (data.to_vec(), index))
            .context("could not read the font")?;
        Face::parse(&data, index).context("could not parse the font")?;
        Ok(Self { data, index })
    }

    fn face(&self) -> Option<Face<'_>> {
        Face::parse(&self.data, self.index).ok()
    }

    /// How wide `text` is at `size`.
    pub fn width(&self, text: &str, size: f32) -> f32 {
        let Some(face) = self.face() else { return 0.0 };
        let units: u32 = text.chars().map(|c| advance(&face, c)).sum();
        units as f32 * size / face.units_per_em() as f32
    }

    /// `text` as one shape, starting at `x` with its baseline at `y`. None when there
    /// is nothing to draw.
    pub fn outline(&self, text: &str, x: f32, y: f32, size: f32) -> Option<Path> {
        let face = self.face()?;
        let mut pen = Pen {
            path: PathBuilder::new(),
            x: 0.0,
        };
        for c in text.chars() {
            if let Some(glyph) = face.glyph_index(c) {
                face.outline_glyph(glyph, &mut pen);
            }
            pen.x += advance(&face, c) as f32;
        }
        let scale = size / face.units_per_em() as f32;
        // fonts measure up from the baseline, the screen measures down
        pen.path
            .finish()?
            .transform(Transform::from_row(scale, 0.0, 0.0, -scale, x, y))
    }
}

fn advance(face: &Face, c: char) -> u32 {
    let glyph = face.glyph_index(c).unwrap_or_default();
    face.glyph_hor_advance(glyph).unwrap_or(0) as u32
}

struct Pen {
    path: PathBuilder,
    x: f32,
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path.move_to(self.x + x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path.line_to(self.x + x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.path.quad_to(self.x + x1, y1, self.x + x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.path
            .cubic_to(self.x + x1, y1, self.x + x2, y2, self.x + x, y);
    }
    fn close(&mut self) {
        self.path.close();
    }
}

/// Breaks `text` into at most `lines` lines of `columns` characters, between words
/// where it can. What doesn't fit ends in an ellipsis.
pub fn wrap(text: &str, columns: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let mut word: Vec<char> = word.chars().filter(|c| !c.is_control()).collect();
        if let Some(line) = out.last_mut()
            && line.chars().count() + 1 + word.len() <= columns
        {
            line.push(' ');
            line.extend(word);
            continue;
        }
        while word.len() > columns {
            let rest = word.split_off(columns);
            out.push(word.into_iter().collect());
            word = rest;
        }
        if !word.is_empty() {
            out.push(word.into_iter().collect());
        }
    }
    if out.len() > lines {
        out.truncate(lines);
        if let Some(last) = out.last_mut() {
            let kept: String = last.chars().take(columns.saturating_sub(1)).collect();
            *last = format!("{}…", kept.trim_end());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_between_words() {
        assert_eq!(
            vec!["the quick", "brown fox"],
            wrap("the quick brown  fox", 10, 4)
        );
        // a word too long for a line is cut
        assert_eq!(vec!["abcdef", "gh ij"], wrap("abcdefgh ij", 6, 4));
        assert!(wrap("  ", 10, 4).is_empty());
    }

    #[test]
    fn says_so_when_it_runs_out_of_room() {
        let lines = wrap("one two three four five six", 9, 2);
        assert_eq!(vec!["one two", "three…"], lines);
        assert!(lines.iter().all(|line| line.chars().count() <= 9));
    }
}
