//! Runtime values, and how Godot 4 prints them.
//!
//! As in GDScript, arrays and dictionaries are shared by reference (`var b = a` gives two
//! names for the same array); the other values are copied.

use crate::meter;
use std::cell::RefCell;
use std::rc::Rc;

/// A value.
#[derive(Debug, Clone)]
pub enum Val {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// 64-bit integer.
    Int(i64),
    /// 64-bit float.
    Float(f64),
    /// String.
    Str(String),
    /// Array (shared).
    Array(Rc<RefCell<Vec<Val>>>),
    /// Dictionary (shared), keys in insertion order.
    Dict(Rc<RefCell<Vec<(Val, Val)>>>),
    /// 2D vector.
    Vector2(f64, f64),
}

/// Charges the memory of copied values (see [`crate::meter`]).
pub fn charge_items<'a>(items: impl Iterator<Item = &'a Val>) {
    let size: usize = items.map(|v| 32 + v.text_len()).sum();
    // Passing the limit is noticed by the interpreter after the operation.
    let _ = meter::charge(size + 64);
}

impl Val {
    /// Bytes of a string value, 0 for the others.
    pub fn text_len(&self) -> usize {
        match self {
            Val::Str(s) => s.len(),
            _ => 0,
        }
    }

    /// A new array value.
    pub fn array(items: Vec<Val>) -> Val {
        charge_items(items.iter());
        let a = Rc::new(RefCell::new(items));
        meter::register_array(&a);
        Val::Array(a)
    }

    /// A new dictionary value.
    pub fn dict(entries: Vec<(Val, Val)>) -> Val {
        charge_items(entries.iter().flat_map(|(k, v)| [k, v]));
        let d = Rc::new(RefCell::new(entries));
        meter::register_dict(&d);
        Val::Dict(d)
    }

    /// The type name, as Godot writes it.
    pub fn type_name(&self) -> &'static str {
        match self {
            Val::Null => "null",
            Val::Bool(_) => "bool",
            Val::Int(_) => "int",
            Val::Float(_) => "float",
            Val::Str(_) => "String",
            Val::Array(_) => "Array",
            Val::Dict(_) => "Dictionary",
            Val::Vector2(..) => "Vector2",
        }
    }

    /// The text `print` and `str` give.
    pub fn display(&self) -> String {
        let text = meter::nested(|| self.display_inner()).unwrap_or_else(|| "…".into());
        if meter::charge(text.len()) {
            text
        } else {
            "…".into()
        }
    }

    fn display_inner(&self) -> String {
        match self {
            Val::Null => "<null>".into(),
            Val::Bool(b) => b.to_string(),
            Val::Int(n) => n.to_string(),
            Val::Float(f) => format_float(*f),
            Val::Str(s) => s.clone(),
            Val::Array(items) => {
                let inner: Vec<String> = items
                    .borrow()
                    .iter()
                    .take_while(|_| !meter::exceeded())
                    .map(Val::repr)
                    .collect();
                format!("[{}]", inner.join(", "))
            }
            Val::Dict(entries) => {
                let inner: Vec<String> = entries
                    .borrow()
                    .iter()
                    .take_while(|_| !meter::exceeded())
                    .map(|(k, v)| format!("{}: {}", k.repr(), v.repr()))
                    .collect();
                format!("{{ {} }}", inner.join(", "))
            }
            Val::Vector2(x, y) => format!("({}, {})", format_component(*x), format_component(*y)),
        }
    }

    /// The text inside a printed array or dictionary: strings are quoted.
    pub fn repr(&self) -> String {
        match self {
            Val::Str(s) => format!("\"{s}\""),
            other => other.display(),
        }
    }

    /// Truth value in a condition (`if`, `while`, `and`…).
    pub fn truthy(&self) -> bool {
        match self {
            Val::Null => false,
            Val::Bool(b) => *b,
            Val::Int(n) => *n != 0,
            Val::Float(f) => *f != 0.0,
            Val::Str(s) => !s.is_empty(),
            Val::Array(a) => !a.borrow().is_empty(),
            Val::Dict(d) => !d.borrow().is_empty(),
            Val::Vector2(x, y) => *x != 0.0 || *y != 0.0,
        }
    }

    /// The value as a float, for numbers.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Val::Int(n) => Some(*n as f64),
            Val::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// Whether the value is a number.
    pub fn is_number(&self) -> bool {
        matches!(self, Val::Int(_) | Val::Float(_))
    }

    /// Equality as `==` sees it (numbers compare by value, containers deeply). `None` when
    /// the types cannot be compared (Godot reports an error).
    pub fn equals(&self, other: &Val) -> Option<bool> {
        meter::nested(|| self.equals_inner(other)).unwrap_or(Some(false))
    }

    fn equals_inner(&self, other: &Val) -> Option<bool> {
        Some(match (self, other) {
            (Val::Null, Val::Null) => true,
            (Val::Null, _) | (_, Val::Null) => false,
            (Val::Bool(a), Val::Bool(b)) => a == b,
            (Val::Str(a), Val::Str(b)) => a == b,
            (Val::Vector2(a, b), Val::Vector2(c, d)) => a == c && b == d,
            (Val::Array(a), Val::Array(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                a.len() == b.len()
                    && a.iter()
                        .zip(b.iter())
                        .all(|(x, y)| x.equals(y).unwrap_or(false))
            }
            (Val::Dict(a), Val::Dict(b)) => {
                let (a, b) = (a.borrow(), b.borrow());
                a.len() == b.len()
                    && a.iter().all(|(k, v)| {
                        b.iter()
                            .any(|(k2, v2)| k.same_key(k2) && v.equals(v2).unwrap_or(false))
                    })
            }
            _ => match (self.as_f64(), other.as_f64()) {
                (Some(a), Some(b)) => a == b,
                _ => return None,
            },
        })
    }

    /// Whether two dictionary keys are the same key (same type and value).
    pub fn same_key(&self, other: &Val) -> bool {
        self.type_name() == other.type_name() && self.equals(other).unwrap_or(false)
    }

    /// A deep copy (for `duplicate()`).
    pub fn deep_copy(&self) -> Val {
        meter::nested(|| self.deep_copy_inner()).unwrap_or(Val::Null)
    }

    fn deep_copy_inner(&self) -> Val {
        match self {
            Val::Array(a) => Val::array(a.borrow().iter().map(Val::deep_copy).collect()),
            Val::Dict(d) => Val::dict(
                d.borrow()
                    .iter()
                    .map(|(k, v)| (k.deep_copy(), v.deep_copy()))
                    .collect(),
            ),
            other => other.clone(),
        }
    }
}

/// A float as Godot 4 prints it: `2.0`, `3.5`, `0.3` (at most 14 significant digits).
pub fn format_float(f: f64) -> String {
    if f.is_infinite() {
        return if f > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if f.is_nan() {
        return "nan".into();
    }
    if f.fract() == 0.0 && f.abs() < 1e15 {
        return format!("{f:.1}");
    }
    let digits = 14 - (f.abs().log10().floor() as i32 + 1);
    let s = format!("{:.*}", digits.clamp(0, 14) as usize, f);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

/// A vector component: Godot prints `Vector2(1, 2)` as `(1, 2)` and `Vector2(1.5, 2)` as
/// `(1.5, 2)`.
fn format_component(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        format!("{f:.0}")
    } else {
        format_float(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printing_follows_godot() {
        assert_eq!(Val::Float(2.0).display(), "2.0");
        assert_eq!(Val::Float(0.1 + 0.2).display(), "0.3");
        assert_eq!(Val::Float(1.0 / 3.0).display(), "0.33333333333333");
        let a = Val::array(vec![Val::Int(1), Val::Str("a".into()), Val::Null]);
        assert_eq!(a.display(), "[1, \"a\", <null>]");
        let d = Val::dict(vec![(Val::Str("hp".into()), Val::Int(3))]);
        assert_eq!(d.display(), "{ \"hp\": 3 }");
        assert_eq!(Val::Vector2(1.0, 2.5).display(), "(1, 2.5)");
    }

    #[test]
    fn equality() {
        assert_eq!(Val::Int(2).equals(&Val::Float(2.0)), Some(true));
        assert_eq!(Val::Int(2).equals(&Val::Str("2".into())), None);
        assert_eq!(Val::Null.equals(&Val::Int(0)), Some(false));
        let a = Val::array(vec![Val::Int(1)]);
        assert_eq!(a.equals(&Val::array(vec![Val::Float(1.0)])), Some(true));
        assert!(!Val::Int(1).same_key(&Val::Float(1.0)));
    }

    #[test]
    fn arrays_are_shared() {
        let a = Val::array(vec![]);
        let b = a.clone();
        if let Val::Array(items) = &b {
            items.borrow_mut().push(Val::Int(1));
        }
        assert_eq!(a.display(), "[1]");
        let c = a.deep_copy();
        if let Val::Array(items) = &c {
            items.borrow_mut().push(Val::Int(2));
        }
        assert_eq!(a.display(), "[1]");
    }
}
