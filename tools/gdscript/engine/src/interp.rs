//! The tree-walking interpreter.
//!
//! A run initializes the member variables in order, then calls `_ready()` if the script
//! has one (as Godot does when the node enters the scene). Safety limits keep a student's
//! mistake from freezing the page: a step budget (each statement, loop turn and call is a
//! step), a recursion limit and a cap on printed lines.

use crate::analyze::HostFn;
use crate::ast::*;
use crate::builtins;
use crate::error::{Diagnostic, ErrorKind};
use crate::lexer::Span;
use crate::meter;
use crate::value::{Val, charge_items};
use std::collections::HashMap;

/// Functions an exercise provides to the program (e.g. the turtle).
pub trait Host {
    /// Names and argument counts of the functions, for the analyzer.
    fn functions(&self) -> &'static [HostFn];
    /// Calls `name` with `args`. An `Err` is shown to the student as a runtime error.
    fn call(&mut self, name: &str, args: &[Val]) -> Result<Val, ErrorKind>;
}

/// A host without functions.
#[derive(Debug, Default)]
pub struct NoHost;

impl Host for NoHost {
    fn functions(&self) -> &'static [HostFn] {
        &[]
    }
    fn call(&mut self, name: &str, _args: &[Val]) -> Result<Val, ErrorKind> {
        Err(ErrorKind::UnknownFunction {
            name: name.to_string(),
            suggestion: None,
        })
    }
}

/// Default step budget: enough for any exercise, small enough to stop an endless loop in
/// a fraction of a second.
pub const DEFAULT_BUDGET: u64 = 300_000;
/// Deepest allowed call nesting.
pub const MAX_DEPTH: u32 = 200;
/// Most printed lines kept.
pub const MAX_OUTPUT: usize = 500;
/// Longest printed line kept, in characters.
pub const MAX_LINE: usize = 5_000;
/// Deepest nesting of expressions being evaluated, over all calls in progress. With the
/// parser's limits, this bounds the stack a program can use.
const MAX_EVAL: u32 = 4_000;

/// Shortens a text the program made to at most [`MAX_LINE`] characters.
pub fn shorten(text: String) -> String {
    match text.char_indices().nth(MAX_LINE) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text,
    }
}

#[derive(Debug, Clone)]
struct Slot {
    val: Val,
    ty: Option<TypeHint>,
}

enum Flow {
    Normal,
    Break,
    Continue,
    Return(Val),
}

type R<T> = Result<T, Diagnostic>;

/// Runs one script.
pub struct Machine<'a> {
    script: &'a Script,
    host: &'a mut dyn Host,
    members: HashMap<String, Slot>,
    /// Lines printed so far.
    pub output: Vec<String>,
    steps: u64,
    budget: u64,
    depth: u32,
    evaluating: u32,
    rng: u64,
}

fn err<T>(kind: ErrorKind, span: Span) -> R<T> {
    Err(Diagnostic::new(kind, span))
}

/// Converts `v` for a variable of type `ty`, as Godot does on assignment (an `int`
/// variable receiving `2.7` stores `2`; a `float` receiving `2` stores `2.0`).
pub fn coerce(ty: &TypeHint, v: Val) -> Result<Val, ErrorKind> {
    let mismatch = |v: &Val| ErrorKind::TypeMismatch {
        expected: type_name(ty),
        found: v.type_name().to_string(),
    };
    Ok(match (ty, v) {
        (TypeHint::Any(_), v) => v,
        (TypeHint::Void, v) => v,
        (TypeHint::Int, Val::Int(n)) => Val::Int(n),
        (TypeHint::Int, Val::Float(f)) => Val::Int(f.trunc() as i64),
        (TypeHint::Float, Val::Float(f)) => Val::Float(f),
        (TypeHint::Float, Val::Int(n)) => Val::Float(n as f64),
        (TypeHint::Bool, v @ Val::Bool(_)) => v,
        (TypeHint::String, v @ Val::Str(_)) => v,
        (TypeHint::Array, v @ Val::Array(_)) => v,
        (TypeHint::Dictionary, v @ Val::Dict(_)) => v,
        (TypeHint::Vector2, v @ Val::Vector2(..)) => v,
        (_, v) => return Err(mismatch(&v)),
    })
}

fn type_name(ty: &TypeHint) -> String {
    match ty {
        TypeHint::Int => "int".into(),
        TypeHint::Float => "float".into(),
        TypeHint::Bool => "bool".into(),
        TypeHint::String => "String".into(),
        TypeHint::Array => "Array".into(),
        TypeHint::Dictionary => "Dictionary".into(),
        TypeHint::Vector2 => "Vector2".into(),
        TypeHint::Void => "void".into(),
        TypeHint::Any(n) => n.clone(),
    }
}

/// The type a `:=` declaration takes from its value.
fn inferred(v: &Val) -> Option<TypeHint> {
    Some(match v {
        Val::Int(_) => TypeHint::Int,
        Val::Float(_) => TypeHint::Float,
        Val::Bool(_) => TypeHint::Bool,
        Val::Str(_) => TypeHint::String,
        Val::Array(_) => TypeHint::Array,
        Val::Dict(_) => TypeHint::Dictionary,
        Val::Vector2(..) => TypeHint::Vector2,
        Val::Null => return None,
    })
}

/// Local variables of one function call: a stack of block scopes.
struct Frame {
    scopes: Vec<HashMap<String, Slot>>,
}

impl Frame {
    fn get(&self, name: &str) -> Option<&Slot> {
        self.scopes.iter().rev().find_map(|s| s.get(name))
    }
    fn get_mut(&mut self, name: &str) -> Option<&mut Slot> {
        self.scopes.iter_mut().rev().find_map(|s| s.get_mut(name))
    }
    fn declare(&mut self, name: &str, slot: Slot) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), slot);
        }
    }
}

impl<'a> Machine<'a> {
    /// A machine for `script` (already analyzed) with the given host and step budget.
    pub fn new(script: &'a Script, host: &'a mut dyn Host, budget: u64) -> Self {
        meter::reset();
        Self {
            script,
            host,
            members: HashMap::new(),
            output: Vec::new(),
            steps: 0,
            budget,
            depth: 0,
            evaluating: 0,
            rng: 0x2545_F491_4F6C_DD1D,
        }
    }

    /// Steps used so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    fn step(&mut self, span: Span) -> R<()> {
        self.steps += 1;
        if self.steps > self.budget {
            return err(ErrorKind::TooManySteps, span);
        }
        if meter::exceeded() {
            return err(ErrorKind::TooMuchMemory, span);
        }
        Ok(())
    }

    /// Evaluates the member variables, in order.
    pub fn init(&mut self) -> R<()> {
        let mut frame = Frame {
            scopes: vec![HashMap::new()],
        };
        for m in &self.script.members {
            let value = match &m.value {
                Some(e) => self.eval(e, &mut frame)?,
                None => default_value(m.ty.as_ref()),
            };
            let slot = self.typed_slot(m, value, m.span)?;
            self.members.insert(m.name.clone(), slot);
        }
        Ok(())
    }

    fn typed_slot(&self, decl: &VarDecl, value: Val, span: Span) -> R<Slot> {
        let ty = if decl.infer {
            inferred(&value)
        } else {
            decl.ty.clone()
        };
        let val = match &ty {
            Some(t) => coerce(t, value).map_err(|k| Diagnostic::new(k, span))?,
            None => value,
        };
        Ok(Slot { val, ty })
    }

    /// Runs `_ready()` if the script defines it.
    pub fn run_ready(&mut self) -> R<()> {
        if self.script.func("_ready").is_some() {
            self.call_script("_ready", Vec::new(), Span::default())?;
        }
        Ok(())
    }

    /// Calls a script function with already evaluated arguments.
    pub fn call_script(&mut self, name: &str, args: Vec<Val>, span: Span) -> R<Val> {
        let script = self.script;
        let Some(func) = script.func(name) else {
            return err(
                ErrorKind::UnknownFunction {
                    name: name.to_string(),
                    suggestion: None,
                },
                span,
            );
        };
        if args.len() < func.required_params() || args.len() > func.params.len() {
            return err(
                ErrorKind::WrongArgCount {
                    name: name.to_string(),
                    min: func.required_params(),
                    max: func.params.len(),
                    given: args.len(),
                },
                span,
            );
        }
        self.step(span)?;
        if self.depth >= MAX_DEPTH {
            return err(ErrorKind::StackOverflow, span);
        }
        self.depth += 1;
        let mut frame = Frame {
            scopes: vec![HashMap::new()],
        };
        let mut args = args.into_iter();
        for p in &func.params {
            let value = match args.next() {
                Some(v) => v,
                None => match &p.default {
                    Some(d) => self.eval(d, &mut frame)?,
                    None => Val::Null,
                },
            };
            let value = match &p.ty {
                Some(t) => coerce(t, value).map_err(|k| Diagnostic::new(k, p.span))?,
                None => value,
            };
            frame.declare(
                &p.name,
                Slot {
                    val: value,
                    ty: p.ty.clone(),
                },
            );
        }
        let result = self.block(&func.body, &mut frame);
        self.depth -= 1;
        let value = match result? {
            Flow::Return(v) => v,
            _ => Val::Null,
        };
        match &func.ret {
            Some(t) if *t != TypeHint::Void => {
                coerce(t, value).map_err(|k| Diagnostic::new(k, func.span))
            }
            _ => Ok(value),
        }
    }

    /// Evaluates an expression outside any function (used by exercise checks, e.g.
    /// `add(2, 3)`), with access to members and functions.
    pub fn eval_standalone(&mut self, e: &Expr) -> R<Val> {
        let mut frame = Frame {
            scopes: vec![HashMap::new()],
        };
        self.eval(e, &mut frame)
    }

    fn block(&mut self, stmts: &[Stmt], frame: &mut Frame) -> R<Flow> {
        frame.scopes.push(HashMap::new());
        let mut flow = Flow::Normal;
        for s in stmts {
            flow = match self.stmt(s, frame) {
                Ok(f) => f,
                Err(e) => {
                    frame.scopes.pop();
                    return Err(e);
                }
            };
            if !matches!(flow, Flow::Normal) {
                break;
            }
        }
        frame.scopes.pop();
        Ok(flow)
    }

    fn stmt(&mut self, s: &Stmt, frame: &mut Frame) -> R<Flow> {
        self.step(s.span)?;
        match &s.kind {
            StmtKind::Var(decl) => {
                let value = match &decl.value {
                    Some(e) => self.eval(e, frame)?,
                    None => default_value(decl.ty.as_ref()),
                };
                let slot = self.typed_slot(decl, value, decl.span)?;
                frame.declare(&decl.name, slot);
            }
            StmtKind::Assign { target, op, value } => {
                let mut v = self.eval(value, frame)?;
                if let Some(op) = op {
                    let current = self.eval(target, frame)?;
                    v = builtins::binary(*op, &current, &v)
                        .map_err(|k| Diagnostic::new(k, s.span))?;
                }
                self.assign(target, v, frame)?;
            }
            StmtKind::Expr(e) => {
                self.eval(e, frame)?;
            }
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (cond, body) in branches {
                    if self.eval(cond, frame)?.truthy() {
                        return self.block(body, frame);
                    }
                }
                if let Some(body) = otherwise {
                    return self.block(body, frame);
                }
            }
            StmtKind::While { cond, body } => {
                while self.eval(cond, frame)?.truthy() {
                    self.step(cond.span)?;
                    match self.block(body, frame)? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Normal | Flow::Continue => {}
                    }
                }
            }
            StmtKind::For {
                var,
                iterable,
                body,
                ..
            } => {
                let items: Vec<Val> = match self.eval(iterable, frame)? {
                    Val::Int(n) => {
                        if n > builtins::MAX_RANGE {
                            return err(ErrorKind::TooManySteps, iterable.span);
                        }
                        (0..n.max(0)).map(Val::Int).collect()
                    }
                    Val::Float(f) => {
                        if f > builtins::MAX_RANGE as f64 {
                            return err(ErrorKind::TooManySteps, iterable.span);
                        }
                        (0..f.ceil().max(0.0) as i64).map(Val::Int).collect()
                    }
                    Val::Array(a) => a.borrow().clone(),
                    Val::Dict(d) => d.borrow().iter().map(|(k, _)| k.clone()).collect(),
                    Val::Str(s) => s.chars().map(|c| Val::Str(c.to_string())).collect(),
                    other => {
                        return err(
                            ErrorKind::NotIterable(other.type_name().to_string()),
                            iterable.span,
                        );
                    }
                };
                charge_items(items.iter());
                for item in items {
                    self.step(iterable.span)?;
                    frame.scopes.push(HashMap::new());
                    frame.declare(
                        var,
                        Slot {
                            val: item,
                            ty: None,
                        },
                    );
                    let flow = self.block(body, frame);
                    frame.scopes.pop();
                    match flow? {
                        Flow::Break => break,
                        Flow::Return(v) => return Ok(Flow::Return(v)),
                        Flow::Normal | Flow::Continue => {}
                    }
                }
            }
            StmtKind::Match { value, arms } => {
                let v = self.eval(value, frame)?;
                for (patterns, body) in arms {
                    for p in patterns {
                        let hit = match p {
                            Pattern::Wildcard => true,
                            Pattern::Value(e) => {
                                let pv = self.eval(e, frame)?;
                                // Unlike `==`, `match` simply does not match other types.
                                pv.type_name() == v.type_name() && v.equals(&pv).unwrap_or(false)
                                    || (pv.is_number()
                                        && v.is_number()
                                        && v.equals(&pv).unwrap_or(false))
                            }
                        };
                        if hit {
                            return self.block(body, frame);
                        }
                    }
                }
            }
            StmtKind::Break => return Ok(Flow::Break),
            StmtKind::Continue => return Ok(Flow::Continue),
            StmtKind::Pass => {}
            StmtKind::Return(v) => {
                let value = match v {
                    Some(e) => self.eval(e, frame)?,
                    None => Val::Null,
                };
                return Ok(Flow::Return(value));
            }
        }
        Ok(Flow::Normal)
    }

    fn assign(&mut self, target: &Expr, v: Val, frame: &mut Frame) -> R<()> {
        match &target.kind {
            ExprKind::Ident(name) => {
                let slot = match frame.get_mut(name) {
                    Some(s) => s,
                    None => match self.members.get_mut(name) {
                        Some(s) => s,
                        None => {
                            return err(
                                ErrorKind::UndeclaredIdentifier {
                                    name: name.clone(),
                                    suggestion: None,
                                },
                                target.span,
                            );
                        }
                    },
                };
                slot.val = match &slot.ty {
                    Some(t) => coerce(t, v).map_err(|k| Diagnostic::new(k, target.span))?,
                    None => v,
                };
                Ok(())
            }
            ExprKind::Index { object, index } => {
                let container = self.eval(object, frame)?;
                let key = self.eval(index, frame)?;
                match container {
                    Val::Array(items) => {
                        let Val::Int(i) = key else {
                            return err(
                                ErrorKind::BadArgument {
                                    name: "[]".into(),
                                    found: key.type_name().into(),
                                },
                                index.span,
                            );
                        };
                        let mut items = items.borrow_mut();
                        let i = builtins::resolve_index(i, items.len())
                            .map_err(|k| Diagnostic::new(k, index.span))?;
                        items[i] = v;
                        Ok(())
                    }
                    Val::Dict(entries) => {
                        // Searched before borrowing for writing: a dictionary may be its
                        // own key.
                        let found = entries.borrow().iter().position(|(k, _)| k.same_key(&key));
                        let mut entries = entries.borrow_mut();
                        match found {
                            Some(i) => entries[i].1 = v,
                            None => {
                                charge_items([&key, &v].into_iter());
                                entries.push((key, v));
                            }
                        }
                        Ok(())
                    }
                    other => err(
                        ErrorKind::NotIndexable(other.type_name().to_string()),
                        object.span,
                    ),
                }
            }
            ExprKind::Attr { object, name } => {
                // Vectors are values: read, change the component, write back.
                let current = self.eval(object, frame)?;
                let Val::Vector2(x, y) = current else {
                    return err(
                        ErrorKind::UnknownProperty {
                            name: name.clone(),
                            ty: current.type_name().to_string(),
                        },
                        target.span,
                    );
                };
                let n = v.as_f64().ok_or_else(|| {
                    Diagnostic::new(
                        ErrorKind::TypeMismatch {
                            expected: "float".into(),
                            found: v.type_name().into(),
                        },
                        target.span,
                    )
                })?;
                let updated = match name.as_str() {
                    "x" => Val::Vector2(n, y),
                    "y" => Val::Vector2(x, n),
                    _ => {
                        return err(
                            ErrorKind::UnknownProperty {
                                name: name.clone(),
                                ty: "Vector2".into(),
                            },
                            target.span,
                        );
                    }
                };
                self.assign(object, updated, frame)
            }
            _ => err(ErrorKind::InvalidAssignTarget, target.span),
        }
    }

    /// Evaluates an expression, within the limits on nesting and memory.
    fn eval(&mut self, e: &Expr, frame: &mut Frame) -> R<Val> {
        if self.evaluating >= MAX_EVAL {
            return err(ErrorKind::StackOverflow, e.span);
        }
        self.evaluating += 1;
        let result = self.eval_inner(e, frame);
        self.evaluating -= 1;
        // Evaluating costs a little, and so does the copy of a string it returns.
        let size = result.as_ref().map_or(0, Val::text_len);
        if !meter::charge(8 + size) && result.is_ok() {
            return err(ErrorKind::TooMuchMemory, e.span);
        }
        result
    }

    fn eval_inner(&mut self, e: &Expr, frame: &mut Frame) -> R<Val> {
        let at = |k: ErrorKind| Diagnostic::new(k, e.span);
        Ok(match &e.kind {
            ExprKind::Null => Val::Null,
            ExprKind::Bool(b) => Val::Bool(*b),
            ExprKind::Int(n) => Val::Int(*n),
            ExprKind::Float(f) => Val::Float(*f),
            ExprKind::Str(s) => Val::Str(s.clone()),
            ExprKind::Ident(name) => {
                if let Some(slot) = frame.get(name) {
                    slot.val.clone()
                } else if let Some(slot) = self.members.get(name) {
                    slot.val.clone()
                } else if let Some(v) = builtins::constant(name) {
                    v
                } else {
                    // A member read before it was initialized (e.g. by an earlier member).
                    return err(ErrorKind::UsedBeforeDeclared(name.clone()), e.span);
                }
            }
            ExprKind::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for i in items {
                    out.push(self.eval(i, frame)?);
                }
                Val::array(out)
            }
            ExprKind::Dict(entries) => {
                let mut out: Vec<(Val, Val)> = Vec::with_capacity(entries.len());
                for (k, v) in entries {
                    let k = self.eval(k, frame)?;
                    let v = self.eval(v, frame)?;
                    match out.iter_mut().find(|(k2, _)| k2.same_key(&k)) {
                        Some(entry) => entry.1 = v,
                        None => out.push((k, v)),
                    }
                }
                Val::dict(out)
            }
            ExprKind::Unary(op, x) => {
                let v = self.eval(x, frame)?;
                match (op, &v) {
                    (UnOp::Not, _) => Val::Bool(!v.truthy()),
                    (UnOp::Neg, Val::Int(n)) => Val::Int(n.wrapping_neg()),
                    (UnOp::Neg, Val::Float(f)) => Val::Float(-f),
                    (UnOp::Neg, Val::Vector2(x, y)) => Val::Vector2(-x, -y),
                    (UnOp::Plus, Val::Int(_) | Val::Float(_) | Val::Vector2(..)) => v,
                    _ => {
                        return Err(at(ErrorKind::InvalidOperand {
                            op: if *op == UnOp::Neg { "-" } else { "+" }.into(),
                            ty: v.type_name().into(),
                        }));
                    }
                }
            }
            ExprKind::Binary(BinOp::And, a, b) => {
                let l = self.eval(a, frame)?;
                Val::Bool(l.truthy() && self.eval(b, frame)?.truthy())
            }
            ExprKind::Binary(BinOp::Or, a, b) => {
                let l = self.eval(a, frame)?;
                Val::Bool(l.truthy() || self.eval(b, frame)?.truthy())
            }
            ExprKind::Binary(op, a, b) => {
                let l = self.eval(a, frame)?;
                let r = self.eval(b, frame)?;
                builtins::binary(*op, &l, &r).map_err(at)?
            }
            ExprKind::Ternary {
                then,
                cond,
                otherwise,
            } => {
                if self.eval(cond, frame)?.truthy() {
                    self.eval(then, frame)?
                } else {
                    self.eval(otherwise, frame)?
                }
            }
            ExprKind::Call { name, args } => {
                let mut values = Vec::with_capacity(args.len());
                for a in args {
                    values.push(self.eval(a, frame)?);
                }
                self.call(name, values, e.span)?
            }
            ExprKind::Method { object, name, args } => {
                let obj = self.eval(object, frame)?;
                let mut values = Vec::with_capacity(args.len());
                for a in args {
                    values.push(self.eval(a, frame)?);
                }
                self.step(e.span)?;
                builtins::method(&obj, name, &values).map_err(at)?
            }
            ExprKind::Index { object, index } => {
                let container = self.eval(object, frame)?;
                let key = self.eval(index, frame)?;
                index_value(&container, &key).map_err(at)?
            }
            ExprKind::Attr { object, name } => {
                let v = self.eval(object, frame)?;
                match (&v, name.as_str()) {
                    (Val::Vector2(x, _), "x") => Val::Float(*x),
                    (Val::Vector2(_, y), "y") => Val::Float(*y),
                    _ => {
                        return Err(at(ErrorKind::UnknownProperty {
                            name: name.clone(),
                            ty: v.type_name().to_string(),
                        }));
                    }
                }
            }
        })
    }

    fn print(&mut self, line: String, span: Span) -> R<()> {
        if self.output.len() >= MAX_OUTPUT {
            return err(ErrorKind::TooManySteps, span);
        }
        self.output.push(shorten(line));
        Ok(())
    }

    fn next_random(&mut self) -> u64 {
        // SplitMix64 with a fixed seed: runs are reproducible, so checks are too.
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn call(&mut self, name: &str, args: Vec<Val>, span: Span) -> R<Val> {
        if self.script.func(name).is_some() {
            return self.call_script(name, args, span);
        }
        let at = |k: ErrorKind| Diagnostic::new(k, span);
        self.step(span)?;
        match name {
            "print" => {
                let line: String = args.iter().map(Val::display).collect();
                self.print(line, span)?;
                Ok(Val::Null)
            }
            "prints" | "printt" => {
                let sep = if name == "prints" { " " } else { "\t" };
                let parts: Vec<String> = args.iter().map(Val::display).collect();
                self.print(parts.join(sep), span)?;
                Ok(Val::Null)
            }
            "randomize" => Ok(Val::Null),
            "randi" => Ok(Val::Int((self.next_random() >> 32) as i64)),
            "randf" => Ok(Val::Float(
                (self.next_random() >> 11) as f64 / (1u64 << 53) as f64,
            )),
            "randi_range" => {
                let (Some(a), Some(b)) = (args.first(), args.get(1)) else {
                    return Ok(Val::Null);
                };
                let (Val::Int(lo), Val::Int(hi)) = (a, b) else {
                    return Err(at(ErrorKind::BadArgument {
                        name: name.into(),
                        found: a.type_name().into(),
                    }));
                };
                let (lo, hi) = ((*lo).min(*hi), (*lo).max(*hi));
                // Wrapping: the bounds may be the ends of the 64-bit range.
                let span_len = (hi.wrapping_sub(lo) as u64).saturating_add(1);
                Ok(Val::Int(
                    lo.wrapping_add((self.next_random() % span_len) as i64),
                ))
            }
            "randf_range" => {
                let lo = args.first().and_then(Val::as_f64).unwrap_or(0.0);
                let hi = args.get(1).and_then(Val::as_f64).unwrap_or(1.0);
                let t = (self.next_random() >> 11) as f64 / (1u64 << 53) as f64;
                Ok(Val::Float(lo + (hi - lo) * t))
            }
            _ if builtins::FUNCTIONS.iter().any(|(n, _, _)| *n == name) => {
                builtins::call(name, &args).map_err(at)
            }
            _ => self.host.call(name, &args).map_err(at),
        }
    }
}

fn default_value(ty: Option<&TypeHint>) -> Val {
    match ty {
        Some(TypeHint::Int) => Val::Int(0),
        Some(TypeHint::Float) => Val::Float(0.0),
        Some(TypeHint::Bool) => Val::Bool(false),
        Some(TypeHint::String) => Val::Str(String::new()),
        Some(TypeHint::Array) => Val::array(Vec::new()),
        Some(TypeHint::Dictionary) => Val::dict(Vec::new()),
        Some(TypeHint::Vector2) => Val::Vector2(0.0, 0.0),
        _ => Val::Null,
    }
}

fn index_value(container: &Val, key: &Val) -> Result<Val, ErrorKind> {
    if !matches!(container, Val::Array(_)) {
        builtins::spend(builtins::size_of(container))?;
    }
    match container {
        Val::Array(items) => {
            let Val::Int(i) = key else {
                return Err(ErrorKind::BadArgument {
                    name: "[]".into(),
                    found: key.type_name().into(),
                });
            };
            let items = items.borrow();
            let i = builtins::resolve_index(*i, items.len())?;
            Ok(items[i].clone())
        }
        Val::Str(s) => {
            let Val::Int(i) = key else {
                return Err(ErrorKind::BadArgument {
                    name: "[]".into(),
                    found: key.type_name().into(),
                });
            };
            let chars: Vec<char> = s.chars().collect();
            let i = builtins::resolve_index(*i, chars.len())?;
            Ok(Val::Str(chars[i].to_string()))
        }
        Val::Dict(entries) => entries
            .borrow()
            .iter()
            .find(|(k, _)| k.same_key(key))
            .map(|(_, v)| v.clone())
            .ok_or_else(|| ErrorKind::MissingKey(key.repr())),
        Val::Vector2(x, y) => match key {
            Val::Int(0) => Ok(Val::Float(*x)),
            Val::Int(1) => Ok(Val::Float(*y)),
            _ => Err(ErrorKind::IndexOutOfBounds {
                index: if let Val::Int(i) = key { *i } else { 0 },
                size: 2,
            }),
        },
        other => Err(ErrorKind::NotIndexable(other.type_name().to_string())),
    }
}
