//! Typed property values used by `<property>`, `<kf>` and the transform children.

use crate::color::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropType {
    Float,
    Int,
    Bool,
    String,
    Vec2,
    Vec3,
    Vec4,
    Quat,
    Color,
    Uri,
    Size,
    Image,
}

impl PropType {
    pub fn parse(s: &str) -> Result<PropType, String> {
        Ok(match s {
            "float" => PropType::Float,
            "int" => PropType::Int,
            "bool" | "boolean" => PropType::Bool,
            "string" => PropType::String,
            "vec2" => PropType::Vec2,
            "vec3" => PropType::Vec3,
            "vec4" => PropType::Vec4,
            "quat" => PropType::Quat,
            "color" => PropType::Color,
            "uri" => PropType::Uri,
            "size" => PropType::Size,
            "image/jpeg" | "image/png" | "image" => PropType::Image,
            other => return Err(format!("unknown property type '{other}'")),
        })
    }

    pub fn as_xml(self) -> &'static str {
        match self {
            PropType::Float => "float",
            PropType::Int => "int",
            PropType::Bool => "bool",
            PropType::String => "string",
            PropType::Vec2 => "vec2",
            PropType::Vec3 => "vec3",
            PropType::Vec4 => "vec4",
            PropType::Quat => "quat",
            PropType::Color => "color",
            PropType::Uri => "uri",
            PropType::Size => "size",
            PropType::Image => "image",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Float(f32),
    Int(i64),
    Bool(bool),
    Text(String),
    Vec2([f32; 2]),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    Color(Color),
}

impl Value {
    pub fn zero_for(ty: PropType) -> Value {
        match ty {
            PropType::Float => Value::Float(0.0),
            PropType::Int => Value::Int(0),
            PropType::Bool => Value::Bool(false),
            PropType::String | PropType::Uri | PropType::Image => Value::Text(String::new()),
            PropType::Vec2 | PropType::Size => Value::Vec2([0.0, 0.0]),
            PropType::Vec3 => Value::Vec3([0.0, 0.0, 0.0]),
            PropType::Vec4 | PropType::Quat => Value::Vec4([0.0, 0.0, 0.0, 0.0]),
            PropType::Color => Value::Color(Color::default()),
        }
    }

    pub fn parse(ty: PropType, s: &str) -> Result<Value, String> {
        let s = s.trim();
        let f = |x: &str| -> Result<f32, String> {
            x.trim()
                .parse::<f32>()
                .map_err(|_| format!("invalid number '{x}' in '{s}'"))
        };
        let csv = || -> Result<Vec<f32>, String> { s.split(',').map(f).collect() };
        Ok(match ty {
            PropType::Float => Value::Float(f(s)?),
            PropType::Int => Value::Int(
                s.parse::<i64>()
                    .or_else(|_| f(s).map(|v| v.round() as i64))
                    .map_err(|_| format!("invalid int '{s}'"))?,
            ),
            PropType::Bool => Value::Bool(match s {
                "true" | "1" => true,
                "false" | "0" => false,
                other => return Err(format!("invalid bool '{other}'")),
            }),
            PropType::String | PropType::Uri | PropType::Image => Value::Text(s.to_string()),
            PropType::Vec2 | PropType::Size => {
                let v = csv()?;
                if v.len() < 2 {
                    return Err(format!("vec2 needs 2 numbers: '{s}'"));
                }
                Value::Vec2([v[0], v[1]])
            }
            PropType::Vec3 => {
                // Real project files write `<location value="x,y"/>` for 2D placements.
                let v = csv()?;
                match v.len() {
                    2 => Value::Vec3([v[0], v[1], 0.0]),
                    3 => Value::Vec3([v[0], v[1], v[2]]),
                    _ => return Err(format!("vec3 needs 2 or 3 numbers: '{s}'")),
                }
            }
            PropType::Vec4 | PropType::Quat => {
                let v = csv()?;
                if v.len() < 4 {
                    return Err(format!("vec4/quat needs 4 numbers: '{s}'"));
                }
                Value::Vec4([v[0], v[1], v[2], v[3]])
            }
            PropType::Color => Value::Color(Color::parse(s)?),
        })
    }

    /// Inverse of `parse` for the `value="..."` / `v="..."` attribute.
    /// Numbers use six decimals, the form Alight Motion writes in project files.
    pub fn to_xml(&self) -> String {
        let f6 = |v: f32| -> String {
            if !v.is_finite() {
                return "0.000000".into();
            }
            let s = format!("{v:.6}");
            if s == "-0.000000" {
                "0.000000".into()
            } else {
                s
            }
        };
        match self {
            Value::Float(v) => f6(*v),
            Value::Int(v) => v.to_string(),
            Value::Bool(v) => if *v { "true" } else { "false" }.to_string(),
            Value::Text(s) => s.clone(),
            Value::Vec2(v) => format!("{},{}", f6(v[0]), f6(v[1])),
            Value::Vec3(v) => format!("{},{},{}", f6(v[0]), f6(v[1]), f6(v[2])),
            Value::Vec4(v) => format!("{},{},{},{}", f6(v[0]), f6(v[1]), f6(v[2]), f6(v[3])),
            Value::Color(c) => c.to_hex(),
        }
    }

    pub fn as_f32(&self) -> f32 {
        match self {
            Value::Float(v) => *v,
            Value::Int(v) => *v as f32,
            Value::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Value::Vec2(v) => v[0],
            Value::Vec3(v) => v[0],
            Value::Vec4(v) => v[0],
            Value::Color(c) => c.r,
            Value::Text(t) => t.parse().unwrap_or(0.0),
        }
    }

    pub fn as_vec2(&self) -> [f32; 2] {
        match self {
            Value::Vec2(v) => *v,
            Value::Vec3(v) => [v[0], v[1]],
            Value::Vec4(v) => [v[0], v[1]],
            other => [other.as_f32(), other.as_f32()],
        }
    }

    pub fn as_vec3(&self) -> [f32; 3] {
        match self {
            Value::Vec3(v) => *v,
            Value::Vec2(v) => [v[0], v[1], 0.0],
            Value::Vec4(v) => [v[0], v[1], v[2]],
            other => [other.as_f32(), other.as_f32(), other.as_f32()],
        }
    }

    pub fn as_color(&self) -> Color {
        match self {
            Value::Color(c) => *c,
            _ => Color::default(),
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(v) => *v != 0,
            Value::Float(v) => *v != 0.0,
            _ => false,
        }
    }

    /// Linear interpolation between two values of the same shape. Non-interpolatable
    /// values (text, bool, int) snap at 0.5.
    pub fn lerp(&self, other: &Value, t: f32) -> Value {
        match (self, other) {
            (Value::Float(a), Value::Float(b)) => Value::Float(a + (b - a) * t),
            (Value::Vec2(a), Value::Vec2(b)) => {
                Value::Vec2([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
            }
            (Value::Vec3(a), Value::Vec3(b)) => Value::Vec3([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]),
            (Value::Vec4(a), Value::Vec4(b)) => Value::Vec4([
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
                a[3] + (b[3] - a[3]) * t,
            ]),
            (Value::Color(a), Value::Color(b)) => Value::Color(a.lerp(*b, t)),
            // Mixed numeric kinds degrade to float interpolation.
            (a, b) => match (a, b) {
                (Value::Text(_), _) | (_, Value::Text(_)) => {
                    if t < 0.5 {
                        a.clone()
                    } else {
                        b.clone()
                    }
                }
                (Value::Bool(_), _) | (_, Value::Bool(_)) => {
                    if t < 0.5 {
                        a.clone()
                    } else {
                        b.clone()
                    }
                }
                (Value::Int(x), _) => Value::Int(*x),
                _ => Value::Float(a.as_f32() + (b.as_f32() - a.as_f32()) * t),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_type() {
        assert_eq!(Value::parse(PropType::Float, "0.5").unwrap(), Value::Float(0.5));
        assert_eq!(Value::parse(PropType::Int, "3").unwrap(), Value::Int(3));
        assert_eq!(Value::parse(PropType::Bool, "true").unwrap(), Value::Bool(true));
        assert_eq!(Value::parse(PropType::Vec2, "1,2").unwrap(), Value::Vec2([1.0, 2.0]));
        assert_eq!(
            Value::parse(PropType::Vec3, "1,2,3").unwrap(),
            Value::Vec3([1.0, 2.0, 3.0])
        );
        assert_eq!(
            Value::parse(PropType::Quat, "0,0,0,1").unwrap(),
            Value::Vec4([0.0, 0.0, 0.0, 1.0])
        );
        assert_eq!(
            Value::parse(PropType::Color, "#FF112233").unwrap(),
            Value::Color(Color::rgba(0x11 as f32 / 255.0, 0x22 as f32 / 255.0, 0x33 as f32 / 255.0, 1.0))
        );
        assert!(Value::parse(PropType::Vec2, "1").is_err());
        assert!(Value::parse(PropType::Float, "abc").is_err());
    }

    #[test]
    fn roundtrips_through_xml_form() {
        let cases = vec![
            (PropType::Float, "0.5"),
            (PropType::Int, "7"),
            (PropType::Vec2, "540.0,960.0"),
            (PropType::Vec3, "540.0,960.0,0.0"),
            (PropType::Color, "#FFE3914C"),
        ];
        for (ty, text) in cases {
            let v = Value::parse(ty, text).unwrap();
            let again = Value::parse(ty, &v.to_xml()).unwrap();
            assert_eq!(v, again, "roundtrip {ty:?} {text}");
        }
    }
}
