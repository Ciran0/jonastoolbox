//! Operators, built-in functions and methods of the taught subset, with GDScript 4
//! semantics where beginners trip:
//!
//! - `7 / 2` is `3` (integer division, truncated toward zero), `7 / 2.0` is `3.5`;
//! - `%` works on integers only and keeps the sign of the left value (`-7 % 3` is `-1`);
//! - `"a" + 1` is an error: numbers are converted with `str()`;
//! - comparing values of unrelated types with `==` is an error, except with `null`;
//! - `range()` returns an array.

use crate::ast::BinOp;
use crate::error::ErrorKind;
use crate::meter::charge;
use crate::value::{Val, charge_items};

/// Built-in functions: name, minimum and maximum number of arguments. `print` and the
/// random functions are handled by the interpreter (they need its state).
pub const FUNCTIONS: &[(&str, usize, usize)] = &[
    ("print", 0, usize::MAX),
    ("prints", 0, usize::MAX),
    ("printt", 0, usize::MAX),
    ("str", 0, usize::MAX),
    ("int", 1, 1),
    ("float", 1, 1),
    ("bool", 1, 1),
    ("len", 1, 1),
    ("range", 1, 3),
    ("abs", 1, 1),
    ("sign", 1, 1),
    ("min", 2, usize::MAX),
    ("max", 2, usize::MAX),
    ("clamp", 3, 3),
    ("sqrt", 1, 1),
    ("pow", 2, 2),
    ("floor", 1, 1),
    ("ceil", 1, 1),
    ("round", 1, 1),
    ("posmod", 2, 2),
    ("lerp", 3, 3),
    ("randi", 0, 0),
    ("randf", 0, 0),
    ("randi_range", 2, 2),
    ("randf_range", 2, 2),
    ("randomize", 0, 0),
    ("Vector2", 0, 2),
    ("typeof", 1, 1),
];

/// Built-in constants.
pub const CONSTANTS: &[&str] = &["PI", "TAU", "INF", "NAN"];

/// The value of a built-in constant.
pub fn constant(name: &str) -> Option<Val> {
    Some(match name {
        "PI" => Val::Float(std::f64::consts::PI),
        "TAU" => Val::Float(std::f64::consts::TAU),
        "INF" => Val::Float(f64::INFINITY),
        "NAN" => Val::Float(f64::NAN),
        _ => return None,
    })
}

/// Largest array `range()` may build (larger ones are almost certainly mistakes).
pub const MAX_RANGE: i64 = 1_000_000;

type R = Result<Val, ErrorKind>;

fn bad(name: &str, v: &Val) -> ErrorKind {
    ErrorKind::BadArgument {
        name: name.to_string(),
        found: v.type_name().to_string(),
    }
}

/// Charges work or memory before it is spent (see [`crate::meter`]).
pub fn spend(units: usize) -> Result<(), ErrorKind> {
    if charge(units) {
        Ok(())
    } else {
        Err(ErrorKind::TooMuchMemory)
    }
}

fn num(name: &str, v: &Val) -> Result<f64, ErrorKind> {
    v.as_f64().ok_or_else(|| bad(name, v))
}

fn int_arg(name: &str, v: &Val) -> Result<i64, ErrorKind> {
    match v {
        Val::Int(n) => Ok(*n),
        Val::Float(f) => Ok(f.trunc() as i64),
        _ => Err(bad(name, v)),
    }
}

/// Calls a pure built-in function (not `print` nor the random ones).
pub fn call(name: &str, args: &[Val]) -> R {
    Ok(match (name, args) {
        ("str", _) => Val::Str(args.iter().map(Val::display).collect()),
        ("int", [v]) => match v {
            Val::Int(n) => Val::Int(*n),
            Val::Float(f) => Val::Int(f.trunc() as i64),
            Val::Bool(b) => Val::Int(i64::from(*b)),
            Val::Str(s) => Val::Int(string_to_int(s)),
            other => return Err(bad(name, other)),
        },
        ("float", [v]) => match v {
            Val::Int(n) => Val::Float(*n as f64),
            Val::Float(f) => Val::Float(*f),
            Val::Bool(b) => Val::Float(f64::from(u8::from(*b))),
            Val::Str(s) => Val::Float(s.trim().parse().unwrap_or(0.0)),
            other => return Err(bad(name, other)),
        },
        ("bool", [v]) => Val::Bool(v.truthy()),
        ("len", [v]) => match v {
            Val::Str(s) => Val::Int(s.chars().count() as i64),
            Val::Array(a) => Val::Int(a.borrow().len() as i64),
            Val::Dict(d) => Val::Int(d.borrow().len() as i64),
            other => return Err(bad(name, other)),
        },
        ("range", _) => {
            let ints: Vec<i64> = args
                .iter()
                .map(|a| int_arg(name, a))
                .collect::<Result<_, _>>()?;
            let (start, end, step) = match ints.as_slice() {
                [e] => (0, *e, 1),
                [s, e] => (*s, *e, 1),
                [s, e, st] => (*s, *e, *st),
                _ => return Err(bad(name, &Val::Null)),
            };
            if step == 0 {
                return Err(ErrorKind::Other("range(): step = 0".into()));
            }
            // In 128 bits: the ends may be anywhere in the 64-bit range.
            let (from, to, by) = (i128::from(start), i128::from(end), i128::from(step));
            let count = if by > 0 {
                (to - from + by - 1).max(0) / by
            } else {
                (from - to - by - 1).max(0) / -by
            };
            if count > i128::from(MAX_RANGE) {
                return Err(ErrorKind::TooManySteps);
            }
            let count = count as i64;
            Val::array((0..count).map(|i| Val::Int(start + i * step)).collect())
        }
        ("abs", [v]) => match v {
            Val::Int(n) => Val::Int(n.wrapping_abs()),
            Val::Float(f) => Val::Float(f.abs()),
            other => return Err(bad(name, other)),
        },
        ("sign", [v]) => match v {
            Val::Int(n) => Val::Int(n.signum()),
            Val::Float(f) => Val::Float(if *f == 0.0 { 0.0 } else { f.signum() }),
            other => return Err(bad(name, other)),
        },
        ("min" | "max", _) => {
            let mut best = args[0].clone();
            num(name, &best)?;
            for v in &args[1..] {
                let (a, b) = (num(name, &best)?, num(name, v)?);
                if (name == "min" && b < a) || (name == "max" && b > a) {
                    best = v.clone();
                }
            }
            // Mixed int/float arguments give a float, like Godot's variant min/max.
            if args.iter().any(|a| matches!(a, Val::Float(_))) {
                Val::Float(num(name, &best)?)
            } else {
                best
            }
        }
        ("clamp", [v, lo, hi]) => match (v, lo, hi) {
            (Val::Int(v), Val::Int(lo), Val::Int(hi)) => Val::Int((*v).max(*lo).min(*hi)),
            _ => Val::Float(num(name, v)?.max(num(name, lo)?).min(num(name, hi)?)),
        },
        ("sqrt", [v]) => Val::Float(num(name, v)?.sqrt()),
        ("pow", [a, b]) => Val::Float(num(name, a)?.powf(num(name, b)?)),
        ("floor", [v]) => match v {
            Val::Int(n) => Val::Int(*n),
            _ => Val::Float(num(name, v)?.floor()),
        },
        ("ceil", [v]) => match v {
            Val::Int(n) => Val::Int(*n),
            _ => Val::Float(num(name, v)?.ceil()),
        },
        ("round", [v]) => match v {
            Val::Int(n) => Val::Int(*n),
            _ => Val::Float(num(name, v)?.round()),
        },
        ("posmod", [a, b]) => {
            let (a, b) = (int_arg(name, a)?, int_arg(name, b)?);
            if b == 0 {
                return Err(ErrorKind::DivisionByZero);
            }
            Val::Int(a.wrapping_rem_euclid(b))
        }
        ("lerp", [a, b, t]) => {
            let (a, b, t) = (num(name, a)?, num(name, b)?, num(name, t)?);
            Val::Float(a + (b - a) * t)
        }
        ("Vector2", []) => Val::Vector2(0.0, 0.0),
        ("Vector2", [x, y]) => Val::Vector2(num(name, x)?, num(name, y)?),
        ("typeof", [v]) => Val::Int(match v {
            Val::Null => 0,
            Val::Bool(_) => 1,
            Val::Int(_) => 2,
            Val::Float(_) => 3,
            Val::Str(_) => 4,
            Val::Vector2(..) => 5,
            Val::Dict(_) => 27,
            Val::Array(_) => 28,
        }),
        _ => {
            return Err(ErrorKind::WrongArgCount {
                name: name.to_string(),
                min: 0,
                max: 0,
                given: args.len(),
            });
        }
    })
}

/// `"42abc".to_int()` is 42 in Godot: leading digits (and sign) only.
fn string_to_int(s: &str) -> i64 {
    let s = s.trim();
    let mut end = 0;
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')) {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    s[..end].parse().unwrap_or(0)
}

/// A binary operation (`and` / `or` are short-circuited by the interpreter, not here).
pub fn binary(op: BinOp, a: &Val, b: &Val) -> R {
    use Val::*;
    let invalid = || ErrorKind::InvalidOperands {
        op: op.symbol().to_string(),
        left: a.type_name().to_string(),
        right: b.type_name().to_string(),
    };
    Ok(match op {
        BinOp::Add => match (a, b) {
            (Int(x), Int(y)) => Int(x.wrapping_add(*y)),
            (Str(x), Str(y)) => {
                spend(x.len() + y.len())?;
                Str(format!("{x}{y}"))
            }
            (Array(x), Array(y)) => Val::array(
                x.borrow()
                    .iter()
                    .chain(y.borrow().iter())
                    .cloned()
                    .collect(),
            ),
            (Vector2(a, b), Vector2(c, d)) => Vector2(a + c, b + d),
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => Float(x + y),
                _ => return Err(invalid()),
            },
        },
        BinOp::Sub => match (a, b) {
            (Int(x), Int(y)) => Int(x.wrapping_sub(*y)),
            (Vector2(a, b), Vector2(c, d)) => Vector2(a - c, b - d),
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => Float(x - y),
                _ => return Err(invalid()),
            },
        },
        BinOp::Mul => match (a, b) {
            (Int(x), Int(y)) => Int(x.wrapping_mul(*y)),
            (Vector2(x, y), n) | (n, Vector2(x, y)) if n.is_number() => {
                let k = n.as_f64().unwrap_or(0.0);
                Vector2(x * k, y * k)
            }
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => Float(x * y),
                _ => return Err(invalid()),
            },
        },
        BinOp::Div => match (a, b) {
            (Int(_), Int(0)) => return Err(ErrorKind::DivisionByZero),
            (Int(x), Int(y)) => Int(x.wrapping_div(*y)),
            (Vector2(x, y), n) if n.is_number() => {
                let k = n.as_f64().unwrap_or(1.0);
                Vector2(x / k, y / k)
            }
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => Float(x / y),
                _ => return Err(invalid()),
            },
        },
        BinOp::Mod => match (a, b) {
            (Int(_), Int(0)) => return Err(ErrorKind::DivisionByZero),
            (Int(x), Int(y)) => Int(x.wrapping_rem(*y)),
            (Str(fmt), v) => Str(format_string(fmt, v)?),
            _ => return Err(invalid()),
        },
        BinOp::Pow => match (a, b) {
            (Int(x), Int(y)) if *y >= 0 => Int(x.wrapping_pow((*y).min(u32::MAX as i64) as u32)),
            _ => match (a.as_f64(), b.as_f64()) {
                (Some(x), Some(y)) => Float(x.powf(y)),
                _ => return Err(invalid()),
            },
        },
        BinOp::Eq | BinOp::Ne => {
            let eq = a.equals(b).ok_or_else(invalid)?;
            Bool(if op == BinOp::Eq { eq } else { !eq })
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let ord = match (a, b) {
                (Str(x), Str(y)) => x.cmp(y),
                _ => match (a.as_f64(), b.as_f64()) {
                    (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                    _ => return Err(invalid()),
                },
            };
            Bool(match op {
                BinOp::Lt => ord.is_lt(),
                BinOp::Le => ord.is_le(),
                BinOp::Gt => ord.is_gt(),
                _ => ord.is_ge(),
            })
        }
        BinOp::In | BinOp::NotIn => {
            spend(size_of(b))?;
            let found = match b {
                Array(items) => items.borrow().iter().any(|x| x.equals(a).unwrap_or(false)),
                Dict(entries) => entries.borrow().iter().any(|(k, _)| k.same_key(a)),
                Str(s) => match a {
                    Str(sub) => s.contains(sub.as_str()),
                    _ => return Err(invalid()),
                },
                _ => return Err(invalid()),
            };
            Bool(if op == BinOp::In { found } else { !found })
        }
        BinOp::And | BinOp::Or => {
            let (x, y) = (a.truthy(), b.truthy());
            Bool(if op == BinOp::And { x && y } else { x || y })
        }
    })
}

/// Elements of a container, or bytes of a string: what searching it costs.
pub fn size_of(v: &Val) -> usize {
    match v {
        Val::Array(a) => a.borrow().len(),
        Val::Dict(d) => d.borrow().len(),
        other => other.text_len(),
    }
}

/// Most decimals `%.nf` writes.
const MAX_PRECISION: usize = 50;

/// `"Score: %d" % value` and `"%s and %s" % [a, b]`.
fn format_string(fmt: &str, values: &Val) -> Result<String, ErrorKind> {
    spend(fmt.len())?;
    let args: Vec<Val> = match values {
        Val::Array(a) => {
            charge_items(a.borrow().iter());
            a.borrow().clone()
        }
        other => vec![other.clone()],
    };
    let mut args = args.into_iter();
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        // Optional precision: %.2f
        let mut precision = None;
        if chars.peek() == Some(&'.') {
            chars.next();
            let mut digits = String::new();
            while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                digits.push(*d);
                chars.next();
            }
            precision = digits.parse::<usize>().ok();
        }
        let spec = chars.next();
        let mut next = || {
            args.next()
                .ok_or_else(|| ErrorKind::Other("not enough arguments for format string".into()))
        };
        match spec {
            Some('%') => out.push('%'),
            Some('s') => out.push_str(&next()?.display()),
            Some('d') => {
                let v = next()?;
                out.push_str(&int_arg("%d", &v)?.to_string());
            }
            Some('f') => {
                let v = next()?;
                out.push_str(&format!(
                    "{:.*}",
                    precision.unwrap_or(6).min(MAX_PRECISION),
                    num("%f", &v)?
                ));
            }
            _ => return Err(ErrorKind::Other("unsupported format in string".into())),
        }
    }
    Ok(out)
}

/// Calls a method on a value. Methods that change the value (e.g. `append`) change
/// arrays and dictionaries in place, since they are shared.
pub fn method(object: &Val, name: &str, args: &[Val]) -> R {
    let unknown = || ErrorKind::UnknownMethod {
        name: name.to_string(),
        ty: object.type_name().to_string(),
    };
    let argc = |min: usize, max: usize| -> Result<(), ErrorKind> {
        if args.len() < min || args.len() > max {
            Err(ErrorKind::WrongArgCount {
                name: name.to_string(),
                min,
                max,
                given: args.len(),
            })
        } else {
            Ok(())
        }
    };
    // Most methods walk their object once; those that build more charge it below.
    spend(size_of(object))?;
    charge_items(args.iter());
    match object {
        Val::Str(s) => string_method(s, name, args, argc).map_err(|e| match e {
            ErrorKind::Other(m) if m == "?" => unknown(),
            other => other,
        }),
        Val::Array(items) => {
            let str_arg = |i: usize| args.get(i).cloned().unwrap_or(Val::Null);
            Ok(match name {
                "size" => {
                    argc(0, 0)?;
                    Val::Int(items.borrow().len() as i64)
                }
                "is_empty" => {
                    argc(0, 0)?;
                    Val::Bool(items.borrow().is_empty())
                }
                "append" | "push_back" => {
                    argc(1, 1)?;
                    items.borrow_mut().push(str_arg(0));
                    Val::Null
                }
                "push_front" => {
                    argc(1, 1)?;
                    items.borrow_mut().insert(0, str_arg(0));
                    Val::Null
                }
                "append_array" => {
                    argc(1, 1)?;
                    let Val::Array(other) = &args[0] else {
                        return Err(bad(name, &args[0]));
                    };
                    charge_items(other.borrow().iter());
                    let other = other.borrow().clone();
                    items.borrow_mut().extend(other);
                    Val::Null
                }
                "pop_back" => {
                    argc(0, 0)?;
                    items.borrow_mut().pop().unwrap_or(Val::Null)
                }
                "pop_front" => {
                    argc(0, 0)?;
                    let mut v = items.borrow_mut();
                    if v.is_empty() { Val::Null } else { v.remove(0) }
                }
                "front" | "back" => {
                    argc(0, 0)?;
                    let v = items.borrow();
                    let item = if name == "front" { v.first() } else { v.last() };
                    item.cloned()
                        .ok_or(ErrorKind::IndexOutOfBounds { index: 0, size: 0 })?
                }
                "has" => {
                    argc(1, 1)?;
                    Val::Bool(
                        items
                            .borrow()
                            .iter()
                            .any(|x| x.equals(&args[0]).unwrap_or(false)),
                    )
                }
                "find" => {
                    argc(1, 1)?;
                    Val::Int(
                        items
                            .borrow()
                            .iter()
                            .position(|x| x.equals(&args[0]).unwrap_or(false))
                            .map_or(-1, |i| i as i64),
                    )
                }
                "count" => {
                    argc(1, 1)?;
                    Val::Int(
                        items
                            .borrow()
                            .iter()
                            .filter(|x| x.equals(&args[0]).unwrap_or(false))
                            .count() as i64,
                    )
                }
                "erase" => {
                    argc(1, 1)?;
                    // Two borrows: the array may contain itself.
                    let found = items
                        .borrow()
                        .iter()
                        .position(|x| x.equals(&args[0]).unwrap_or(false));
                    if let Some(i) = found {
                        items.borrow_mut().remove(i);
                    }
                    Val::Null
                }
                "remove_at" => {
                    argc(1, 1)?;
                    let mut v = items.borrow_mut();
                    let i = index_of(int_arg(name, &args[0])?, v.len())?;
                    v.remove(i);
                    Val::Null
                }
                "insert" => {
                    argc(2, 2)?;
                    let mut v = items.borrow_mut();
                    let pos = int_arg(name, &args[0])?;
                    let len = v.len();
                    let i = if pos == len as i64 {
                        len
                    } else {
                        index_of(pos, len)?
                    };
                    v.insert(i, args[1].clone());
                    Val::Null
                }
                "clear" => {
                    argc(0, 0)?;
                    items.borrow_mut().clear();
                    Val::Null
                }
                "reverse" => {
                    argc(0, 0)?;
                    items.borrow_mut().reverse();
                    Val::Null
                }
                "sort" => {
                    argc(0, 0)?;
                    spend(16 * items.borrow().len())?;
                    let mut v = items.borrow_mut();
                    let mut error = None;
                    v.sort_by(|a, b| match binary(BinOp::Lt, a, b) {
                        Ok(Val::Bool(true)) => std::cmp::Ordering::Less,
                        Ok(_) => match binary(BinOp::Lt, b, a) {
                            Ok(Val::Bool(true)) => std::cmp::Ordering::Greater,
                            _ => std::cmp::Ordering::Equal,
                        },
                        Err(e) => {
                            error.get_or_insert(e);
                            std::cmp::Ordering::Equal
                        }
                    });
                    if let Some(e) = error {
                        return Err(e);
                    }
                    Val::Null
                }
                "max" | "min" => {
                    argc(0, 0)?;
                    let v = items.borrow();
                    if v.is_empty() {
                        Val::Null
                    } else {
                        call(name, &[v.clone(), vec![v[0].clone()]].concat())?
                    }
                }
                "duplicate" => {
                    argc(0, 1)?;
                    if args.first().is_some_and(Val::truthy) {
                        object.deep_copy()
                    } else {
                        Val::array(items.borrow().clone())
                    }
                }
                "slice" => {
                    argc(1, 2)?;
                    let v = items.borrow();
                    let len = v.len() as i64;
                    let clamp = |i: i64| -> usize {
                        (if i < 0 { len + i } else { i }).clamp(0, len) as usize
                    };
                    let begin = clamp(int_arg(name, &args[0])?);
                    let end = match args.get(1) {
                        Some(e) => clamp(int_arg(name, e)?),
                        None => len as usize,
                    };
                    Val::array(v[begin..end.max(begin)].to_vec())
                }
                _ => return Err(unknown()),
            })
        }
        Val::Dict(entries) => Ok(match name {
            "size" => {
                argc(0, 0)?;
                Val::Int(entries.borrow().len() as i64)
            }
            "is_empty" => {
                argc(0, 0)?;
                Val::Bool(entries.borrow().is_empty())
            }
            "has" => {
                argc(1, 1)?;
                Val::Bool(entries.borrow().iter().any(|(k, _)| k.same_key(&args[0])))
            }
            "keys" => {
                argc(0, 0)?;
                Val::array(entries.borrow().iter().map(|(k, _)| k.clone()).collect())
            }
            "values" => {
                argc(0, 0)?;
                Val::array(entries.borrow().iter().map(|(_, v)| v.clone()).collect())
            }
            "get" => {
                argc(1, 2)?;
                entries
                    .borrow()
                    .iter()
                    .find(|(k, _)| k.same_key(&args[0]))
                    .map(|(_, v)| v.clone())
                    .unwrap_or_else(|| args.get(1).cloned().unwrap_or(Val::Null))
            }
            "erase" => {
                argc(1, 1)?;
                let found = entries
                    .borrow()
                    .iter()
                    .position(|(k, _)| k.same_key(&args[0]));
                if let Some(i) = found {
                    entries.borrow_mut().remove(i);
                }
                Val::Bool(found.is_some())
            }
            "clear" => {
                argc(0, 0)?;
                entries.borrow_mut().clear();
                Val::Null
            }
            "duplicate" => {
                argc(0, 1)?;
                if args.first().is_some_and(Val::truthy) {
                    object.deep_copy()
                } else {
                    Val::dict(entries.borrow().clone())
                }
            }
            _ => return Err(unknown()),
        }),
        Val::Vector2(x, y) => Ok(match name {
            "length" => {
                argc(0, 0)?;
                Val::Float((x * x + y * y).sqrt())
            }
            "normalized" => {
                argc(0, 0)?;
                let l = (x * x + y * y).sqrt();
                if l == 0.0 {
                    Val::Vector2(0.0, 0.0)
                } else {
                    Val::Vector2(x / l, y / l)
                }
            }
            "distance_to" => {
                argc(1, 1)?;
                let Val::Vector2(a, b) = args[0] else {
                    return Err(bad(name, &args[0]));
                };
                Val::Float(((a - x).powi(2) + (b - y).powi(2)).sqrt())
            }
            _ => return Err(unknown()),
        }),
        _ => Err(unknown()),
    }
}

fn index_of(i: i64, len: usize) -> Result<usize, ErrorKind> {
    let real = if i < 0 { len as i64 + i } else { i };
    if real < 0 || real >= len as i64 {
        Err(ErrorKind::IndexOutOfBounds {
            index: i,
            size: len,
        })
    } else {
        Ok(real as usize)
    }
}

/// Resolves an index (negative counts from the end) or reports it out of bounds.
pub fn resolve_index(i: i64, len: usize) -> Result<usize, ErrorKind> {
    index_of(i, len)
}

fn string_method(
    s: &str,
    name: &str,
    args: &[Val],
    argc: impl Fn(usize, usize) -> Result<(), ErrorKind>,
) -> R {
    let str_arg = |i: usize| -> Result<String, ErrorKind> {
        match args.get(i) {
            Some(Val::Str(t)) => Ok(t.clone()),
            Some(other) => Err(bad(name, other)),
            None => Err(bad(name, &Val::Null)),
        }
    };
    spend(4 * s.len())?;
    let chars: Vec<char> = s.chars().collect();
    Ok(match name {
        "length" => {
            argc(0, 0)?;
            Val::Int(chars.len() as i64)
        }
        "is_empty" => {
            argc(0, 0)?;
            Val::Bool(s.is_empty())
        }
        "to_upper" => {
            argc(0, 0)?;
            Val::Str(s.to_uppercase())
        }
        "to_lower" => {
            argc(0, 0)?;
            Val::Str(s.to_lowercase())
        }
        "capitalize" => {
            argc(0, 0)?;
            let mut out = String::new();
            for (i, word) in s.split(['_', ' ']).filter(|w| !w.is_empty()).enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                let mut cs = word.chars();
                if let Some(first) = cs.next() {
                    out.extend(first.to_uppercase());
                    out.push_str(&cs.as_str().to_lowercase());
                }
            }
            Val::Str(out)
        }
        "begins_with" => {
            argc(1, 1)?;
            Val::Bool(s.starts_with(&str_arg(0)?))
        }
        "ends_with" => {
            argc(1, 1)?;
            Val::Bool(s.ends_with(&str_arg(0)?))
        }
        "contains" => {
            argc(1, 1)?;
            Val::Bool(s.contains(&str_arg(0)?))
        }
        "find" => {
            argc(1, 1)?;
            let needle = str_arg(0)?;
            Val::Int(
                s.find(&needle)
                    .map_or(-1, |b| s[..b].chars().count() as i64),
            )
        }
        "count" => {
            argc(1, 1)?;
            let needle = str_arg(0)?;
            Val::Int(if needle.is_empty() {
                0
            } else {
                s.matches(&needle).count() as i64
            })
        }
        "substr" => {
            argc(1, 2)?;
            let from = int_arg(name, &args[0])?.clamp(0, chars.len() as i64) as usize;
            let len = match args.get(1) {
                Some(v) => int_arg(name, v)?,
                None => -1,
            };
            let end = if len < 0 {
                chars.len()
            } else {
                (from + len as usize).min(chars.len())
            };
            Val::Str(chars[from..end].iter().collect())
        }
        "left" | "right" => {
            argc(1, 1)?;
            let n = int_arg(name, &args[0])?;
            let len = chars.len() as i64;
            let n = if n < 0 { (len + n).max(0) } else { n.min(len) } as usize;
            Val::Str(if name == "left" {
                chars[..n].iter().collect()
            } else {
                chars[chars.len() - n..].iter().collect()
            })
        }
        "replace" => {
            argc(2, 2)?;
            let (from, to) = (str_arg(0)?, str_arg(1)?);
            spend(
                s.len()
                    .saturating_add(s.matches(&from).count().saturating_mul(to.len())),
            )?;
            Val::Str(s.replace(&from, &to))
        }
        "split" => {
            argc(0, 1)?;
            let sep = if args.is_empty() {
                ",".to_string()
            } else {
                str_arg(0)?
            };
            Val::array(if sep.is_empty() {
                chars.iter().map(|c| Val::Str(c.to_string())).collect()
            } else {
                s.split(sep.as_str())
                    .map(|p| Val::Str(p.to_string()))
                    .collect()
            })
        }
        "join" => {
            argc(1, 1)?;
            let Val::Array(items) = &args[0] else {
                return Err(bad(name, &args[0]));
            };
            spend(s.len().saturating_mul(items.borrow().len()))?;
            let parts: Vec<String> = items.borrow().iter().map(Val::display).collect();
            Val::Str(parts.join(s))
        }
        "strip_edges" => {
            argc(0, 2)?;
            Val::Str(s.trim().to_string())
        }
        "repeat" => {
            argc(1, 1)?;
            let times = int_arg(name, &args[0])?.clamp(0, 10_000) as usize;
            spend(s.len().saturating_mul(times))?;
            Val::Str(s.repeat(times))
        }
        "to_int" => {
            argc(0, 0)?;
            Val::Int(string_to_int(s))
        }
        "to_float" => {
            argc(0, 0)?;
            Val::Float(s.trim().parse().unwrap_or(0.0))
        }
        "is_valid_int" => {
            argc(0, 0)?;
            Val::Bool(s.trim().parse::<i64>().is_ok())
        }
        _ => return Err(ErrorKind::Other("?".into())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> Val {
        Val::Str(v.into())
    }

    #[test]
    fn arithmetic_follows_godot() {
        assert_eq!(
            binary(BinOp::Div, &Val::Int(7), &Val::Int(2))
                .expect("ok")
                .display(),
            "3"
        );
        assert_eq!(
            binary(BinOp::Div, &Val::Int(-7), &Val::Int(2))
                .expect("ok")
                .display(),
            "-3"
        );
        assert_eq!(
            binary(BinOp::Div, &Val::Int(7), &Val::Float(2.0))
                .expect("ok")
                .display(),
            "3.5"
        );
        assert_eq!(
            binary(BinOp::Mod, &Val::Int(-7), &Val::Int(3))
                .expect("ok")
                .display(),
            "-1"
        );
        assert_eq!(
            binary(BinOp::Pow, &Val::Int(2), &Val::Int(10))
                .expect("ok")
                .display(),
            "1024"
        );
        assert!(matches!(
            binary(BinOp::Div, &Val::Int(1), &Val::Int(0)),
            Err(ErrorKind::DivisionByZero)
        ));
        assert!(matches!(
            binary(BinOp::Add, &s("a"), &Val::Int(1)),
            Err(ErrorKind::InvalidOperands { .. })
        ));
        assert!(binary(BinOp::Eq, &Val::Int(1), &s("1")).is_err());
        assert_eq!(
            binary(BinOp::Eq, &Val::Null, &s("1"))
                .expect("ok")
                .display(),
            "false"
        );
    }

    #[test]
    fn formatting_and_functions() {
        assert_eq!(
            binary(
                BinOp::Mod,
                &s("%s a %d pts (%.1f)"),
                &Val::array(vec![s("Léa"), Val::Int(3), Val::Float(2.25)])
            )
            .expect("ok")
            .display(),
            "Léa a 3 pts (2.2)"
        );
        assert_eq!(
            call("range", &[Val::Int(1), Val::Int(10), Val::Int(3)])
                .expect("ok")
                .display(),
            "[1, 4, 7]"
        );
        assert_eq!(
            call("range", &[Val::Int(3), Val::Int(0), Val::Int(-1)])
                .expect("ok")
                .display(),
            "[3, 2, 1]"
        );
        assert_eq!(
            call("str", &[s("x"), Val::Int(1), Val::Float(2.0)])
                .expect("ok")
                .display(),
            "x12.0"
        );
        assert_eq!(call("int", &[s("42abc")]).expect("ok").display(), "42");
        assert_eq!(
            call("max", &[Val::Int(1), Val::Int(5), Val::Int(3)])
                .expect("ok")
                .display(),
            "5"
        );
        assert_eq!(
            call("max", &[Val::Int(1), Val::Float(0.5)])
                .expect("ok")
                .display(),
            "1.0"
        );
    }

    #[test]
    fn methods() {
        let a = Val::array(vec![Val::Int(3), Val::Int(1), Val::Int(2)]);
        method(&a, "append", &[Val::Int(0)]).expect("ok");
        method(&a, "sort", &[]).expect("ok");
        assert_eq!(a.display(), "[0, 1, 2, 3]");
        assert_eq!(method(&a, "max", &[]).expect("ok").display(), "3");
        assert_eq!(
            method(&a, "slice", &[Val::Int(1), Val::Int(-1)])
                .expect("ok")
                .display(),
            "[1, 2]"
        );
        assert_eq!(
            method(&s("a,b"), "split", &[s(",")]).expect("ok").display(),
            "[\"a\", \"b\"]"
        );
        assert_eq!(
            method(&s("épée"), "to_upper", &[]).expect("ok").display(),
            "ÉPÉE"
        );
        assert_eq!(
            method(&s(", "), "join", std::slice::from_ref(&a))
                .expect("ok")
                .display(),
            "0, 1, 2, 3"
        );
        assert!(matches!(
            method(&s("x"), "nope", &[]),
            Err(ErrorKind::UnknownMethod { .. })
        ));
        let d = Val::dict(vec![(s("hp"), Val::Int(3))]);
        assert_eq!(
            method(&d, "get", &[s("mp"), Val::Int(0)])
                .expect("ok")
                .display(),
            "0"
        );
        assert_eq!(method(&d, "keys", &[]).expect("ok").display(), "[\"hp\"]");
    }
}
