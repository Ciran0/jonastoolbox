//! The Dactylo course: units of short lessons, from the home row to real texts.
//!
//! Each lesson introduces at most a few new keys and only uses keys introduced before it —
//! a test checks this, and that every character can be typed on the layout. Lesson texts
//! are fixed (no randomness), so the server can recompute any attempt.
//!
//! **Lesson ids are stored with every attempt: never change or reuse one.** To reorder or
//! insert lessons, move entries; to retire one, remove it (old attempts are then ignored).
//!
//! The text is the only language-dependent part (French words, since the students are
//! French-speaking); titles are built by the UI from [`LessonKind`] and the new keys.

use crate::session::Stats;

/// A group of lessons shown together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    /// Stable id; the UI translates it into a name.
    pub id: &'static str,
}

/// The units, in order.
pub static UNITS: &[Unit] = &[
    Unit { id: "home" },
    Unit { id: "top" },
    Unit { id: "bottom" },
    Unit { id: "capitals" },
    Unit { id: "accents" },
    Unit { id: "digits" },
    Unit { id: "texts" },
];

/// What a lesson is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonKind {
    /// Learn the keys in [`Lesson::new_keys`].
    NewKeys,
    /// Practise the keys of the unit with words or sentences.
    Practice,
    /// A real text.
    Text,
}

/// One lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lesson {
    /// Stable id, stored with each attempt. Never change it.
    pub id: &'static str,
    /// Id of its [`Unit`].
    pub unit: &'static str,
    /// What the lesson is about.
    pub kind: LessonKind,
    /// The characters this lesson introduces (empty for practice and texts).
    pub new_keys: &'static str,
    /// The text to type.
    pub text: &'static str,
    /// Words per minute needed for the speed star.
    pub target_wpm: u32,
}

const fn new(
    id: &'static str,
    unit: &'static str,
    keys: &'static str,
    wpm: u32,
    text: &'static str,
) -> Lesson {
    Lesson {
        id,
        unit,
        kind: LessonKind::NewKeys,
        new_keys: keys,
        text,
        target_wpm: wpm,
    }
}

const fn practice(id: &'static str, unit: &'static str, wpm: u32, text: &'static str) -> Lesson {
    Lesson {
        id,
        unit,
        kind: LessonKind::Practice,
        new_keys: "",
        text,
        target_wpm: wpm,
    }
}

const fn text(id: &'static str, wpm: u32, text: &'static str) -> Lesson {
    Lesson {
        id,
        unit: "texts",
        kind: LessonKind::Text,
        new_keys: "",
        text,
        target_wpm: wpm,
    }
}

/// Every lesson, in course order.
pub static LESSONS: &[Lesson] = &[
    // Home row: fingers rest on q s d f — j k l m, thumbs on the space bar.
    new(
        "fj",
        "home",
        "fj ",
        8,
        "fff jjj fff jjj fj fj jf jf ffj jjf fjf jfj fj jf fjjf jffj ff jj fj jf",
    ),
    new(
        "dk",
        "home",
        "dk",
        8,
        "ddd kkk ddd kkk dk dk kd kd dfk kjd fdk jkd dkf kdj fkdj jdkf dk kd fd jk",
    ),
    new(
        "sl",
        "home",
        "sl",
        8,
        "sss lll sss lll sl sl ls ls sdf lkj fds jkl sld lsk fls jsd sdfl lkjs sl ls",
    ),
    new(
        "qm",
        "home",
        "qm",
        8,
        "qqq mmm qqq mmm qm qm mq mq qsdf jklm fdsq mlkj qsm mlq dqm kmq qm mq fq jm",
    ),
    new(
        "gh",
        "home",
        "gh",
        8,
        "ggg hhh ggg hhh gh gh hg hg fgf jhj fgh jhg dgh khg sgh lhg fghj hgfd gh hg",
    ),
    practice(
        "home-review",
        "home",
        10,
        "qsdf jklm qsdf jklm gh hg fg hj dfg hjk sdfg hjkl qsdfg hjklm fj dk sl qm gh jf kd ls mq hg",
    ),
    // Top row
    new(
        "ei",
        "top",
        "ei",
        10,
        "eee iii eee iii ei ie je le de se me il ils elle fil fille sel miel mille lisse glisse",
    ),
    new(
        "ru",
        "top",
        "ru",
        10,
        "rrr uuu rrr uuu ru ur rue sur dur jus mur lui rire ruse rude juge rugir fuir lire dire suis",
    ),
    new(
        "ap",
        "top",
        "ap",
        10,
        "aaa ppp aaa ppp ap pa la sa ma papa par pas page pile pale palme appel salle grappe parfum mardi",
    ),
    new(
        "ty",
        "top",
        "ty",
        10,
        "ttt yyy ttt yyy ty yt tu te ta tes tard tapis tulipe type style lys pyjama trapu partir muet",
    ),
    new(
        "zo",
        "top",
        "zo",
        10,
        "zzz ooo zzz ooo zo oz zoo rose orage mot pot sol dos gros zeste pizza horloge total",
    ),
    practice(
        "top-words",
        "top",
        12,
        "ma tortue dort sur la paille la mer est grise et froide ta soeur joue au foot papa a mis la photo sur le mur",
    ),
    // Bottom row
    new(
        "vn",
        "bottom",
        "vn",
        12,
        "vvv nnn vvv nnn vn nv va vu ni na vin vent nez vie lune neige navire venir devoir avion",
    ),
    new(
        "cb",
        "bottom",
        "cb",
        12,
        "ccc bbb ccc bbb cb bc ce ci bu bas bon cube cabane bonbon cerise balcon robe sac",
    ),
    new(
        "wx",
        "bottom",
        "wx",
        12,
        "www xxx www xxx wx xw kiwi wagon taxi deux six boxe luxe wifi exact texte",
    ),
    new(
        "comma",
        "bottom",
        ",;:",
        12,
        "un, deux, trois; quatre, cinq: six, sept; huit, neuf, dix: le sac, la robe; un chat: un chien",
    ),
    practice(
        "bottom-sentences",
        "bottom",
        14,
        "le chat noir dort sous la table, le chien joue dans le jardin; un oiseau chante sur la branche, le vent souffle doucement",
    ),
    // Capitals (Shift with the other hand) and sentence punctuation
    new(
        "capitals",
        "capitals",
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        12,
        "Anna Bruno Clara David Emma Felix Gaston Hugo Ines Jules Karim Louise Martin Nora Oscar Paul Quentin Rose Sarah Tom Ugo Victor William Xavier Yasmine Zoe",
    ),
    new(
        "period",
        "capitals",
        ".?!",
        14,
        "Bonjour. Tu viens? Oui! Le bus arrive. Il est en retard? Non! Il arrive. Vite, on y va!",
    ),
    practice(
        "sentences",
        "capitals",
        15,
        "Le matin, Lucas prend le bus. Il arrive vers huit heures. Son ami Tom attend devant la porte. Ils entrent ensemble dans la classe.",
    ),
    // French accents
    new(
        "e-accents",
        "accents",
        "éè",
        14,
        "é è ée èe été bébé élève fée père mère frère thé café idée école très après",
    ),
    new(
        "a-c-u",
        "accents",
        "àçù",
        14,
        "à ç ù à la maison garçon leçon façade déjà voilà où ça va la rue où il habite",
    ),
    new(
        "circumflex",
        "accents",
        "âêîôû",
        14,
        "ê â î ô û fête tête être pâte château île boîte côté hôtel sûr flûte forêt",
    ),
    practice(
        "accent-sentences",
        "accents",
        15,
        "Le garçon a déjà mangé son gâteau. Où est la forêt? Ma tante préfère le thé. Il était une fois un château près de la mer.",
    ),
    // Digits (Shift on Belgian AZERTY) and symbols
    new(
        "digits-1",
        "digits",
        "12345",
        10,
        "1 2 3 4 5 11 22 33 44 55 12 34 51 23 45 15 24 35 13 25 54 321 123 45",
    ),
    new(
        "digits-2",
        "digits",
        "67890",
        10,
        "6 7 8 9 0 66 77 88 99 00 67 89 90 68 79 2026 1830 2000 1999 75 100 480",
    ),
    new(
        "symbols",
        "digits",
        "()-'\"@",
        10,
        "(oui) (non) c'est l'eau l'arbre - un - deux - \"bonjour\" \"merci\" prof@ecole.be (12) jean-paul",
    ),
    // Texts
    text(
        "text-sunrise",
        18,
        "Le soleil se lève sur la ville. Les rues sont encore calmes et les boulangers ouvrent leurs portes. Une odeur de pain chaud flotte dans l'air. Bientôt, les élèves partiront vers l'école, le sac sur le dos.",
    ),
    text(
        "text-computer",
        18,
        "Un ordinateur ne comprend que des zéros et des uns. Pourtant, grâce aux programmes, il peut afficher des images, jouer de la musique ou calculer en une seconde ce qu'un humain ferait en un an.",
    ),
    text(
        "text-practice",
        20,
        "Taper avec dix doigts demande de la patience. Au début, on est lent et on se trompe souvent. Puis les doigts trouvent seuls leur chemin. Le secret? Regarder l'écran, pas le clavier, et s'entraîner un peu chaque jour!",
    ),
];

/// The lesson with this id.
pub fn lesson(id: &str) -> Option<&'static Lesson> {
    LESSONS.iter().find(|l| l.id == id)
}

/// Position of the lesson in the course (0-based).
pub fn lesson_index(id: &str) -> Option<usize> {
    LESSONS.iter().position(|l| l.id == id)
}

/// Accuracy needed to pass a lesson (one star).
pub const MIN_ACCURACY: f64 = 0.85;
/// Accuracy that earns the precision star.
pub const GOOD_ACCURACY: f64 = 0.95;

/// Stars for an attempt: 0 = not passed (accuracy under 85 %); 1 = passed; +1 for 95 %
/// accuracy; +1 for reaching the lesson's target speed. Accuracy comes first: speed without
/// precision builds bad habits.
pub fn stars(stats: &Stats, lesson: &Lesson) -> u8 {
    if stats.accuracy < MIN_ACCURACY {
        return 0;
    }
    1 + u8::from(stats.accuracy >= GOOD_ACCURACY)
        + u8::from(stats.wpm >= f64::from(lesson.target_wpm))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::BELGIAN_AZERTY;
    use std::collections::{BTreeMap, HashSet};

    #[test]
    fn ids_are_unique_and_units_exist() {
        let mut ids = HashSet::new();
        for l in LESSONS {
            assert!(ids.insert(l.id), "duplicate id {}", l.id);
            assert!(
                UNITS.iter().any(|u| u.id == l.unit),
                "unknown unit {}",
                l.unit
            );
        }
        // Units appear in the same order as in UNITS.
        let order: Vec<_> = UNITS.iter().map(|u| u.id).collect();
        let seen: Vec<_> = LESSONS
            .iter()
            .map(|l| order.iter().position(|u| *u == l.unit))
            .collect();
        assert!(
            seen.windows(2).all(|w| w[0] <= w[1]),
            "lessons must be grouped by unit"
        );
    }

    #[test]
    fn every_character_is_typeable() {
        for l in LESSONS {
            for ch in l.text.chars() {
                assert!(
                    BELGIAN_AZERTY.strokes(ch).is_some(),
                    "{}: cannot type {ch:?}",
                    l.id
                );
            }
        }
    }

    #[test]
    fn lessons_only_use_keys_already_introduced() {
        let mut known: HashSet<char> = HashSet::new();
        for l in LESSONS {
            known.extend(l.new_keys.chars());
            for ch in l.text.chars() {
                assert!(
                    known.contains(&ch),
                    "lesson {} uses {ch:?} before it is introduced",
                    l.id
                );
            }
        }
    }

    #[test]
    fn new_keys_appear_in_their_lesson() {
        for l in LESSONS.iter().filter(|l| l.kind == LessonKind::NewKeys) {
            for ch in l.new_keys.chars() {
                assert!(
                    l.text.contains(ch),
                    "lesson {} introduces {ch:?} but never uses it",
                    l.id
                );
            }
        }
    }

    #[test]
    fn texts_are_tidy() {
        for l in LESSONS {
            assert!(
                !l.text.is_empty() && l.text.trim() == l.text,
                "{}: spaces at the ends",
                l.id
            );
            assert!(!l.text.contains("  "), "{}: double space", l.id);
            assert!(
                l.text.chars().count() <= 260,
                "{}: too long for one screen",
                l.id
            );
        }
    }

    #[test]
    fn star_rules() {
        let stats = |accuracy: f64, wpm: f64| Stats {
            chars: 50,
            errors: 0,
            duration_ms: 1,
            wpm,
            accuracy,
            errors_by_char: BTreeMap::new(),
        };
        let l = lesson("fj").expect("exists");
        assert_eq!(stars(&stats(0.80, 50.0), l), 0);
        assert_eq!(stars(&stats(0.90, 1.0), l), 1);
        assert_eq!(stars(&stats(0.96, 1.0), l), 2);
        assert_eq!(stars(&stats(0.90, 8.0), l), 2);
        assert_eq!(stars(&stats(0.99, 30.0), l), 3);
        assert_eq!(lesson_index("dk"), Some(1));
    }
}
