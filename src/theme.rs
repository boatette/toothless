use anyhow::{Result, bail};
use serde::{Deserialize, Deserializer};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colour {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Colour {
    pub const fn rgb(rgb: u32) -> Self {
        Self {
            r: ((rgb >> 16) & 0xff) as f32 / 255.0,
            g: ((rgb >> 8) & 0xff) as f32 / 255.0,
            b: (rgb & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    /// `#rrggbb` or `#rrggbbaa`; the `#` is optional.
    pub fn parse(text: &str) -> Result<Self> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            bail!("`{text}` is not a colour, expected #rrggbb or #rrggbbaa");
        }
        let colour = Self::rgb(u32::from_str_radix(&hex[..6], 16)?);
        Ok(match hex.get(6..) {
            Some(alpha) if !alpha.is_empty() => {
                colour.alpha(u8::from_str_radix(alpha, 16)? as f32 / 255.0)
            }
            _ => colour,
        })
    }

    pub fn alpha(self, a: f32) -> Self {
        Self {
            a: a.clamp(0.0, 1.0),
            ..self
        }
    }

    /// This colour, `t` of the way to `other`.
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Self {
            r: lerp(self.r, other.r),
            g: lerp(self.g, other.g),
            b: lerp(self.b, other.b),
            a: lerp(self.a, other.a),
        }
    }
}

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// Everything is drawn from these, so a theme recolours every dragon and the bubble.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
    pub base: Colour,
    pub surface: Colour,
    pub overlay: Colour,
    pub muted: Colour,
    pub subtle: Colour,
    pub text: Colour,
    pub love: Colour,
    pub gold: Colour,
    pub rose: Colour,
    pub pine: Colour,
    pub foam: Colour,
    pub iris: Colour,
    /// The bubble's border and its meters; rose when unset.
    pub accent: Option<Colour>,
}

impl Default for Theme {
    /// Rosé Pine.
    fn default() -> Self {
        Self {
            base: Colour::rgb(0x191724),
            surface: Colour::rgb(0x1f1d2e),
            overlay: Colour::rgb(0x26233a),
            muted: Colour::rgb(0x6e6a86),
            subtle: Colour::rgb(0x908caa),
            text: Colour::rgb(0xe0def4),
            love: Colour::rgb(0xeb6f92),
            gold: Colour::rgb(0xf6c177),
            rose: Colour::rgb(0xebbcba),
            pine: Colour::rgb(0x31748f),
            foam: Colour::rgb(0x9ccfd8),
            iris: Colour::rgb(0xc4a7e7),
            accent: None,
        }
    }
}

impl Theme {
    pub fn accent(&self) -> Colour {
        self.accent.unwrap_or(self.rose)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_colours() {
        assert_eq!(Colour::rgb(0xebbcba), Colour::parse("#ebbcba").unwrap());
        assert_eq!(Colour::rgb(0xebbcba), Colour::parse("ebbcba").unwrap());
        assert_eq!(0.0, Colour::parse("#ebbcba00").unwrap().a);
        for bad in ["", "#fff", "#ggffff", "rose", "#ebbcb€"] {
            assert!(Colour::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn overrides_only_what_is_given() {
        let theme: Theme = toml::from_str("pine = \"#112233\"").unwrap();
        assert_eq!(Colour::rgb(0x112233), theme.pine);
        assert_eq!(Theme::default().rose, theme.accent());
    }
}
