//! CSS colours.

use crate::css::Value;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Red, green, blue, opacity, from 0 to 1.
pub type Color = [f32; 4];

/// Reads a colour (`currentcolor` excepted).
pub fn parse(v: &Value) -> Option<Color> {
    match v {
        Value::Hash(h) => hex(h),
        Value::Ident(name) if name == "transparent" => Some([0.0; 4]),
        Value::Ident(name) => NAMED.get(name.as_str()).copied(),
        Value::Func(name, args) => function(name, args),
        _ => None,
    }
}

fn hex(h: &str) -> Option<Color> {
    if !h.is_ascii() {
        return None;
    }
    let digits: Vec<u32> = h.chars().map(|c| c.to_digit(16)).collect::<Option<_>>()?;
    let c: Vec<u32> = match digits.len() {
        3 | 4 => digits.iter().map(|d| d * 17).collect(),
        6 | 8 => digits.chunks(2).map(|d| d[0] * 16 + d[1]).collect(),
        _ => return None,
    };
    let f = |i: usize| c.get(i).map_or(1.0, |v| *v as f32 / 255.0);
    Some([f(0), f(1), f(2), f(3)])
}

fn function(name: &str, args: &[Value]) -> Option<Color> {
    let n: Vec<(f32, &str)> = args
        .iter()
        .filter(|a| !matches!(a, Value::Delim(',' | '/')))
        .map(|a| match a {
            Value::Num(n, unit) => Some((*n, unit.as_str())),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if !(3..=4).contains(&n.len()) {
        return None;
    }
    let alpha = n
        .get(3)
        .map_or(1.0, |(a, unit)| if *unit == "%" { a / 100.0 } else { *a });
    let rgb = match name {
        "rgb" | "rgba" => [0, 1, 2].map(|i| {
            let (v, unit) = n[i];
            if unit == "%" {
                v / 100.0
            } else {
                (v / 255.0).clamp(0.0, 1.0)
            }
        }),
        "hsl" | "hsla" => {
            let h = (n[0].0 / 360.0).rem_euclid(1.0) * 12.0;
            let (s, l) = (
                (n[1].0 / 100.0).clamp(0.0, 1.0),
                (n[2].0 / 100.0).clamp(0.0, 1.0),
            );
            [0.0, 8.0, 4.0].map(|k| {
                let k: f32 = (k + h) % 12.0;
                l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
            })
        }
        _ => return None,
    };
    let [r, g, b] = rgb.map(|v| v.clamp(0.0, 1.0));
    Some([r, g, b, alpha.clamp(0.0, 1.0)])
}

static NAMED: LazyLock<HashMap<&str, Color>> = LazyLock::new(|| {
    let named = NAMES.split(' ').filter_map(|n| n.split_once('#'));
    named.filter_map(|(n, h)| Some((n, hex(h)?))).collect()
});

const NAMES: &str = "aliceblue#f0f8ff antiquewhite#faebd7 aqua#00ffff aquamarine#7fffd4 azure#f0ffff beige#f5f5dc bisque#ffe4c4 black#000000 blanchedalmond#ffebcd blue#0000ff blueviolet#8a2be2 brown#a52a2a burlywood#deb887 cadetblue#5f9ea0 chartreuse#7fff00 chocolate#d2691e coral#ff7f50 cornflowerblue#6495ed cornsilk#fff8dc crimson#dc143c cyan#00ffff darkblue#00008b darkcyan#008b8b darkgoldenrod#b8860b darkgray#a9a9a9 darkgreen#006400 darkgrey#a9a9a9 darkkhaki#bdb76b darkmagenta#8b008b darkolivegreen#556b2f darkorange#ff8c00 darkorchid#9932cc darkred#8b0000 darksalmon#e9967a darkseagreen#8fbc8f darkslateblue#483d8b darkslategray#2f4f4f darkslategrey#2f4f4f darkturquoise#00ced1 darkviolet#9400d3 deeppink#ff1493 deepskyblue#00bfff dimgray#696969 dimgrey#696969 dodgerblue#1e90ff firebrick#b22222 floralwhite#fffaf0 forestgreen#228b22 fuchsia#ff00ff gainsboro#dcdcdc ghostwhite#f8f8ff gold#ffd700 goldenrod#daa520 gray#808080 green#008000 greenyellow#adff2f grey#808080 honeydew#f0fff0 hotpink#ff69b4 indianred#cd5c5c indigo#4b0082 ivory#fffff0 khaki#f0e68c lavender#e6e6fa lavenderblush#fff0f5 lawngreen#7cfc00 lemonchiffon#fffacd lightblue#add8e6 lightcoral#f08080 lightcyan#e0ffff lightgoldenrodyellow#fafad2 lightgray#d3d3d3 lightgreen#90ee90 lightgrey#d3d3d3 lightpink#ffb6c1 lightsalmon#ffa07a lightseagreen#20b2aa lightskyblue#87cefa lightslategray#778899 lightslategrey#778899 lightsteelblue#b0c4de lightyellow#ffffe0 lime#00ff00 limegreen#32cd32 linen#faf0e6 magenta#ff00ff maroon#800000 mediumaquamarine#66cdaa mediumblue#0000cd mediumorchid#ba55d3 mediumpurple#9370db mediumseagreen#3cb371 mediumslateblue#7b68ee mediumspringgreen#00fa9a mediumturquoise#48d1cc mediumvioletred#c71585 midnightblue#191970 mintcream#f5fffa mistyrose#ffe4e1 moccasin#ffe4b5 navajowhite#ffdead navy#000080 oldlace#fdf5e6 olive#808000 olivedrab#6b8e23 orange#ffa500 orangered#ff4500 orchid#da70d6 palegoldenrod#eee8aa palegreen#98fb98 paleturquoise#afeeee palevioletred#db7093 papayawhip#ffefd5 peachpuff#ffdab9 peru#cd853f pink#ffc0cb plum#dda0dd powderblue#b0e0e6 purple#800080 rebeccapurple#663399 red#ff0000 rosybrown#bc8f8f royalblue#4169e1 saddlebrown#8b4513 salmon#fa8072 sandybrown#f4a460 seagreen#2e8b57 seashell#fff5ee sienna#a0522d silver#c0c0c0 skyblue#87ceeb slateblue#6a5acd slategray#708090 slategrey#708090 snow#fffafa springgreen#00ff7f steelblue#4682b4 tan#d2b48c teal#008080 thistle#d8bfd8 tomato#ff6347 turquoise#40e0d0 violet#ee82ee wheat#f5deb3 white#ffffff whitesmoke#f5f5f5 yellow#ffff00 yellowgreen#9acd32";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::parse_value;

    #[test]
    fn colours_are_read() {
        let c = |s: &str| {
            parse(&parse_value(s).expect(s)[0]).map(|c| c.map(|v| (v * 255.0).round() as u8))
        };
        assert_eq!(c("#f00"), Some([255, 0, 0, 255]));
        assert_eq!(c("#11223380"), Some([17, 34, 51, 128]));
        assert_eq!(c("rebeccapurple"), Some([102, 51, 153, 255]));
        assert_eq!(c("rgb(1, 2, 3)"), Some([1, 2, 3, 255]));
        assert_eq!(c("rgba(1 2 3 / 50%)"), Some([1, 2, 3, 128]));
        assert_eq!(c("hsl(120, 100%, 25%)"), Some([0, 128, 0, 255]));
        assert_eq!(c("hsl(210deg 50% 60%)"), Some([102, 153, 204, 255]));
        for bad in ["#ff", "rouge", "rgb(1,2)", "#ggg", "#é"] {
            assert_eq!(c(bad), None, "{bad}");
        }
    }
}
