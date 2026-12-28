//! RGBA colour type. Channel order follows the Alight Motion project XML: `#AARRGGBB`.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Default for Color {
    fn default() -> Self {
        Color::rgba(0.0, 0.0, 0.0, 1.0)
    }
}

impl Color {
    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Color { r, g, b, a }
    }

    pub fn from_rgba8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: a as f32 / 255.0,
        }
    }

    pub fn to_rgba8(self) -> [u8; 4] {
        [
            (self.r.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (self.g.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (self.b.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
            (self.a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8,
        ]
    }

    /// Parse `#AARRGGBB` (also accepts `#RRGGBB` with alpha 1, and without the leading `#`).
    pub fn parse(s: &str) -> Result<Color, String> {
        let h = s.trim().trim_start_matches('#');
        let hex = |part: &str| -> Result<f32, String> {
            u8::from_str_radix(part, 16)
                .map(|v| v as f32 / 255.0)
                .map_err(|_| format!("invalid colour component '{part}' in '{s}'"))
        };
        match h.len() {
            8 => Ok(Color {
                a: hex(&h[0..2])?,
                r: hex(&h[2..4])?,
                g: hex(&h[4..6])?,
                b: hex(&h[6..8])?,
            }),
            6 => Ok(Color {
                a: 1.0,
                r: hex(&h[0..2])?,
                g: hex(&h[2..4])?,
                b: hex(&h[4..6])?,
            }),
            _ => Err(format!("invalid colour '{s}'")),
        }
    }

    /// Serialise as `#AARRGGBB` with uppercase hex (the form Alight Motion writes).
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.to_rgba8();
        format!("#{a:02X}{r:02X}{g:02X}{b:02X}")
    }

    pub fn lerp(self, other: Color, t: f32) -> Color {
        Color {
            r: self.r + (other.r - self.r) * t,
            g: self.g + (other.g - self.g) * t,
            b: self.b + (other.b - self.b) * t,
            a: self.a + (other.a - self.a) * t,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_aarrggbb() {
        let c = Color::parse("#FFE3914C").unwrap();
        assert_eq!(c.a, 1.0);
        assert_eq!(c.to_rgba8(), [0xE3, 0x91, 0x4C, 0xFF]);
        assert_eq!(c.to_hex(), "#FFE3914C");
    }

    #[test]
    fn parses_lowercase_and_short_form() {
        assert_eq!(Color::parse("#80ff8800").unwrap().to_hex(), "#80FF8800");
        assert_eq!(Color::parse("#FF8800").unwrap().to_hex(), "#FFFF8800");
        assert!(Color::parse("nope").is_err());
    }
}
