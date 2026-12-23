//! The parser: tokens → [`Script`], by recursive descent.
//!
//! Operator precedence follows GDScript 4 (lowest first): `x if c else y`, `or`, `and`,
//! `not`, `in`, comparisons, `+ -`, `* / %`, unary `- +`, `**`, then calls, indexing and
//! attributes. As in Godot, only declarations (`var`, `const`, `func`, `extends`) may
//! appear at the top of a script; instructions go inside functions.

use crate::ast::*;
use crate::error::{Diagnostic, ErrorKind};
use crate::lexer::{Kw, Span, Tok, Token, lex};

/// Parses a whole script.
pub fn parse(source: &str) -> Result<Script, Diagnostic> {
    let tokens = lex(source)?;
    Parser::new(tokens).script()
}

/// Parses a single expression (used by exercise checks, e.g. `add(2, 3)`).
pub fn parse_expression(source: &str) -> Result<Expr, Diagnostic> {
    let tokens = lex(source)?;
    let mut p = Parser::new(tokens);
    let e = p.expr()?;
    p.skip_newlines();
    p.expect_tok(&Tok::Eof, "fin")?;
    Ok(e)
}

/// Deepest nesting of brackets, `not`, signs and conditional expressions. The parser and
/// the interpreter are recursive: without a limit, ten thousand `(` overflow the stack.
const MAX_NESTING: u32 = 60;
/// Most operators, calls and indexings in one statement.
const MAX_OPERATORS: u32 = 500;

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    nesting: u32,
    operators: u32,
}

type R<T> = Result<T, Diagnostic>;

/// How a token is shown in "expected X, found Y".
fn describe(tok: &Tok) -> String {
    match tok {
        Tok::Ident(s) => s.clone(),
        Tok::Kw(k) => k.as_str().to_string(),
        Tok::Int(n) => n.to_string(),
        Tok::Float(f) => f.to_string(),
        Tok::Str(s) => format!("\"{s}\""),
        Tok::Punct(p) => (*p).to_string(),
        Tok::Newline => "↵".into(),
        Tok::Indent => "→".into(),
        Tok::Dedent => "←".into(),
        Tok::Eof => "…".into(),
    }
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            pos: 0,
            nesting: 0,
            operators: 0,
        }
    }

    /// Parses something nested one level deeper, within [`MAX_NESTING`].
    fn nested(&mut self, parse: fn(&mut Self) -> R<Expr>) -> R<Expr> {
        if self.nesting >= MAX_NESTING {
            return Err(Diagnostic::new(
                ErrorKind::ExpressionTooComplex,
                self.span(),
            ));
        }
        self.nesting += 1;
        let e = parse(self);
        self.nesting -= 1;
        e
    }

    /// Counts an operator, within [`MAX_OPERATORS`].
    fn count_operator(&mut self) -> R<()> {
        self.operators += 1;
        if self.operators > MAX_OPERATORS {
            return Err(Diagnostic::new(
                ErrorKind::ExpressionTooComplex,
                self.span(),
            ));
        }
        Ok(())
    }

    fn peek(&self) -> &Tok {
        &self.tokens[self.pos.min(self.tokens.len() - 1)].tok
    }

    fn peek_at(&self, offset: usize) -> &Tok {
        &self.tokens[(self.pos + offset).min(self.tokens.len() - 1)].tok
    }

    fn span(&self) -> Span {
        self.tokens[self.pos.min(self.tokens.len() - 1)].span
    }

    fn prev_span(&self) -> Span {
        self.tokens[self.pos.saturating_sub(1)].span
    }

    fn advance(&mut self) -> Token {
        let t = self.tokens[self.pos.min(self.tokens.len() - 1)].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn is_punct(&self, p: &str) -> bool {
        matches!(self.peek(), Tok::Punct(q) if *q == p)
    }

    fn is_kw(&self, kw: Kw) -> bool {
        *self.peek() == Tok::Kw(kw)
    }

    fn eat_punct(&mut self, p: &str) -> bool {
        if self.is_punct(p) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, kw: Kw) -> bool {
        if self.is_kw(kw) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn unexpected(&self, expected: &str) -> Diagnostic {
        let found = self.peek();
        let kind = match found {
            Tok::Indent => ErrorKind::UnexpectedIndent,
            _ => ErrorKind::Expected {
                expected: expected.to_string(),
                found: describe(found),
            },
        };
        Diagnostic::new(kind, self.span())
    }

    fn expect_punct(&mut self, p: &str) -> R<Span> {
        if self.is_punct(p) {
            Ok(self.advance().span)
        } else {
            Err(self.unexpected(p))
        }
    }

    fn expect_tok(&mut self, tok: &Tok, label: &str) -> R<Span> {
        if self.peek() == tok {
            Ok(self.advance().span)
        } else {
            Err(self.unexpected(label))
        }
    }

    fn ident(&mut self, what: &str) -> R<(String, Span)> {
        match self.peek().clone() {
            Tok::Ident(name) => {
                let span = self.advance().span;
                Ok((name, span))
            }
            _ => Err(self.unexpected(what)),
        }
    }

    fn skip_newlines(&mut self) {
        while *self.peek() == Tok::Newline {
            self.advance();
        }
    }

    fn end_of_statement(&mut self) -> R<()> {
        match self.peek() {
            Tok::Newline => {
                self.advance();
                Ok(())
            }
            Tok::Eof | Tok::Dedent => Ok(()),
            _ => Err(self.unexpected("↵")),
        }
    }

    // ------------------------------------------------------------------ script level

    fn script(mut self) -> R<Script> {
        let mut script = Script {
            extends: None,
            members: Vec::new(),
            funcs: Vec::new(),
        };
        loop {
            self.skip_newlines();
            match self.peek().clone() {
                Tok::Eof => break,
                Tok::Kw(Kw::Extends) => {
                    self.advance();
                    let (name, _) = self.ident("Node")?;
                    script.extends = Some(name);
                    self.end_of_statement()?;
                }
                Tok::Kw(Kw::ClassName) => {
                    self.advance();
                    self.ident("Name")?;
                    self.end_of_statement()?;
                }
                Tok::Kw(Kw::Var) | Tok::Kw(Kw::Const) => {
                    let decl = self.var_decl()?;
                    self.end_of_statement()?;
                    script.members.push(decl);
                }
                Tok::Kw(Kw::Func) => script.funcs.push(self.func()?),
                Tok::Indent => {
                    return Err(Diagnostic::new(ErrorKind::UnexpectedIndent, self.span()));
                }
                _ => {
                    return Err(Diagnostic::new(
                        ErrorKind::StatementOutsideFunction,
                        self.span(),
                    ));
                }
            }
        }
        Ok(script)
    }

    fn type_hint(&mut self) -> R<TypeHint> {
        let (name, _) = match self.peek().clone() {
            Tok::Kw(Kw::Null) => {
                let s = self.advance().span;
                ("null".to_string(), s)
            }
            _ => self.ident("type")?,
        };
        // Typed arrays: `Array[int]` is checked as a plain Array.
        if self.eat_punct("[") {
            self.ident("type")?;
            self.expect_punct("]")?;
        }
        Ok(TypeHint::from_name(&name))
    }

    fn var_decl(&mut self) -> R<VarDecl> {
        self.operators = 0;
        let constant = self.advance().tok == Tok::Kw(Kw::Const);
        let (name, span) = self.ident("nom")?;
        let mut ty = None;
        let mut infer = false;
        let mut value = None;
        if self.eat_punct(":=") {
            infer = true;
            value = Some(self.expr()?);
        } else {
            if self.eat_punct(":") {
                ty = Some(self.type_hint()?);
            }
            if self.eat_punct("=") {
                value = Some(self.expr()?);
            }
        }
        if constant && value.is_none() {
            return Err(self.unexpected("="));
        }
        Ok(VarDecl {
            name,
            span,
            ty,
            infer,
            value,
            constant,
        })
    }

    fn func(&mut self) -> R<Func> {
        self.advance(); // func
        let (name, span) = self.ident("nom")?;
        self.expect_punct("(")?;
        let mut params = Vec::new();
        while !self.is_punct(")") {
            let (pname, pspan) = self.ident("paramètre")?;
            let mut ty = None;
            let mut default = None;
            if self.eat_punct(":=") {
                default = Some(self.expr()?);
            } else {
                if self.eat_punct(":") {
                    ty = Some(self.type_hint()?);
                }
                if self.eat_punct("=") {
                    default = Some(self.expr()?);
                }
            }
            params.push(Param {
                name: pname,
                span: pspan,
                ty,
                default,
            });
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        let ret = if self.eat_punct("->") {
            Some(self.type_hint()?)
        } else {
            None
        };
        self.expect_punct(":")?;
        let body = self.block()?;
        Ok(Func {
            name,
            span,
            params,
            ret,
            body,
        })
    }

    // ------------------------------------------------------------------ statements

    /// A block after `:`: either indented lines, or one statement on the same line.
    fn block(&mut self) -> R<Vec<Stmt>> {
        if *self.peek() != Tok::Newline {
            let stmt = self.simple_statement()?;
            self.end_of_statement()?;
            return Ok(vec![stmt]);
        }
        self.advance();
        self.skip_newlines();
        if *self.peek() != Tok::Indent {
            return Err(Diagnostic::new(ErrorKind::ExpectedIndent, self.span()));
        }
        self.advance();
        let mut stmts = Vec::new();
        loop {
            self.skip_newlines();
            match self.peek() {
                Tok::Dedent => {
                    self.advance();
                    break;
                }
                Tok::Eof => break,
                _ => stmts.push(self.statement()?),
            }
        }
        Ok(stmts)
    }

    fn statement(&mut self) -> R<Stmt> {
        self.operators = 0;
        let start = self.span();
        match self.peek().clone() {
            Tok::Kw(Kw::If) => {
                self.advance();
                let mut branches = Vec::new();
                let cond = self.expr()?;
                self.expect_punct(":")?;
                branches.push((cond, self.block()?));
                let mut otherwise = None;
                loop {
                    self.skip_newlines();
                    if self.eat_kw(Kw::Elif) {
                        let cond = self.expr()?;
                        self.expect_punct(":")?;
                        branches.push((cond, self.block()?));
                    } else if self.eat_kw(Kw::Else) {
                        self.expect_punct(":")?;
                        otherwise = Some(self.block()?);
                        break;
                    } else {
                        break;
                    }
                }
                Ok(Stmt {
                    kind: StmtKind::If {
                        branches,
                        otherwise,
                    },
                    span: start,
                })
            }
            Tok::Kw(Kw::While) => {
                self.advance();
                let cond = self.expr()?;
                self.expect_punct(":")?;
                let body = self.block()?;
                Ok(Stmt {
                    kind: StmtKind::While { cond, body },
                    span: start,
                })
            }
            Tok::Kw(Kw::For) => {
                self.advance();
                let (var, var_span) = self.ident("variable")?;
                if self.eat_punct(":") {
                    self.type_hint()?;
                }
                if !self.eat_kw(Kw::In) {
                    return Err(self.unexpected("in"));
                }
                let iterable = self.expr()?;
                self.expect_punct(":")?;
                let body = self.block()?;
                Ok(Stmt {
                    kind: StmtKind::For {
                        var,
                        var_span,
                        iterable,
                        body,
                    },
                    span: start,
                })
            }
            Tok::Kw(Kw::Match) => {
                self.advance();
                let value = self.expr()?;
                self.expect_punct(":")?;
                self.expect_tok(&Tok::Newline, "↵")?;
                self.skip_newlines();
                if *self.peek() != Tok::Indent {
                    return Err(Diagnostic::new(ErrorKind::ExpectedIndent, self.span()));
                }
                self.advance();
                let mut arms = Vec::new();
                loop {
                    self.skip_newlines();
                    if matches!(self.peek(), Tok::Dedent | Tok::Eof) {
                        self.advance();
                        break;
                    }
                    let mut patterns = Vec::new();
                    loop {
                        if matches!(self.peek(), Tok::Ident(n) if n == "_") {
                            self.advance();
                            patterns.push(Pattern::Wildcard);
                        } else {
                            patterns.push(Pattern::Value(self.expr()?));
                        }
                        if !self.eat_punct(",") {
                            break;
                        }
                    }
                    self.expect_punct(":")?;
                    arms.push((patterns, self.block()?));
                }
                Ok(Stmt {
                    kind: StmtKind::Match { value, arms },
                    span: start,
                })
            }
            _ => {
                let stmt = self.simple_statement()?;
                self.end_of_statement()?;
                Ok(stmt)
            }
        }
    }

    /// A statement that fits on one line (no block).
    fn simple_statement(&mut self) -> R<Stmt> {
        self.operators = 0;
        let start = self.span();
        let kind = match self.peek().clone() {
            Tok::Kw(Kw::Var) | Tok::Kw(Kw::Const) => StmtKind::Var(self.var_decl()?),
            Tok::Kw(Kw::Pass) => {
                self.advance();
                StmtKind::Pass
            }
            Tok::Kw(Kw::Break) => {
                self.advance();
                StmtKind::Break
            }
            Tok::Kw(Kw::Continue) => {
                self.advance();
                StmtKind::Continue
            }
            Tok::Kw(Kw::Return) => {
                self.advance();
                if matches!(self.peek(), Tok::Newline | Tok::Eof | Tok::Dedent) {
                    StmtKind::Return(None)
                } else {
                    StmtKind::Return(Some(self.expr()?))
                }
            }
            Tok::Kw(k @ (Kw::If | Kw::While | Kw::For | Kw::Match | Kw::Func)) => {
                return Err(Diagnostic::new(
                    ErrorKind::Expected {
                        expected: "↵".into(),
                        found: k.as_str().into(),
                    },
                    start,
                ));
            }
            Tok::Kw(Kw::Elif) | Tok::Kw(Kw::Else) => {
                return Err(self.unexpected("if"));
            }
            _ => {
                let target = self.expr()?;
                let op = match self.peek() {
                    Tok::Punct("=") => Some(None),
                    Tok::Punct("+=") => Some(Some(BinOp::Add)),
                    Tok::Punct("-=") => Some(Some(BinOp::Sub)),
                    Tok::Punct("*=") => Some(Some(BinOp::Mul)),
                    Tok::Punct("/=") => Some(Some(BinOp::Div)),
                    Tok::Punct("%=") => Some(Some(BinOp::Mod)),
                    Tok::Punct("**=") => Some(Some(BinOp::Pow)),
                    _ => None,
                };
                match op {
                    Some(op) => {
                        if !matches!(
                            target.kind,
                            ExprKind::Ident(_) | ExprKind::Index { .. } | ExprKind::Attr { .. }
                        ) {
                            return Err(Diagnostic::new(
                                ErrorKind::InvalidAssignTarget,
                                target.span,
                            ));
                        }
                        self.advance();
                        let value = self.expr()?;
                        StmtKind::Assign { target, op, value }
                    }
                    None => StmtKind::Expr(target),
                }
            }
        };
        Ok(Stmt {
            kind,
            span: start.to(self.prev_span()),
        })
    }

    // ------------------------------------------------------------------ expressions

    fn expr(&mut self) -> R<Expr> {
        self.nested(Self::conditional)
    }

    fn conditional(&mut self) -> R<Expr> {
        let then = self.or()?;
        if self.is_kw(Kw::If) {
            self.advance();
            let cond = self.or()?;
            if !self.eat_kw(Kw::Else) {
                return Err(self.unexpected("else"));
            }
            let otherwise = self.expr()?;
            let span = then.span.to(otherwise.span);
            return Ok(Expr {
                kind: ExprKind::Ternary {
                    then: Box::new(then),
                    cond: Box::new(cond),
                    otherwise: Box::new(otherwise),
                },
                span,
            });
        }
        Ok(then)
    }

    fn binary(&mut self, op: BinOp, l: Expr, r: Expr) -> R<Expr> {
        self.count_operator()?;
        let span = l.span.to(r.span);
        Ok(Expr {
            kind: ExprKind::Binary(op, Box::new(l), Box::new(r)),
            span,
        })
    }

    fn or(&mut self) -> R<Expr> {
        let mut l = self.and()?;
        while self.eat_kw(Kw::Or) || self.eat_punct("||") {
            let r = self.and()?;
            l = self.binary(BinOp::Or, l, r)?;
        }
        Ok(l)
    }

    fn and(&mut self) -> R<Expr> {
        let mut l = self.not()?;
        while self.eat_kw(Kw::And) || self.eat_punct("&&") {
            let r = self.not()?;
            l = self.binary(BinOp::And, l, r)?;
        }
        Ok(l)
    }

    fn not(&mut self) -> R<Expr> {
        let start = self.span();
        if self.eat_kw(Kw::Not) || self.eat_punct("!") {
            let e = self.nested(Self::not)?;
            let span = start.to(e.span);
            return Ok(Expr {
                kind: ExprKind::Unary(UnOp::Not, Box::new(e)),
                span,
            });
        }
        self.membership()
    }

    fn membership(&mut self) -> R<Expr> {
        let mut l = self.comparison()?;
        loop {
            if self.eat_kw(Kw::In) {
                let r = self.comparison()?;
                l = self.binary(BinOp::In, l, r)?;
            } else if self.is_kw(Kw::Not) && *self.peek_at(1) == Tok::Kw(Kw::In) {
                self.advance();
                self.advance();
                let r = self.comparison()?;
                l = self.binary(BinOp::NotIn, l, r)?;
            } else {
                return Ok(l);
            }
        }
    }

    fn comparison(&mut self) -> R<Expr> {
        let mut l = self.additive()?;
        loop {
            let op = match self.peek() {
                Tok::Punct("==") => BinOp::Eq,
                Tok::Punct("!=") => BinOp::Ne,
                Tok::Punct("<") => BinOp::Lt,
                Tok::Punct("<=") => BinOp::Le,
                Tok::Punct(">") => BinOp::Gt,
                Tok::Punct(">=") => BinOp::Ge,
                _ => return Ok(l),
            };
            self.advance();
            let r = self.additive()?;
            l = self.binary(op, l, r)?;
        }
    }

    fn additive(&mut self) -> R<Expr> {
        let mut l = self.multiplicative()?;
        loop {
            let op = match self.peek() {
                Tok::Punct("+") => BinOp::Add,
                Tok::Punct("-") => BinOp::Sub,
                _ => return Ok(l),
            };
            self.advance();
            let r = self.multiplicative()?;
            l = self.binary(op, l, r)?;
        }
    }

    fn multiplicative(&mut self) -> R<Expr> {
        let mut l = self.unary()?;
        loop {
            let op = match self.peek() {
                Tok::Punct("*") => BinOp::Mul,
                Tok::Punct("/") => BinOp::Div,
                Tok::Punct("%") => BinOp::Mod,
                _ => return Ok(l),
            };
            self.advance();
            let r = self.unary()?;
            l = self.binary(op, l, r)?;
        }
    }

    fn unary(&mut self) -> R<Expr> {
        let start = self.span();
        let op = if self.eat_punct("-") {
            UnOp::Neg
        } else if self.eat_punct("+") {
            UnOp::Plus
        } else {
            return self.power();
        };
        let e = self.nested(Self::unary)?;
        let span = start.to(e.span);
        Ok(Expr {
            kind: ExprKind::Unary(op, Box::new(e)),
            span,
        })
    }

    fn power(&mut self) -> R<Expr> {
        let base = self.postfix()?;
        if self.eat_punct("**") {
            // Right-associative and tighter than unary minus: -2 ** 2 == -4.
            let exp = self.nested(Self::unary)?;
            return self.binary(BinOp::Pow, base, exp);
        }
        Ok(base)
    }

    fn args(&mut self) -> R<Vec<Expr>> {
        let mut args = Vec::new();
        while !self.is_punct(")") {
            args.push(self.expr()?);
            if !self.eat_punct(",") {
                break;
            }
        }
        self.expect_punct(")")?;
        Ok(args)
    }

    fn postfix(&mut self) -> R<Expr> {
        let mut e = self.primary()?;
        loop {
            if self.is_punct("(") || self.is_punct("[") || self.is_punct(".") {
                self.count_operator()?;
            }
            if self.eat_punct("(") {
                let ExprKind::Ident(name) = &e.kind else {
                    return Err(Diagnostic::new(
                        ErrorKind::Other("only named functions can be called".into()),
                        e.span,
                    ));
                };
                let name = name.clone();
                let args = self.args()?;
                e = Expr {
                    kind: ExprKind::Call { name, args },
                    span: e.span.to(self.prev_span()),
                };
            } else if self.eat_punct("[") {
                let index = self.expr()?;
                self.expect_punct("]")?;
                e = Expr {
                    span: e.span.to(self.prev_span()),
                    kind: ExprKind::Index {
                        object: Box::new(e),
                        index: Box::new(index),
                    },
                };
            } else if self.eat_punct(".") {
                let (name, _) = self.ident("nom")?;
                if self.eat_punct("(") {
                    let args = self.args()?;
                    e = Expr {
                        span: e.span.to(self.prev_span()),
                        kind: ExprKind::Method {
                            object: Box::new(e),
                            name,
                            args,
                        },
                    };
                } else {
                    e = Expr {
                        span: e.span.to(self.prev_span()),
                        kind: ExprKind::Attr {
                            object: Box::new(e),
                            name,
                        },
                    };
                }
            } else {
                return Ok(e);
            }
        }
    }

    fn primary(&mut self) -> R<Expr> {
        let start = self.span();
        let kind = match self.peek().clone() {
            Tok::Int(n) => {
                self.advance();
                ExprKind::Int(n)
            }
            Tok::Float(f) => {
                self.advance();
                ExprKind::Float(f)
            }
            Tok::Str(s) => {
                self.advance();
                ExprKind::Str(s)
            }
            Tok::Kw(Kw::True) => {
                self.advance();
                ExprKind::Bool(true)
            }
            Tok::Kw(Kw::False) => {
                self.advance();
                ExprKind::Bool(false)
            }
            Tok::Kw(Kw::Null) => {
                self.advance();
                ExprKind::Null
            }
            Tok::Ident(name) => {
                self.advance();
                ExprKind::Ident(name)
            }
            Tok::Punct("(") => {
                self.advance();
                let e = self.expr()?;
                self.expect_punct(")")?;
                return Ok(Expr {
                    kind: e.kind,
                    span: start.to(self.prev_span()),
                });
            }
            Tok::Punct("[") => {
                self.advance();
                let mut items = Vec::new();
                while !self.is_punct("]") {
                    items.push(self.expr()?);
                    if !self.eat_punct(",") {
                        break;
                    }
                }
                self.expect_punct("]")?;
                ExprKind::Array(items)
            }
            Tok::Punct("{") => {
                self.advance();
                let mut entries = Vec::new();
                while !self.is_punct("}") {
                    let key = self.expr()?;
                    // `{name = value}` (Lua style) is also valid GDScript: the key is a string.
                    let key = match (&key.kind, self.is_punct("=")) {
                        (ExprKind::Ident(n), true) => Expr {
                            kind: ExprKind::Str(n.clone()),
                            span: key.span,
                        },
                        _ => key,
                    };
                    if !self.eat_punct(":") && !self.eat_punct("=") {
                        return Err(self.unexpected(":"));
                    }
                    let value = self.expr()?;
                    entries.push((key, value));
                    if !self.eat_punct(",") {
                        break;
                    }
                }
                self.expect_punct("}")?;
                ExprKind::Dict(entries)
            }
            _ => return Err(self.unexpected("valeur")),
        };
        Ok(Expr {
            kind,
            span: start.to(self.prev_span()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(src: &str) -> Vec<Stmt> {
        let s = parse(src).expect("parses");
        s.funcs[0].body.clone()
    }

    #[test]
    fn script_structure() {
        let s = parse(
            "extends Node2D\n\nvar score := 0\nconst MAX = 3\n\nfunc add(a: int, b = 2) -> int:\n\treturn a + b\n\nfunc _ready():\n\tprint(add(1))\n",
        )
        .expect("parses");
        assert_eq!(s.extends.as_deref(), Some("Node2D"));
        assert_eq!(s.members.len(), 2);
        assert!(s.members[1].constant && s.members[0].infer);
        let add = s.func("add").expect("add");
        assert_eq!((add.params.len(), add.required_params()), (2, 1));
        assert_eq!(add.ret, Some(TypeHint::Int));
    }

    #[test]
    fn precedence() {
        let e = parse_expression("1 + 2 * 3 ** 2").expect("parses");
        let ExprKind::Binary(BinOp::Add, _, r) = e.kind else {
            panic!("+ at the top")
        };
        let ExprKind::Binary(BinOp::Mul, _, r) = r.kind else {
            panic!("* below")
        };
        assert!(matches!(r.kind, ExprKind::Binary(BinOp::Pow, _, _)));
        let e = parse_expression("-2 ** 2").expect("parses");
        assert!(matches!(e.kind, ExprKind::Unary(UnOp::Neg, _)));
        let e = parse_expression("not a and b or c").expect("parses");
        assert!(matches!(e.kind, ExprKind::Binary(BinOp::Or, _, _)));
        let e = parse_expression("x if a > 1 else y").expect("parses");
        assert!(matches!(e.kind, ExprKind::Ternary { .. }));
        let e = parse_expression("2 not in [1, 2]").expect("parses");
        assert!(matches!(e.kind, ExprKind::Binary(BinOp::NotIn, _, _)));
    }

    #[test]
    fn statements() {
        let b = body(
            "func f():\n\tvar a = [1, 2]\n\ta[0] += 3\n\tif a[0] > 2: print(\"big\")\n\telif true:\n\t\tpass\n\telse:\n\t\tpass\n\tfor i in range(3):\n\t\tcontinue\n\twhile false:\n\t\tbreak\n\tmatch a.size():\n\t\t1, 2:\n\t\t\tprint(\"few\")\n\t\t_:\n\t\t\tpass\n\treturn {\"k\": 1, v = 2}\n",
        );
        let kinds: Vec<&str> = b
            .iter()
            .map(|s| match s.kind {
                StmtKind::Var(_) => "var",
                StmtKind::Assign { .. } => "assign",
                StmtKind::If { .. } => "if",
                StmtKind::For { .. } => "for",
                StmtKind::While { .. } => "while",
                StmtKind::Match { .. } => "match",
                StmtKind::Return(_) => "return",
                _ => "?",
            })
            .collect();
        assert_eq!(
            kinds,
            ["var", "assign", "if", "for", "while", "match", "return"]
        );
    }

    #[test]
    fn errors_point_at_the_problem() {
        let e = parse("print(\"hello\")").expect_err("outside function");
        assert_eq!(e.kind, ErrorKind::StatementOutsideFunction);
        let e = parse("func f():\nprint(1)").expect_err("no indent");
        assert_eq!(e.kind, ErrorKind::ExpectedIndent);
        assert_eq!(e.span.line, 2);
        let e = parse("func f()\n\tpass").expect_err("missing colon");
        assert!(matches!(e.kind, ErrorKind::Expected { ref expected, .. } if expected == ":"));
        let e = parse("func f():\n\t1 = 2").expect_err("bad target");
        assert_eq!(e.kind, ErrorKind::InvalidAssignTarget);
        let e = parse("func f():\n\tprint(1\n").expect_err("unclosed");
        assert!(e.span.line >= 2);
    }
}
