//! Errors of the interpreter, with friendly messages for beginners in French and English.
//!
//! Messages follow Godot's own wording where students will meet it later (e.g. "Invalid
//! operands 'String' and 'int' in operator '+'"), plus a hint of what to do.

use crate::lexer::Span;
use serde::{Deserialize, Serialize};

/// An error and where it happened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// What went wrong.
    pub kind: ErrorKind,
    /// Where.
    pub span: Span,
}

impl Diagnostic {
    /// Builds a diagnostic.
    pub fn new(kind: ErrorKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// The message, in French (`fr`) or English, prefixed with the line number.
    pub fn message(&self, fr: bool) -> String {
        let (line, colon) = if fr { ("Ligne", " :") } else { ("Line", ":") };
        format!("{line} {}{colon} {}", self.span.line, self.kind.message(fr))
    }

    /// Whether the error was found before running (syntax or names) rather than while
    /// running.
    pub fn is_static(&self) -> bool {
        self.kind.is_static()
    }
}

/// The kinds of error.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ErrorKind {
    // ---- Lexer
    /// A character that has no meaning in GDScript.
    UnexpectedChar(char),
    /// Tabs and spaces mixed in an indentation.
    MixedIndentation,
    /// A line is less indented than its block but not aligned with an outer block.
    BadDedent,
    /// A string without its closing quote.
    UnterminatedString,
    /// A malformed number.
    BadNumber,
    // ---- Parser
    /// Something else was expected here (`expected` is the code to show, e.g. `":"`).
    Expected {
        /// What was expected.
        expected: String,
        /// What was found.
        found: String,
    },
    /// A block (after `:`) must be indented.
    ExpectedIndent,
    /// An indented line where none was expected.
    UnexpectedIndent,
    /// Code outside any function (only declarations are allowed at the top of a script).
    StatementOutsideFunction,
    /// The left side of `=` cannot be assigned.
    InvalidAssignTarget,
    // ---- Analysis (before running)
    /// An unknown name; `suggestion` is a close known name.
    UndeclaredIdentifier {
        /// The name used.
        name: String,
        /// A known name that looks alike.
        suggestion: Option<String>,
    },
    /// An unknown function.
    UnknownFunction {
        /// The name used.
        name: String,
        /// A known name that looks alike.
        suggestion: Option<String>,
    },
    /// A name declared twice in the same scope.
    AlreadyDeclared(String),
    /// A function called with the wrong number of arguments.
    WrongArgCount {
        /// The function.
        name: String,
        /// Arguments expected (min).
        min: usize,
        /// Arguments expected (max).
        max: usize,
        /// Arguments given.
        given: usize,
    },
    /// Assignment to a constant.
    AssignToConstant(String),
    /// `break` or `continue` outside a loop.
    OutsideLoop(String),
    /// A variable used in its own initializer.
    UsedBeforeDeclared(String),
    // ---- Runtime
    /// An operator applied to values of the wrong types.
    InvalidOperands {
        /// The operator.
        op: String,
        /// Type of the left value.
        left: String,
        /// Type of the right value.
        right: String,
    },
    /// A unary operator on the wrong type.
    InvalidOperand {
        /// The operator.
        op: String,
        /// Type of the value.
        ty: String,
    },
    /// Division or modulo by zero.
    DivisionByZero,
    /// Index out of the array or string.
    IndexOutOfBounds {
        /// The index.
        index: i64,
        /// The size.
        size: usize,
    },
    /// Missing dictionary key.
    MissingKey(String),
    /// Indexing something that cannot be indexed.
    NotIndexable(String),
    /// A value of the wrong type assigned to a typed variable.
    TypeMismatch {
        /// The variable's type.
        expected: String,
        /// The value's type.
        found: String,
    },
    /// An argument of the wrong type for a built-in function or method.
    BadArgument {
        /// The function.
        name: String,
        /// What was given.
        found: String,
    },
    /// A method that does not exist on that type.
    UnknownMethod {
        /// The method.
        name: String,
        /// The type.
        ty: String,
    },
    /// A property that does not exist on that type.
    UnknownProperty {
        /// The property.
        name: String,
        /// The type.
        ty: String,
    },
    /// Iterating over something that is not a collection.
    NotIterable(String),
    /// The step budget ran out (probably an endless loop).
    TooManySteps,
    /// Too deep recursion.
    StackOverflow,
    /// The program handled too much data (see [`crate::meter`]).
    TooMuchMemory,
    /// An expression with too many levels or operators.
    ExpressionTooComplex,
    /// Any other error, with its message.
    Other(String),
}

impl ErrorKind {
    /// Whether this error is found before running.
    pub fn is_static(&self) -> bool {
        !matches!(
            self,
            ErrorKind::InvalidOperands { .. }
                | ErrorKind::InvalidOperand { .. }
                | ErrorKind::DivisionByZero
                | ErrorKind::IndexOutOfBounds { .. }
                | ErrorKind::MissingKey(_)
                | ErrorKind::NotIndexable(_)
                | ErrorKind::TypeMismatch { .. }
                | ErrorKind::BadArgument { .. }
                | ErrorKind::UnknownMethod { .. }
                | ErrorKind::UnknownProperty { .. }
                | ErrorKind::NotIterable(_)
                | ErrorKind::TooManySteps
                | ErrorKind::StackOverflow
                | ErrorKind::TooMuchMemory
                | ErrorKind::Other(_)
        )
    }

    /// The message in French (`fr`) or English.
    pub fn message(&self, fr: bool) -> String {
        let t = |f: String, e: String| if fr { f } else { e };
        match self {
            ErrorKind::UnexpectedChar(c) => t(
                format!("le caractère « {c} » n'a pas de sens ici."),
                format!("the character \"{c}\" has no meaning here."),
            ),
            ErrorKind::MixedIndentation => t(
                "l'indentation mélange tabulations et espaces. Utilise toujours la touche Tab.".into(),
                "the indentation mixes tabs and spaces. Always use the Tab key.".into(),
            ),
            ErrorKind::BadDedent => t(
                "cette ligne n'est alignée avec aucun bloc. Vérifie son indentation.".into(),
                "this line is not aligned with any block. Check its indentation.".into(),
            ),
            ErrorKind::UnterminatedString => t(
                "le texte n'est pas fermé : il manque un guillemet \".".into(),
                "the string is not closed: a quote \" is missing.".into(),
            ),
            ErrorKind::BadNumber => t("nombre mal écrit.".into(), "badly written number.".into()),
            ErrorKind::Expected { expected, found } => t(
                format!("« {expected} » attendu, mais trouvé « {found} »."),
                format!("expected \"{expected}\", found \"{found}\"."),
            ),
            ErrorKind::ExpectedIndent => t(
                "après « : », le bloc doit être indenté (décalé avec Tab).".into(),
                "after \":\", the block must be indented (shifted with Tab).".into(),
            ),
            ErrorKind::UnexpectedIndent => t(
                "cette ligne est indentée alors qu'aucun bloc ne commence ici.".into(),
                "this line is indented but no block starts here.".into(),
            ),
            ErrorKind::StatementOutsideFunction => t(
                "en GDScript, les instructions doivent être dans une fonction, par exemple dans « func _ready(): ».".into(),
                "in GDScript, instructions must be inside a function, for example in \"func _ready():\".".into(),
            ),
            ErrorKind::InvalidAssignTarget => t(
                "on ne peut pas donner une valeur à ce qui est à gauche du « = ».".into(),
                "the left side of \"=\" cannot receive a value.".into(),
            ),
            ErrorKind::UndeclaredIdentifier { name, suggestion } => {
                let hint = suggestion.as_ref().map(|s| {
                    t(
                        format!(" Voulais-tu écrire « {s} » ?"),
                        format!(" Did you mean \"{s}\"?"),
                    )
                });
                t(
                    format!(
                        "« {name} » n'est pas déclaré. Déclare-le avec « var {name} = … » avant de l'utiliser.{}",
                        hint.clone().unwrap_or_default()
                    ),
                    format!(
                        "identifier \"{name}\" not declared in the current scope. Declare it with \"var {name} = …\" before using it.{}",
                        hint.unwrap_or_default()
                    ),
                )
            }
            ErrorKind::UnknownFunction { name, suggestion } => {
                let hint = suggestion.as_ref().map(|s| {
                    t(
                        format!(" Voulais-tu écrire « {s} » ?"),
                        format!(" Did you mean \"{s}\"?"),
                    )
                });
                t(
                    format!("la fonction « {name}() » n'existe pas.{}", hint.clone().unwrap_or_default()),
                    format!("function \"{name}()\" not found.{}", hint.unwrap_or_default()),
                )
            }
            ErrorKind::AlreadyDeclared(name) => t(
                format!("« {name} » est déjà déclaré ici. Pour changer sa valeur, écris « {name} = … » sans « var »."),
                format!("\"{name}\" is already declared here. To change its value, write \"{name} = …\" without \"var\"."),
            ),
            ErrorKind::WrongArgCount { name, min, max, given } => {
                let expected = if min == max {
                    min.to_string()
                } else {
                    format!("{min}–{max}")
                };
                t(
                    format!("« {name}() » attend {expected} argument(s), mais en a reçu {given}."),
                    format!("\"{name}()\" expects {expected} argument(s) but received {given}."),
                )
            }
            ErrorKind::AssignToConstant(name) => t(
                format!("« {name} » est une constante : sa valeur ne peut pas changer."),
                format!("\"{name}\" is a constant: its value cannot change."),
            ),
            ErrorKind::OutsideLoop(word) => t(
                format!("« {word} » ne peut être utilisé que dans une boucle."),
                format!("\"{word}\" can only be used inside a loop."),
            ),
            ErrorKind::UsedBeforeDeclared(name) => t(
                format!("« {name} » est utilisé avant d'avoir reçu une valeur."),
                format!("\"{name}\" is used before it has a value."),
            ),
            ErrorKind::InvalidOperands { op, left, right } => {
                let hint = if op == "+" && (left == "String") != (right == "String") {
                    t(
                        " Pour coller un nombre à un texte, convertis-le avec str().".into(),
                        " To join a number to a string, convert it with str().".into(),
                    )
                } else {
                    String::new()
                };
                t(
                    format!("impossible de faire « {left} {op} {right} » (opérandes invalides).{hint}"),
                    format!("invalid operands '{left}' and '{right}' in operator '{op}'.{hint}"),
                )
            }
            ErrorKind::InvalidOperand { op, ty } => t(
                format!("impossible d'appliquer « {op} » à une valeur de type {ty}."),
                format!("invalid operand of type '{ty}' for operator '{op}'."),
            ),
            ErrorKind::DivisionByZero => t("division par zéro.".into(), "division by zero.".into()),
            ErrorKind::IndexOutOfBounds { index, size } => t(
                format!("l'indice {index} est en dehors du tableau (taille {size} : indices de 0 à {}).", size.saturating_sub(1)),
                format!("out of bounds get index '{index}' (size {size}: indices 0 to {}).", size.saturating_sub(1)),
            ),
            ErrorKind::MissingKey(key) => t(
                format!("la clé {key} n'existe pas dans le dictionnaire."),
                format!("invalid access to key {key}: it does not exist in the dictionary."),
            ),
            ErrorKind::NotIndexable(ty) => t(
                format!("on ne peut pas utiliser [ ] sur une valeur de type {ty}."),
                format!("cannot use [ ] on a value of type '{ty}'."),
            ),
            ErrorKind::TypeMismatch { expected, found } => t(
                format!("impossible de mettre une valeur de type {found} dans une variable de type {expected}."),
                format!("trying to assign value of type '{found}' to a variable of type '{expected}'."),
            ),
            ErrorKind::BadArgument { name, found } => t(
                format!("« {name}() » ne peut pas recevoir une valeur de type {found}."),
                format!("invalid argument of type '{found}' for \"{name}()\"."),
            ),
            ErrorKind::UnknownMethod { name, ty } => t(
                format!("le type {ty} n'a pas de méthode « {name}() »."),
                format!("invalid call: nonexistent function '{name}' in base '{ty}'."),
            ),
            ErrorKind::UnknownProperty { name, ty } => t(
                format!("le type {ty} n'a pas de propriété « {name} »."),
                format!("invalid access to property '{name}' on a base of type '{ty}'."),
            ),
            ErrorKind::NotIterable(ty) => t(
                format!("« for » ne peut pas parcourir une valeur de type {ty}."),
                format!("unable to iterate on a value of type '{ty}'."),
            ),
            ErrorKind::TooManySteps => t(
                "le programme a fait trop d'étapes : y a-t-il une boucle qui ne s'arrête jamais ?".into(),
                "the program took too many steps: is there a loop that never ends?".into(),
            ),
            ErrorKind::StackOverflow => t(
                "trop d'appels de fonctions imbriqués : une fonction s'appelle-t-elle sans fin ?".into(),
                "stack overflow: does a function call itself endlessly?".into(),
            ),
            ErrorKind::TooMuchMemory => t(
                "le programme manipule trop de données : un texte ou un tableau grandit-il sans fin ?".into(),
                "the program handles too much data: does a string or an array grow endlessly?".into(),
            ),
            ErrorKind::ExpressionTooComplex => t(
                "cette expression est trop longue : découpe-la en plusieurs lignes".into(),
                "this expression is too long: split it into several lines".into(),
            ),
            ErrorKind::Other(msg) => msg.clone(),
        }
    }
}

/// The closest name to `name` among `candidates`, if close enough to be a typo.
pub fn suggest<'a>(name: &str, candidates: impl Iterator<Item = &'a str>) -> Option<String> {
    let limit = match name.chars().count() {
        0..=3 => 1,
        4..=7 => 2,
        _ => 3,
    };
    candidates
        .filter(|c| *c != name)
        .map(|c| (distance(name, c), c))
        .filter(|(d, _)| *d <= limit)
        .min()
        .map(|(_, c)| c.to_string())
}

/// Levenshtein distance between two words.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            cur.push((prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggestions_find_typos_only() {
        let names = ["print", "range", "len", "score"];
        assert_eq!(
            suggest("pritn", names.into_iter()).as_deref(),
            Some("print")
        );
        assert_eq!(suggest("scor", names.into_iter()).as_deref(), Some("score"));
        assert_eq!(suggest("banana", names.into_iter()), None);
    }

    #[test]
    fn messages_in_both_languages() {
        let d = Diagnostic::new(
            ErrorKind::InvalidOperands {
                op: "+".into(),
                left: "String".into(),
                right: "int".into(),
            },
            Span {
                line: 3,
                ..Span::default()
            },
        );
        assert!(d.message(true).starts_with("Ligne 3 : "));
        assert!(d.message(true).contains("str()"));
        assert!(
            d.message(false)
                .starts_with("Line 3: invalid operands 'String' and 'int'")
        );
        assert!(!d.is_static());
    }
}
