//! Checks done before running, like Godot's analyzer: every name must be declared before
//! use, functions must exist and get the right number of arguments, constants are not
//! assigned, `break`/`continue` are inside loops. Typos get a suggestion ("did you mean
//! `print`?"), which is the most common beginner error.

use crate::ast::*;
use crate::builtins;
use crate::error::{Diagnostic, ErrorKind, suggest};
use crate::lexer::Span;
use std::collections::HashMap;

/// A function provided by the host (e.g. the turtle's `move_forward`): name, minimum and
/// maximum number of arguments.
pub type HostFn = (&'static str, usize, usize);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Var,
    Const,
}

struct Analyzer<'a> {
    script: &'a Script,
    host: &'a [HostFn],
    globals: HashMap<String, Kind>,
    scopes: Vec<HashMap<String, Kind>>,
    loops: u32,
}

type R = Result<(), Diagnostic>;

/// Checks `script`; `host` lists the functions the exercise provides.
pub fn analyze(script: &Script, host: &[HostFn]) -> R {
    let mut a = Analyzer {
        script,
        host,
        globals: HashMap::new(),
        scopes: Vec::new(),
        loops: 0,
    };
    for f in &script.funcs {
        if script.funcs.iter().filter(|g| g.name == f.name).count() > 1 {
            let dup = script
                .funcs
                .iter()
                .filter(|g| g.name == f.name)
                .nth(1)
                .map_or(f.span, |g| g.span);
            return Err(Diagnostic::new(
                ErrorKind::AlreadyDeclared(f.name.clone()),
                dup,
            ));
        }
    }
    for m in &script.members {
        if let Some(value) = &m.value {
            a.expr(value)?;
        }
        if a.globals.contains_key(&m.name) {
            return Err(Diagnostic::new(
                ErrorKind::AlreadyDeclared(m.name.clone()),
                m.span,
            ));
        }
        a.globals.insert(
            m.name.clone(),
            if m.constant { Kind::Const } else { Kind::Var },
        );
    }
    for f in &script.funcs {
        a.scopes = vec![HashMap::new()];
        for p in &f.params {
            if let Some(d) = &p.default {
                a.expr(d)?;
            }
            if a.scopes[0].insert(p.name.clone(), Kind::Var).is_some() {
                return Err(Diagnostic::new(
                    ErrorKind::AlreadyDeclared(p.name.clone()),
                    p.span,
                ));
            }
        }
        a.block(&f.body)?;
    }
    Ok(())
}

impl Analyzer<'_> {
    fn lookup(&self, name: &str) -> Option<Kind> {
        self.scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name).copied())
            .or_else(|| self.globals.get(name).copied())
            .or_else(|| builtins::constant(name).map(|_| Kind::Const))
    }

    fn visible_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .scopes
            .iter()
            .flat_map(|s| s.keys().map(String::as_str))
            .chain(self.globals.keys().map(String::as_str))
            .chain(builtins::CONSTANTS.iter().copied())
            .collect();
        names.sort_unstable();
        names
    }

    fn function_names(&self) -> impl Iterator<Item = &str> {
        self.script
            .funcs
            .iter()
            .map(|f| f.name.as_str())
            .chain(builtins::FUNCTIONS.iter().map(|(n, _, _)| *n))
            .chain(self.host.iter().map(|(n, _, _)| *n))
    }

    fn declare(&mut self, name: &str, kind: Kind, span: Span) -> R {
        let scope = self.scopes.last_mut().expect("a scope is open");
        if scope.contains_key(name) {
            return Err(Diagnostic::new(
                ErrorKind::AlreadyDeclared(name.to_string()),
                span,
            ));
        }
        scope.insert(name.to_string(), kind);
        Ok(())
    }

    fn block(&mut self, stmts: &[Stmt]) -> R {
        self.scopes.push(HashMap::new());
        let result = stmts.iter().try_for_each(|s| self.stmt(s));
        self.scopes.pop();
        result
    }

    fn stmt(&mut self, s: &Stmt) -> R {
        match &s.kind {
            StmtKind::Var(decl) => {
                if let Some(v) = &decl.value {
                    if refers_to(v, &decl.name) && self.lookup(&decl.name).is_none() {
                        return Err(Diagnostic::new(
                            ErrorKind::UsedBeforeDeclared(decl.name.clone()),
                            v.span,
                        ));
                    }
                    self.expr(v)?;
                }
                let kind = if decl.constant {
                    Kind::Const
                } else {
                    Kind::Var
                };
                self.declare(&decl.name, kind, decl.span)
            }
            StmtKind::Assign { target, value, .. } => {
                if let ExprKind::Ident(name) = &target.kind {
                    match self.lookup(name) {
                        Some(Kind::Const) => {
                            return Err(Diagnostic::new(
                                ErrorKind::AssignToConstant(name.clone()),
                                target.span,
                            ));
                        }
                        Some(Kind::Var) => {}
                        None => {
                            return Err(Diagnostic::new(
                                ErrorKind::UndeclaredIdentifier {
                                    name: name.clone(),
                                    suggestion: suggest(name, self.visible_names().into_iter()),
                                },
                                target.span,
                            ));
                        }
                    }
                } else {
                    self.expr(target)?;
                }
                self.expr(value)
            }
            StmtKind::Expr(e) => self.expr(e),
            StmtKind::If {
                branches,
                otherwise,
            } => {
                for (cond, body) in branches {
                    self.expr(cond)?;
                    self.block(body)?;
                }
                match otherwise {
                    Some(b) => self.block(b),
                    None => Ok(()),
                }
            }
            StmtKind::While { cond, body } => {
                self.expr(cond)?;
                self.loops += 1;
                let r = self.block(body);
                self.loops -= 1;
                r
            }
            StmtKind::For {
                var,
                var_span,
                iterable,
                body,
            } => {
                self.expr(iterable)?;
                self.scopes.push(HashMap::new());
                self.declare(var, Kind::Var, *var_span)?;
                self.loops += 1;
                let r = self.block(body);
                self.loops -= 1;
                self.scopes.pop();
                r
            }
            StmtKind::Match { value, arms } => {
                self.expr(value)?;
                for (patterns, body) in arms {
                    for p in patterns {
                        if let Pattern::Value(e) = p {
                            self.expr(e)?;
                        }
                    }
                    self.block(body)?;
                }
                Ok(())
            }
            StmtKind::Break | StmtKind::Continue => {
                if self.loops == 0 {
                    let word = if s.kind == StmtKind::Break {
                        "break"
                    } else {
                        "continue"
                    };
                    return Err(Diagnostic::new(ErrorKind::OutsideLoop(word.into()), s.span));
                }
                Ok(())
            }
            StmtKind::Pass => Ok(()),
            StmtKind::Return(v) => match v {
                Some(e) => self.expr(e),
                None => Ok(()),
            },
        }
    }

    fn expr(&mut self, e: &Expr) -> R {
        match &e.kind {
            ExprKind::Null
            | ExprKind::Bool(_)
            | ExprKind::Int(_)
            | ExprKind::Float(_)
            | ExprKind::Str(_) => Ok(()),
            ExprKind::Ident(name) => {
                if self.lookup(name).is_some() {
                    return Ok(());
                }
                // A function name used without calling it is almost always a forgotten `()`.
                if self.function_names().any(|f| f == name) {
                    return Err(Diagnostic::new(
                        ErrorKind::Expected {
                            expected: format!("{name}()"),
                            found: name.clone(),
                        },
                        e.span,
                    ));
                }
                Err(Diagnostic::new(
                    ErrorKind::UndeclaredIdentifier {
                        name: name.clone(),
                        suggestion: suggest(name, self.visible_names().into_iter()),
                    },
                    e.span,
                ))
            }
            ExprKind::Array(items) => items.iter().try_for_each(|i| self.expr(i)),
            ExprKind::Dict(entries) => entries.iter().try_for_each(|(k, v)| {
                self.expr(k)?;
                self.expr(v)
            }),
            ExprKind::Unary(_, x) => self.expr(x),
            ExprKind::Binary(_, a, b) => {
                self.expr(a)?;
                self.expr(b)
            }
            ExprKind::Ternary {
                then,
                cond,
                otherwise,
            } => {
                self.expr(then)?;
                self.expr(cond)?;
                self.expr(otherwise)
            }
            ExprKind::Call { name, args } => {
                let arity = if let Some(f) = self.script.func(name) {
                    Some((f.required_params(), f.params.len()))
                } else {
                    builtins::FUNCTIONS
                        .iter()
                        .chain(self.host.iter())
                        .find(|(n, _, _)| n == name)
                        .map(|(_, min, max)| (*min, *max))
                };
                let Some((min, max)) = arity else {
                    let names: Vec<&str> = self.function_names().collect();
                    return Err(Diagnostic::new(
                        ErrorKind::UnknownFunction {
                            name: name.clone(),
                            suggestion: suggest(name, names.into_iter()),
                        },
                        e.span,
                    ));
                };
                if args.len() < min || args.len() > max {
                    return Err(Diagnostic::new(
                        ErrorKind::WrongArgCount {
                            name: name.clone(),
                            min,
                            max,
                            given: args.len(),
                        },
                        e.span,
                    ));
                }
                args.iter().try_for_each(|a| self.expr(a))
            }
            ExprKind::Method { object, args, .. } => {
                self.expr(object)?;
                args.iter().try_for_each(|a| self.expr(a))
            }
            ExprKind::Index { object, index } => {
                self.expr(object)?;
                self.expr(index)
            }
            ExprKind::Attr { object, .. } => self.expr(object),
        }
    }
}

/// Whether `e` mentions the name `name` (for `var x = x + 1`).
fn refers_to(e: &Expr, name: &str) -> bool {
    match &e.kind {
        ExprKind::Ident(n) => n == name,
        ExprKind::Array(items) => items.iter().any(|i| refers_to(i, name)),
        ExprKind::Dict(entries) => entries
            .iter()
            .any(|(k, v)| refers_to(k, name) || refers_to(v, name)),
        ExprKind::Unary(_, x) => refers_to(x, name),
        ExprKind::Binary(_, a, b) => refers_to(a, name) || refers_to(b, name),
        ExprKind::Ternary {
            then,
            cond,
            otherwise,
        } => refers_to(then, name) || refers_to(cond, name) || refers_to(otherwise, name),
        ExprKind::Call { args, .. } => args.iter().any(|a| refers_to(a, name)),
        ExprKind::Method { object, args, .. } => {
            refers_to(object, name) || args.iter().any(|a| refers_to(a, name))
        }
        ExprKind::Index { object, index } => refers_to(object, name) || refers_to(index, name),
        ExprKind::Attr { object, .. } => refers_to(object, name),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn check(src: &str) -> Result<(), ErrorKind> {
        let s = parse(src).expect("parses");
        analyze(&s, &[("move_forward", 1, 1)]).map_err(|d| d.kind)
    }

    #[test]
    fn valid_programs_pass() {
        assert_eq!(
            check(
                "const N = 3\nvar total = 0\nfunc add(a, b = 1):\n\treturn a + b\nfunc _ready():\n\tfor i in range(N):\n\t\ttotal += add(i)\n\tmove_forward(10)\n\tprint(PI)\n"
            ),
            Ok(())
        );
    }

    #[test]
    fn typos_get_suggestions() {
        assert_eq!(
            check("func _ready():\n\tpritn(1)"),
            Err(ErrorKind::UnknownFunction {
                name: "pritn".into(),
                suggestion: Some("print".into())
            })
        );
        assert_eq!(
            check("func _ready():\n\tvar score = 1\n\tprint(scor)"),
            Err(ErrorKind::UndeclaredIdentifier {
                name: "scor".into(),
                suggestion: Some("score".into())
            })
        );
    }

    #[test]
    fn scope_rules() {
        assert!(matches!(
            check("func _ready():\n\tif true:\n\t\tvar x = 1\n\tprint(x)"),
            Err(ErrorKind::UndeclaredIdentifier { .. })
        ));
        assert!(matches!(
            check("func _ready():\n\tx = 1"),
            Err(ErrorKind::UndeclaredIdentifier { .. })
        ));
        assert_eq!(
            check("func _ready():\n\tvar a = 1\n\tvar a = 2"),
            Err(ErrorKind::AlreadyDeclared("a".into()))
        );
        assert_eq!(
            check("const MAX = 1\nfunc _ready():\n\tMAX = 2"),
            Err(ErrorKind::AssignToConstant("MAX".into()))
        );
        assert_eq!(
            check("func _ready():\n\tbreak"),
            Err(ErrorKind::OutsideLoop("break".into()))
        );
        assert!(matches!(
            check("func _ready():\n\tmove_forward()"),
            Err(ErrorKind::WrongArgCount { given: 0, .. })
        ));
        assert!(matches!(
            check("func _ready():\n\tprint"),
            Err(ErrorKind::Expected { .. })
        ));
    }
}
