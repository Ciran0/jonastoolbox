//! Running a student's program, and checking it against an exercise.
//!
//! The same functions run in the browser (instant feedback) and on the server (the saved
//! result), so a student cannot claim an exercise they did not solve.

use crate::analyze::analyze;
use crate::ast::{Expr, ExprKind, Script, Stmt, StmtKind};
use crate::course::{Check, Construct, Exercise};
use crate::error::Diagnostic;
use crate::interp::{DEFAULT_BUDGET, Host, Machine, shorten};
use crate::meter::Run;
use crate::parser::{parse, parse_expression};
use crate::turtle::{Drawing, Turtle};
use crate::value::Val;
use serde::{Deserialize, Serialize};

/// Most bytes of code accepted (a whole course fits in far less).
pub const MAX_SOURCE: usize = 20_000;

/// The result of one check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CheckOutcome {
    /// Whether it passed.
    pub passed: bool,
    /// What the program actually gave, when useful (e.g. the value returned).
    pub got: Option<String>,
}

/// What running (and checking) a program gave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// Printed lines.
    pub output: Vec<String>,
    /// The first error, if any (syntax, name or runtime).
    pub error: Option<Diagnostic>,
    /// The turtle's drawing, if anything was drawn or the exercise is visual.
    pub drawing: Option<Drawing>,
    /// One outcome per check of the exercise (empty for a plain run).
    pub checks: Vec<CheckOutcome>,
    /// No error and every check passed.
    pub passed: bool,
}

/// Parses and analyzes `source` with the turtle's functions available.
pub fn compile(source: &str) -> Result<Script, Diagnostic> {
    let script = parse(source)?;
    analyze(&script, Turtle::default().functions())?;
    Ok(script)
}

/// Runs a program: members, then `_ready()`.
pub fn run_program(source: &str) -> Report {
    let _run = Run::start();
    let script = match compile(source) {
        Ok(s) => s,
        Err(e) => return failed(e, 0),
    };
    let mut turtle = Turtle::default();
    let (output, error) = {
        let mut m = Machine::new(&script, &mut turtle, DEFAULT_BUDGET);
        let r = m.init().and_then(|()| m.run_ready());
        (std::mem::take(&mut m.output), r.err())
    };
    let drawing = (!turtle.drawing.segments.is_empty()).then_some(turtle.drawing);
    Report {
        passed: error.is_none(),
        output,
        error,
        drawing,
        checks: Vec::new(),
    }
}

fn failed(error: Diagnostic, checks: usize) -> Report {
    Report {
        output: Vec::new(),
        error: Some(error),
        drawing: None,
        checks: vec![
            CheckOutcome {
                passed: false,
                got: None,
            };
            checks
        ],
        passed: false,
    }
}

/// Runs `source` and checks it against `exercise`.
pub fn check_exercise(exercise: &Exercise, source: &str) -> Report {
    if source.len() > MAX_SOURCE {
        return failed(
            Diagnostic::new(
                crate::error::ErrorKind::Other("code too long".into()),
                Default::default(),
            ),
            exercise.checks.len(),
        );
    }
    let mut report = run_program(source);
    let script = match compile(source) {
        Ok(s) => s,
        Err(_) => {
            report.checks = vec![
                CheckOutcome {
                    passed: false,
                    got: None,
                };
                exercise.checks.len()
            ];
            report.passed = false;
            return report;
        }
    };
    if exercise.turtle && report.drawing.is_none() {
        report.drawing = Some(Drawing::default());
    }
    let ran_ok = report.error.is_none();
    report.checks = exercise
        .checks
        .iter()
        .map(|check| match check {
            Check::Output(expected) => {
                let got: Vec<&str> = report.output.iter().map(|l| l.trim_end()).collect();
                CheckOutcome {
                    passed: ran_ok && got == *expected,
                    got: None,
                }
            }
            Check::Returns { call, expected } => returns(&script, call, expected),
            Check::Drawing => {
                let solution = run_program(exercise.solution).drawing.unwrap_or_default();
                let mine = report.drawing.clone().unwrap_or_default();
                CheckOutcome {
                    passed: ran_ok && mine.same_as(&solution),
                    got: None,
                }
            }
            Check::Uses(construct) => CheckOutcome {
                passed: uses(&script, construct),
                got: None,
            },
        })
        .collect();
    report.passed = ran_ok && report.checks.iter().all(|c| c.passed);
    report
}

/// Evaluates `call` (e.g. `add(2, 3)`) against the student's script and compares it to
/// `expected` (a GDScript literal).
fn returns(script: &Script, call: &str, expected: &str) -> CheckOutcome {
    // Declared first, so dropped after every value of the run.
    let _run = Run::start();
    let fail = |got: Option<String>| CheckOutcome { passed: false, got };
    let (Ok(call_expr), Ok(expected_expr)) = (parse_expression(call), parse_expression(expected))
    else {
        return fail(None);
    };
    let mut turtle = Turtle::default();
    let mut m = Machine::new(script, &mut turtle, DEFAULT_BUDGET);
    let got = match m.init().and_then(|()| m.eval_standalone(&call_expr)) {
        Ok(v) => v,
        Err(e) => return fail(Some(e.message(true))),
    };
    let mut none = crate::interp::NoHost;
    let empty = Script {
        extends: None,
        members: Vec::new(),
        funcs: Vec::new(),
    };
    let want = Machine::new(&empty, &mut none, 1_000)
        .eval_standalone(&expected_expr)
        .unwrap_or(Val::Null);
    // Same value; an int and a float only match if the expected value is a float.
    let same_kind = got.type_name() == want.type_name()
        || (matches!(want, Val::Float(_)) && matches!(got, Val::Int(_)));
    CheckOutcome {
        passed: same_kind && got.equals(&want).unwrap_or(false),
        got: Some(shorten(got.repr())),
    }
}

/// Whether the script uses `construct`.
pub fn uses(script: &Script, construct: &Construct) -> bool {
    if let Construct::Func(name) = construct {
        return script.func(name).is_some();
    }
    script
        .funcs
        .iter()
        .any(|f| f.body.iter().any(|s| stmt_uses(s, construct)))
}

fn stmt_uses(s: &Stmt, c: &Construct) -> bool {
    let blocks: Vec<&[Stmt]> = match &s.kind {
        StmtKind::If {
            branches,
            otherwise,
        } => {
            if matches!(c, Construct::If) {
                return true;
            }
            if branches.iter().any(|(cond, _)| expr_uses(cond, c)) {
                return true;
            }
            branches
                .iter()
                .map(|(_, b)| b.as_slice())
                .chain(otherwise.iter().map(Vec::as_slice))
                .collect()
        }
        StmtKind::While { cond, body } => {
            if matches!(c, Construct::While) || expr_uses(cond, c) {
                return true;
            }
            vec![body.as_slice()]
        }
        StmtKind::For { iterable, body, .. } => {
            if matches!(c, Construct::For) || expr_uses(iterable, c) {
                return true;
            }
            vec![body.as_slice()]
        }
        StmtKind::Match { value, arms } => {
            if matches!(c, Construct::Match) || expr_uses(value, c) {
                return true;
            }
            arms.iter().map(|(_, b)| b.as_slice()).collect()
        }
        StmtKind::Var(d) => return d.value.as_ref().is_some_and(|e| expr_uses(e, c)),
        StmtKind::Assign { target, value, .. } => {
            return expr_uses(target, c) || expr_uses(value, c);
        }
        StmtKind::Expr(e) => return expr_uses(e, c),
        StmtKind::Return(Some(e)) => return expr_uses(e, c),
        _ => return false,
    };
    blocks
        .into_iter()
        .any(|b| b.iter().any(|s| stmt_uses(s, c)))
}

fn expr_uses(e: &Expr, c: &Construct) -> bool {
    match &e.kind {
        ExprKind::Call { name, args } => {
            matches!(c, Construct::Call(n) if n == name) || args.iter().any(|a| expr_uses(a, c))
        }
        ExprKind::Method { object, name, args } => {
            matches!(c, Construct::Method(n) if n == name)
                || expr_uses(object, c)
                || args.iter().any(|a| expr_uses(a, c))
        }
        ExprKind::Array(items) => items.iter().any(|i| expr_uses(i, c)),
        ExprKind::Dict(entries) => entries
            .iter()
            .any(|(k, v)| expr_uses(k, c) || expr_uses(v, c)),
        ExprKind::Unary(_, x) => expr_uses(x, c),
        ExprKind::Binary(_, a, b) => expr_uses(a, c) || expr_uses(b, c),
        ExprKind::Ternary {
            then,
            cond,
            otherwise,
        } => expr_uses(then, c) || expr_uses(cond, c) || expr_uses(otherwise, c),
        ExprKind::Index { object, index } => expr_uses(object, c) || expr_uses(index, c),
        ExprKind::Attr { object, .. } => expr_uses(object, c),
        _ => false,
    }
}
