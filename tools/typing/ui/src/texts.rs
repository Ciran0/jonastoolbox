//! Dactylo's interface texts, one `const` per language. A missing text is a compile error.

// Each field is a UI string whose name says where it is shown; the values are the docs.
#![allow(missing_docs)]

use jt_tool_api::Lang;
use jt_typing_engine::{Finger, Lesson, LessonKind};

/// All texts of the tool.
pub struct Texts {
    pub intro: &'static str,
    pub lessons_passed: &'static str,
    pub level: &'static str,
    pub wpm: &'static str,
    pub accuracy: &'static str,
    pub errors: &'static str,
    pub locked: &'static str,
    pub continue_at: &'static str,
    pub back: &'static str,
    pub restart: &'static str,
    pub next: &'static str,
    pub start_hint: &'static str,
    pub home_hint: &'static str,
    pub finger: &'static str,
    pub saving: &'static str,
    pub passed: &'static str,
    pub failed: &'static str,
    pub star_rules: &'static str,
    pub loading: &'static str,
    // Teacher view
    pub stats_title: &'static str,
    pub col_student: &'static str,
    pub col_current: &'static str,
    pub col_passed: &'static str,
    pub col_wpm: &'static str,
    pub col_accuracy: &'static str,
    pub col_best: &'static str,
    pub col_time: &'static str,
    pub col_last: &'static str,
    pub finished: &'static str,
    pub never: &'static str,
    pub recent_note: &'static str,
    pub detail_title: &'static str,
    pub col_lesson: &'static str,
    pub col_stars: &'static str,
    pub col_attempts: &'static str,
    pub missed_title: &'static str,
    pub missed_none: &'static str,
    pub no_students: &'static str,
    pub click_hint: &'static str,
    pub space: &'static str,
    // Speed test
    pub tab_lessons: &'static str,
    pub tab_speed: &'static str,
    pub speed_time: &'static str,
    pub speed_words: &'static str,
    pub speed_quote: &'static str,
    pub speed_custom: &'static str,
    pub seconds: &'static str,
    pub words_unit: &'static str,
    pub quote_short: &'static str,
    pub quote_medium: &'static str,
    pub quote_long: &'static str,
    pub speed_hint: &'static str,
    pub speed_new: &'static str,
    pub speed_raw: &'static str,
    pub speed_duration: &'static str,
    pub speed_record: &'static str,
    pub speed_retry: &'static str,
    pub my_tests: &'static str,
    pub no_tests: &'static str,
    pub col_date: &'static str,
    pub col_test: &'static str,
    pub col_tests: &'static str,
    pub col_test_best: &'static str,
    pub tests_title: &'static str,
    pub speed_note: &'static str,
}

/// French (default).
pub const FR: Texts = Texts {
    intro: "Apprends à taper avec tes dix doigts, sans regarder le clavier. Chaque leçon ajoute quelques touches.",
    lessons_passed: "Leçons réussies :",
    level: "Niveau actuel :",
    wpm: "MPM",
    accuracy: "Précision",
    errors: "Erreurs",
    locked: "Réussis la leçon précédente pour débloquer celle-ci.",
    continue_at: "Continuer : leçon",
    back: "← Leçons",
    restart: "Recommencer",
    next: "Leçon suivante →",
    start_hint: "Commence à taper quand tu es prêt·e : le chrono démarre à la première touche.",
    home_hint: "Pose les index sur F et J (les petites bosses), les autres doigts à côté : Q S D F — J K L M.",
    finger: "Doigt :",
    saving: "Enregistrement…",
    passed: "Leçon réussie !",
    failed: "Pas encore : il faut au moins 85 % de précision. Prends ton temps, la vitesse viendra.",
    star_rules: "★ réussie (85 %) · ★ précision 95 % · ★ vitesse",
    loading: "Chargement…",
    stats_title: "Dactylo : statistiques de la classe",
    col_student: "Élève",
    col_current: "Leçon en cours",
    col_passed: "Réussies",
    col_wpm: "MPM",
    col_accuracy: "Précision",
    col_best: "Meilleur MPM",
    col_time: "Temps",
    col_last: "Dernière séance",
    finished: "Cours terminé",
    never: "jamais",
    recent_note: "MPM et précision : moyenne des 10 dernières tentatives de leçon. MPM = mots par minute (1 mot = 5 caractères).",
    detail_title: "Détail :",
    col_lesson: "Leçon",
    col_stars: "Étoiles",
    col_attempts: "Essais",
    missed_title: "Touches à travailler",
    missed_none: "Aucune erreur enregistrée.",
    no_students: "Aucun élève dans cette classe.",
    click_hint: "Clique sur un élève pour voir le détail.",
    space: "espace",
    tab_lessons: "Leçons",
    tab_speed: "Test de vitesse",
    speed_time: "Temps",
    speed_words: "Mots",
    speed_quote: "Citation",
    speed_custom: "Autre :",
    seconds: "s",
    words_unit: "mots",
    quote_short: "Courte",
    quote_medium: "Moyenne",
    quote_long: "Longue",
    speed_hint: "Tape pour commencer : le chrono démarre à la première touche. Une faute ne bloque pas : corrige-la avec Retour arrière ou continue. Espace passe au mot suivant, Échap change de texte.",
    speed_new: "Nouveau test",
    speed_raw: "Brut",
    speed_duration: "Durée",
    speed_record: "Nouveau record !",
    speed_retry: "Réessayer",
    my_tests: "Mes derniers tests",
    no_tests: "Aucun test pour l'instant.",
    col_date: "Date",
    col_test: "Test",
    col_tests: "Tests",
    col_test_best: "Record au test",
    tests_title: "Tests de vitesse",
    speed_note: "MPM : seuls les mots justes comptent. Brut : tout ce qui est tapé. Une faute corrigée compte dans la précision.",
};

/// English.
pub const EN: Texts = Texts {
    intro: "Learn to type with all ten fingers, without looking at the keyboard. Each lesson adds a few keys.",
    lessons_passed: "Lessons passed:",
    level: "Current level:",
    wpm: "WPM",
    accuracy: "Accuracy",
    errors: "Errors",
    locked: "Pass the previous lesson to unlock this one.",
    continue_at: "Continue: lesson",
    back: "← Lessons",
    restart: "Try again",
    next: "Next lesson →",
    start_hint: "Start typing when you are ready: the timer starts with the first key.",
    home_hint: "Put your index fingers on F and J (the small bumps), the other fingers next to them: Q S D F — J K L M.",
    finger: "Finger:",
    saving: "Saving…",
    passed: "Lesson passed!",
    failed: "Not yet: you need at least 85% accuracy. Take your time, speed will come.",
    star_rules: "★ passed (85%) · ★ 95% accuracy · ★ speed",
    loading: "Loading…",
    stats_title: "Dactylo: class statistics",
    col_student: "Student",
    col_current: "Current lesson",
    col_passed: "Passed",
    col_wpm: "WPM",
    col_accuracy: "Accuracy",
    col_best: "Best WPM",
    col_time: "Time",
    col_last: "Last session",
    finished: "Course finished",
    never: "never",
    recent_note: "WPM and accuracy: mean of the last 10 lesson attempts. WPM = words per minute (1 word = 5 characters).",
    detail_title: "Details:",
    col_lesson: "Lesson",
    col_stars: "Stars",
    col_attempts: "Attempts",
    missed_title: "Keys to work on",
    missed_none: "No mistakes recorded.",
    no_students: "No students in this class.",
    click_hint: "Click a student to see the details.",
    space: "space",
    tab_lessons: "Lessons",
    tab_speed: "Speed test",
    speed_time: "Time",
    speed_words: "Words",
    speed_quote: "Quotation",
    speed_custom: "Other:",
    seconds: "s",
    words_unit: "words",
    quote_short: "Short",
    quote_medium: "Medium",
    quote_long: "Long",
    speed_hint: "Type to start: the timer starts with the first key. A mistake does not stop you: fix it with Backspace or go on. Space goes to the next word, Escape changes the text.",
    speed_new: "New test",
    speed_raw: "Raw",
    speed_duration: "Duration",
    speed_record: "New best!",
    speed_retry: "Retry",
    my_tests: "My latest tests",
    no_tests: "No tests yet.",
    col_date: "Date",
    col_test: "Test",
    col_tests: "Tests",
    col_test_best: "Best test",
    tests_title: "Speed tests",
    speed_note: "WPM: only words typed right count. Raw: everything typed. A corrected mistake still counts in the accuracy.",
};

/// The texts for a language.
pub fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

/// Name of a unit.
pub fn unit_name(id: &str, lang: Lang) -> &'static str {
    let fr = lang == Lang::Fr;
    match id {
        "home" => {
            if fr {
                "Rangée de repos"
            } else {
                "Home row"
            }
        }
        "top" => {
            if fr {
                "Rangée du haut"
            } else {
                "Top row"
            }
        }
        "bottom" => {
            if fr {
                "Rangée du bas"
            } else {
                "Bottom row"
            }
        }
        "capitals" => {
            if fr {
                "Majuscules et ponctuation"
            } else {
                "Capitals and punctuation"
            }
        }
        "accents" => "Accents", // same word in both languages
        "digits" => {
            if fr {
                "Chiffres et symboles"
            } else {
                "Digits and symbols"
            }
        }
        "texts" => {
            if fr {
                "Textes"
            } else {
                "Texts"
            }
        }
        _ => "",
    }
}

/// Title of a lesson, built from its kind and new keys.
pub fn lesson_title(lesson: &Lesson, number: usize, lang: Lang) -> String {
    let fr = lang == Lang::Fr;
    match lesson.kind {
        LessonKind::NewKeys => {
            let keys: Vec<String> = lesson
                .new_keys
                .chars()
                .filter(|c| *c != ' ')
                .map(|c| c.to_string())
                .collect();
            let keys = if keys.len() > 8 {
                format!("{} … {}", keys[0], keys[keys.len() - 1])
            } else {
                keys.join(" ")
            };
            format!("{number}. {} {keys}", if fr { "Touches" } else { "Keys" })
        }
        LessonKind::Practice => {
            format!("{number}. {}", if fr { "Entraînement" } else { "Practice" })
        }
        LessonKind::Text => format!("{number}. {}", if fr { "Texte" } else { "Text" }),
    }
}

/// Name of a finger.
pub fn finger_name(finger: Finger, lang: Lang) -> &'static str {
    let fr = lang == Lang::Fr;
    match finger {
        Finger::LeftPinky => {
            if fr {
                "auriculaire gauche"
            } else {
                "left little finger"
            }
        }
        Finger::LeftRing => {
            if fr {
                "annulaire gauche"
            } else {
                "left ring finger"
            }
        }
        Finger::LeftMiddle => {
            if fr {
                "majeur gauche"
            } else {
                "left middle finger"
            }
        }
        Finger::LeftIndex => {
            if fr {
                "index gauche"
            } else {
                "left index finger"
            }
        }
        Finger::Thumb => {
            if fr {
                "pouce"
            } else {
                "thumb"
            }
        }
        Finger::RightIndex => {
            if fr {
                "index droit"
            } else {
                "right index finger"
            }
        }
        Finger::RightMiddle => {
            if fr {
                "majeur droit"
            } else {
                "right middle finger"
            }
        }
        Finger::RightRing => {
            if fr {
                "annulaire droit"
            } else {
                "right ring finger"
            }
        }
        Finger::RightPinky => {
            if fr {
                "auriculaire droit"
            } else {
                "right little finger"
            }
        }
    }
}

/// Formats a duration in milliseconds as `1 h 05` or `12 min`.
pub fn format_duration(ms: u64) -> String {
    let minutes = ms / 60_000;
    if ms > 0 && minutes == 0 {
        return "< 1 min".into();
    }
    if minutes >= 60 {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

/// Three stars, filled up to `n`.
pub fn star_string(n: u8) -> String {
    (0..3).map(|i| if i < n { '★' } else { '☆' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_typing_engine::LESSONS;

    #[test]
    fn titles_and_formats() {
        assert_eq!(lesson_title(&LESSONS[0], 1, Lang::Fr), "1. Touches f j");
        let capitals = jt_typing_engine::lesson("capitals").expect("exists");
        assert_eq!(lesson_title(capitals, 18, Lang::En), "18. Keys A … Z");
        assert_eq!(format_duration(125 * 60_000), "2 h 05");
        assert_eq!(format_duration(90_000), "1 min");
        assert_eq!(format_duration(14_000), "< 1 min");
        assert_eq!(format_duration(0), "0 min");
        assert_eq!(star_string(2), "★★☆");
        for u in jt_typing_engine::UNITS {
            assert!(
                !unit_name(u.id, Lang::Fr).is_empty(),
                "unit {} has no name",
                u.id
            );
        }
    }
}
