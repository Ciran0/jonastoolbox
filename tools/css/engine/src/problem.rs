//! What is wrong in a student's code, in words a beginner understands.

/// A problem and its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Line, from 1.
    pub line: usize,
    /// What is wrong.
    pub kind: Kind,
}

/// The kinds of problem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// `<p>` without `</p>`.
    UnclosedTag(String),
    /// `</p>` without `<p>`.
    StrayEndTag(String),
    /// `<dvi>`.
    UnknownTag(String),
    /// `<div` without `>`.
    BrokenTag,
    /// A comment that never ends.
    UnclosedComment,
    /// `backgroud: red`, with the closest property.
    UnknownProperty(String, Option<&'static str>),
    /// A value the property does not accept.
    BadValue(String, String),
    /// `width: 200`.
    MissingUnit(String, String),
    /// Two declarations without `;` between them.
    MissingSemicolon,
    /// A rule without `}`.
    MissingBrace,
    /// `width 200px`.
    MissingColon(String),
    /// A selector that cannot be read.
    BadSelector(String),
    /// A selector that matches nothing.
    NoMatch(String),
    /// Valid, but not drawn by the corrector.
    Unsupported(String),
    /// Text in a drawing.
    TextIgnored,
    /// The page is too large or too slow to draw.
    TooHeavy,
}

impl Problem {
    /// Whether the code is wrong (otherwise it is a remark).
    pub fn is_error(&self) -> bool {
        !matches!(
            self.kind,
            Kind::Unsupported(_) | Kind::TextIgnored | Kind::NoMatch(_)
        )
    }

    /// The explanation, in French or English.
    pub fn message(&self, fr: bool) -> String {
        match (&self.kind, fr) {
            (Kind::UnclosedTag(t), true) => {
                format!("La balise <{t}> n'est pas fermée : ajoute </{t}>.")
            }
            (Kind::UnclosedTag(t), false) => {
                format!("The <{t}> tag is not closed: add </{t}>.")
            }
            (Kind::StrayEndTag(t), true) => {
                format!("</{t}> ferme une balise qui n'est pas ouverte.")
            }
            (Kind::StrayEndTag(t), false) => format!("</{t}> closes a tag that is not open."),
            (Kind::UnknownTag(t), true) => {
                format!("La balise <{t}> n'existe pas : vérifie l'orthographe.")
            }
            (Kind::UnknownTag(t), false) => {
                format!("There is no <{t}> tag: check the spelling.")
            }
            (Kind::BrokenTag, true) => "Cette balise n'est pas terminée : il manque « > ».".into(),
            (Kind::BrokenTag, false) => "This tag is not finished: \">\" is missing.".into(),
            (Kind::UnclosedComment, true) => "Ce commentaire n'est jamais fermé.".into(),
            (Kind::UnclosedComment, false) => "This comment is never closed.".into(),
            (Kind::UnknownProperty(p, None), true) => {
                format!("La propriété « {p} » n'existe pas.")
            }
            (Kind::UnknownProperty(p, None), false) => format!("There is no \"{p}\" property."),
            (Kind::UnknownProperty(p, Some(s)), true) => {
                format!("La propriété « {p} » n'existe pas. Voulais-tu écrire « {s} » ?")
            }
            (Kind::UnknownProperty(p, Some(s)), false) => {
                format!("There is no \"{p}\" property. Did you mean \"{s}\"?")
            }
            (Kind::BadValue(p, v), true) => {
                format!("« {v} » n'est pas une valeur possible pour « {p} ».")
            }
            (Kind::BadValue(p, v), false) => {
                format!("\"{v}\" is not a possible value for \"{p}\".")
            }
            (Kind::MissingUnit(p, v), true) => {
                format!("Il manque une unité dans « {p}: {v} » : écris par exemple 100px.")
            }
            (Kind::MissingUnit(p, v), false) => {
                format!("A unit is missing in \"{p}: {v}\": write 100px, for example.")
            }
            (Kind::MissingSemicolon, true) => {
                "Il manque un point-virgule « ; » à la fin de cette ligne.".into()
            }
            (Kind::MissingSemicolon, false) => {
                "A semicolon \";\" is missing at the end of this line.".into()
            }
            (Kind::MissingBrace, true) => {
                "Il manque l'accolade « } » qui ferme cette règle.".into()
            }
            (Kind::MissingBrace, false) => "The \"}\" that closes this rule is missing.".into(),
            (Kind::MissingColon(d), true) => {
                format!("Il manque les deux-points « : » dans « {d} ».")
            }
            (Kind::MissingColon(d), false) => format!("The colon \":\" is missing in \"{d}\"."),
            (Kind::BadSelector(s), true) => format!("Le sélecteur « {s} » est incorrect."),
            (Kind::BadSelector(s), false) => format!("The selector \"{s}\" is not correct."),
            (Kind::NoMatch(s), true) => {
                format!("Aucun élément de la page ne correspond à « {s} ».")
            }
            (Kind::NoMatch(s), false) => format!("No element of the page matches \"{s}\"."),
            (Kind::Unsupported(w), true) => {
                format!("« {w} » existe, mais le correcteur ne sait pas le dessiner.")
            }
            (Kind::Unsupported(w), false) => {
                format!("\"{w}\" exists, but the corrector cannot draw it.")
            }
            (Kind::TextIgnored, true) => "Le correcteur ne dessine pas le texte.".into(),
            (Kind::TextIgnored, false) => "The corrector does not draw text.".into(),
            (Kind::TooHeavy, true) => "Cette page est trop lourde à dessiner.".into(),
            (Kind::TooHeavy, false) => "This page is too heavy to draw.".into(),
        }
    }
}
