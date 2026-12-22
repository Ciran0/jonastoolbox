//! The syntax tree produced by the parser.

use crate::lexer::Span;

/// A whole script: member variables, constants and functions.
#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    /// `extends Node2D`, if present (accepted, not used).
    pub extends: Option<String>,
    /// Member variables and constants, in order.
    pub members: Vec<VarDecl>,
    /// Functions, in order.
    pub funcs: Vec<Func>,
}

impl Script {
    /// The function named `name`.
    pub fn func(&self, name: &str) -> Option<&Func> {
        self.funcs.iter().find(|f| f.name == name)
    }
}

/// A type annotation, e.g. `: int`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeHint {
    /// `int`
    Int,
    /// `float`
    Float,
    /// `bool`
    Bool,
    /// `String`
    String,
    /// `Array` or `Array[T]`
    Array,
    /// `Dictionary`
    Dictionary,
    /// `Vector2`
    Vector2,
    /// `void` (return type only)
    Void,
    /// `Variant` or a type the interpreter does not check (e.g. `Node2D`).
    Any(String),
}

impl TypeHint {
    /// Parses a type name.
    pub fn from_name(name: &str) -> TypeHint {
        match name {
            "int" => TypeHint::Int,
            "float" => TypeHint::Float,
            "bool" => TypeHint::Bool,
            "String" => TypeHint::String,
            "Array" => TypeHint::Array,
            "Dictionary" => TypeHint::Dictionary,
            "Vector2" => TypeHint::Vector2,
            "void" => TypeHint::Void,
            other => TypeHint::Any(other.to_string()),
        }
    }
}

/// `var` or `const` declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    /// The name.
    pub name: String,
    /// Where the name is.
    pub span: Span,
    /// Declared type.
    pub ty: Option<TypeHint>,
    /// `:=`: the type is the initial value's.
    pub infer: bool,
    /// Initial value.
    pub value: Option<Expr>,
    /// `const` rather than `var`.
    pub constant: bool,
}

/// A function parameter.
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    /// The name.
    pub name: String,
    /// Where the name is.
    pub span: Span,
    /// Declared type.
    pub ty: Option<TypeHint>,
    /// Default value.
    pub default: Option<Expr>,
}

/// A function.
#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    /// The name.
    pub name: String,
    /// Where the name is.
    pub span: Span,
    /// Parameters.
    pub params: Vec<Param>,
    /// Declared return type.
    pub ret: Option<TypeHint>,
    /// The body.
    pub body: Vec<Stmt>,
}

impl Func {
    /// Number of parameters without a default value.
    pub fn required_params(&self) -> usize {
        self.params.iter().filter(|p| p.default.is_none()).count()
    }
}

/// A statement and its position.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// The statement.
    pub kind: StmtKind,
    /// Where it is.
    pub span: Span,
}

/// The statements.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// A local `var` or `const`.
    Var(VarDecl),
    /// `target = value` or `target op= value`.
    Assign {
        /// Variable, `a[i]` or `a.b`.
        target: Expr,
        /// `Some(op)` for `+=` and friends.
        op: Option<BinOp>,
        /// The value.
        value: Expr,
    },
    /// An expression evaluated for its effect (usually a call).
    Expr(Expr),
    /// `if` / `elif` / `else`.
    If {
        /// Conditions and blocks, in order (`if` then each `elif`).
        branches: Vec<(Expr, Vec<Stmt>)>,
        /// The `else` block.
        otherwise: Option<Vec<Stmt>>,
    },
    /// `while cond:`
    While {
        /// The condition.
        cond: Expr,
        /// The body.
        body: Vec<Stmt>,
    },
    /// `for var in iterable:`
    For {
        /// Loop variable.
        var: String,
        /// Where the loop variable is.
        var_span: Span,
        /// What is iterated.
        iterable: Expr,
        /// The body.
        body: Vec<Stmt>,
    },
    /// `match value:` with literal patterns.
    Match {
        /// The value matched.
        value: Expr,
        /// Patterns (alternatives) and blocks.
        arms: Vec<(Vec<Pattern>, Vec<Stmt>)>,
    },
    /// `break`
    Break,
    /// `continue`
    Continue,
    /// `pass`
    Pass,
    /// `return` with an optional value.
    Return(Option<Expr>),
}

/// A `match` pattern.
#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    /// A constant expression (literal or constant name).
    Value(Expr),
    /// `_`: matches anything.
    Wildcard,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)] // the names say it
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    In,
    NotIn,
}

impl BinOp {
    /// The operator as written.
    pub fn symbol(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Mod => "%",
            BinOp::Pow => "**",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            BinOp::And => "and",
            BinOp::Or => "or",
            BinOp::In => "in",
            BinOp::NotIn => "not in",
        }
    }
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// `-x`
    Neg,
    /// `+x`
    Plus,
    /// `not x` / `!x`
    Not,
}

/// An expression and its position.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// The expression.
    pub kind: ExprKind,
    /// Where it is.
    pub span: Span,
}

/// The expressions.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A float.
    Float(f64),
    /// A string.
    Str(String),
    /// A name.
    Ident(String),
    /// `[a, b]`
    Array(Vec<Expr>),
    /// `{k: v}`
    Dict(Vec<(Expr, Expr)>),
    /// Unary operation.
    Unary(UnOp, Box<Expr>),
    /// Binary operation.
    Binary(BinOp, Box<Expr>, Box<Expr>),
    /// `a if cond else b`
    Ternary {
        /// Value when true.
        then: Box<Expr>,
        /// The condition.
        cond: Box<Expr>,
        /// Value when false.
        otherwise: Box<Expr>,
    },
    /// `name(args)`: a built-in, host or script function.
    Call {
        /// Function name.
        name: String,
        /// Arguments.
        args: Vec<Expr>,
    },
    /// `object.name(args)`
    Method {
        /// The object.
        object: Box<Expr>,
        /// Method name.
        name: String,
        /// Arguments.
        args: Vec<Expr>,
    },
    /// `object[index]`
    Index {
        /// The collection.
        object: Box<Expr>,
        /// The index or key.
        index: Box<Expr>,
    },
    /// `object.name`
    Attr {
        /// The object.
        object: Box<Expr>,
        /// Property name.
        name: String,
    },
}
