//! Interface texts of the working-memory trainer, one `const` per language. A missing text
//! is a compile error.

// Each field is a UI string whose name says where it is shown; the values are the docs.
#![allow(missing_docs)]

use jt_memory_engine::{GameId, Speed};
use jt_tool_api::Lang;

/// All texts of the tool.
pub struct Texts {
    pub intro: &'static str,
    pub loading: &'static str,
    pub play: &'static str,
    pub start: &'static str,
    pub back: &'static str,
    pub again: &'static str,
    pub level: &'static str,
    pub best: &'static str,
    pub sessions: &'static str,
    pub not_played: &'static str,
    pub no_games: &'static str,
    pub trial: &'static str,
    pub block: &'static str,
    pub watch: &'static str,
    pub your_turn: &'static str,
    pub correct: &'static str,
    pub wrong: &'static str,
    pub level_up: &'static str,
    pub level_down: &'static str,
    pub erase: &'static str,
    pub submit: &'static str,
    pub saving: &'static str,
    pub saved: &'static str,
    pub result_title: &'static str,
    pub result_best: &'static str,
    pub result_next: &'static str,
    pub result_accuracy: &'static str,
    pub result_math: &'static str,
    pub math_warning: &'static str,
    pub position_match: &'static str,
    pub letter_match: &'static str,
    pub nback_keys: &'static str,
    pub block_start: &'static str,
    pub eq_true: &'static str,
    pub eq_false: &'static str,
    pub recall_letters: &'static str,
    pub too_slow: &'static str,
    pub history: &'static str,
    // Teacher view
    pub stats_title: &'static str,
    pub settings_title: &'static str,
    pub settings_games: &'static str,
    pub settings_speed: &'static str,
    pub settings_trials: &'static str,
    pub settings_blocks: &'static str,
    pub settings_speak: &'static str,
    pub settings_save: &'static str,
    pub settings_saved: &'static str,
    pub results_title: &'static str,
    pub results_hint: &'static str,
    pub col_student: &'static str,
    pub col_time: &'static str,
    pub col_last: &'static str,
    pub never: &'static str,
    pub no_students: &'static str,
    pub detail_title: &'static str,
    pub detail_first: &'static str,
    pub about_title: &'static str,
    pub about_text: &'static str,
}

const FR: Texts = Texts {
    intro: "Des jeux courts pour exercer ta mémoire de travail : retenir et manipuler des informations pendant quelques secondes. Le niveau s'adapte à toi : il monte quand tu réussis, il descend quand c'est trop difficile.",
    loading: "Chargement…",
    play: "Jouer",
    start: "Commencer",
    back: "Retour aux jeux",
    again: "Rejouer",
    level: "Niveau",
    best: "Record",
    sessions: "parties",
    not_played: "Pas encore joué",
    no_games: "Aucun jeu n'est activé pour ta classe.",
    trial: "Essai",
    block: "Bloc",
    watch: "Regarde bien…",
    your_turn: "À toi !",
    correct: "Bravo !",
    wrong: "Raté",
    level_up: "Niveau supérieur",
    level_down: "Niveau inférieur",
    erase: "Effacer",
    submit: "Valider",
    saving: "Enregistrement…",
    saved: "Partie enregistrée.",
    result_title: "Partie terminée",
    result_best: "Meilleur niveau réussi :",
    result_next: "Prochaine partie au niveau",
    result_accuracy: "Réussite :",
    result_math: "Calculs justes :",
    math_warning: "Essaie de garder au moins 85 % de calculs justes : les calculs font partie de l'exercice.",
    position_match: "Même position",
    letter_match: "Même lettre",
    nback_keys: "Touches : A = même position, L = même lettre.",
    block_start: "Commencer le bloc",
    eq_true: "Juste",
    eq_false: "Faux",
    recall_letters: "Clique les lettres dans l'ordre où elles sont apparues.",
    too_slow: "Trop lent",
    history: "Tes derniers records",
    stats_title: "Mémoire de travail",
    settings_title: "Réglages pour cette classe",
    settings_games: "Jeux proposés",
    settings_speed: "Vitesse de présentation",
    settings_trials: "Essais par partie (jeux d'empan)",
    settings_blocks: "Blocs par partie (n-back)",
    settings_speak: "Lire les lettres du double n-back à voix haute (voix de l'ordinateur, rien n'est envoyé sur Internet)",
    settings_save: "Enregistrer",
    settings_saved: "Réglages enregistrés.",
    results_title: "Résultats des élèves",
    results_hint: "Chaque case : meilleur niveau réussi (nombre de parties). Clique sur un élève pour voir son évolution.",
    col_student: "Élève",
    col_time: "Temps",
    col_last: "Dernière partie",
    never: "jamais",
    no_students: "Cette classe n'a pas encore d'élèves.",
    detail_title: "Évolution de",
    detail_first: "Premier record",
    about_title: "Ce que dit la recherche",
    about_text: "Ces tâches sont celles des études sur la mémoire de travail (empan de chiffres, blocs de Corsi, n-back, empan d'opérations). Les méta-analyses montrent que l'entraînement améliore surtout les tâches entraînées et celles qui leur ressemblent, mais pas l'intelligence ni les résultats scolaires en général. Présentez-les comme un exercice et un jeu, pas comme un moyen de devenir plus intelligent. Détails et références dans la documentation de l'outil.",
};

const EN: Texts = Texts {
    intro: "Short games to exercise your working memory: holding and handling information for a few seconds. The level adapts to you: it goes up when you succeed and down when it gets too hard.",
    loading: "Loading…",
    play: "Play",
    start: "Start",
    back: "Back to the games",
    again: "Play again",
    level: "Level",
    best: "Best",
    sessions: "sessions",
    not_played: "Not played yet",
    no_games: "No game is enabled for your class.",
    trial: "Trial",
    block: "Block",
    watch: "Watch carefully…",
    your_turn: "Your turn!",
    correct: "Well done!",
    wrong: "Missed",
    level_up: "Level up",
    level_down: "Level down",
    erase: "Erase",
    submit: "Submit",
    saving: "Saving…",
    saved: "Session saved.",
    result_title: "Session over",
    result_best: "Best level passed:",
    result_next: "Next session starts at level",
    result_accuracy: "Success:",
    result_math: "Correct equations:",
    math_warning: "Try to keep at least 85% of the equations right: they are part of the exercise.",
    position_match: "Same position",
    letter_match: "Same letter",
    nback_keys: "Keys: A = same position, L = same letter.",
    block_start: "Start the block",
    eq_true: "True",
    eq_false: "False",
    recall_letters: "Click the letters in the order they appeared.",
    too_slow: "Too slow",
    history: "Your recent bests",
    stats_title: "Working memory",
    settings_title: "Settings for this class",
    settings_games: "Games offered",
    settings_speed: "Presentation speed",
    settings_trials: "Trials per session (span games)",
    settings_blocks: "Blocks per session (n-back)",
    settings_speak: "Read the dual n-back letters aloud (computer voice, nothing is sent over the Internet)",
    settings_save: "Save",
    settings_saved: "Settings saved.",
    results_title: "Students' results",
    results_hint: "Each cell: best level passed (number of sessions). Click a student to see their progress.",
    col_student: "Student",
    col_time: "Time",
    col_last: "Last session",
    never: "never",
    no_students: "This class has no students yet.",
    detail_title: "Progress of",
    detail_first: "First best",
    about_title: "What research says",
    about_text: "These are the tasks of working-memory research (digit span, Corsi blocks, n-back, operation span). Meta-analyses find that training mostly improves the trained tasks and similar ones, not intelligence or school results in general. Present them as practice and play, not as a way to get smarter. Details and references in the tool's documentation.",
};

/// The texts in `lang`.
pub fn texts(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

/// Name of a game.
pub fn game_name(game: GameId, lang: Lang) -> &'static str {
    let (fr, en) = match game {
        GameId::Digits => ("Empan de chiffres", "Digit span"),
        GameId::DigitsBackward => ("Chiffres à l'envers", "Backward digits"),
        GameId::Corsi => ("Blocs de Corsi", "Corsi blocks"),
        GameId::CorsiBackward => ("Blocs à l'envers", "Backward blocks"),
        GameId::Matrix => ("Matrice", "Pattern grid"),
        GameId::NBack => ("N-back", "N-back"),
        GameId::DualNBack => ("Double n-back", "Dual n-back"),
        GameId::OperationSpan => ("Calculs et lettres", "Operation span"),
    };
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

/// How to play a game, in one or two sentences.
pub fn game_rules(game: GameId, lang: Lang) -> &'static str {
    let (fr, en) = match game {
        GameId::Digits => (
            "Des chiffres s'affichent un par un. Tape-les ensuite dans le même ordre.",
            "Digits appear one by one. Then type them in the same order.",
        ),
        GameId::DigitsBackward => (
            "Des chiffres s'affichent un par un. Tape-les ensuite à l'envers : du dernier au premier.",
            "Digits appear one by one. Then type them backwards: from the last to the first.",
        ),
        GameId::Corsi => (
            "Des blocs s'allument un par un. Clique-les ensuite dans le même ordre.",
            "Blocks light up one by one. Then click them in the same order.",
        ),
        GameId::CorsiBackward => (
            "Des blocs s'allument un par un. Clique-les ensuite à l'envers : du dernier au premier.",
            "Blocks light up one by one. Then click them backwards: from the last to the first.",
        ),
        GameId::Matrix => (
            "Quelques cases de la grille s'allument en même temps. Retiens-les, puis clique les mêmes cases.",
            "Some cells of the grid light up together. Remember them, then click the same cells.",
        ),
        GameId::NBack => (
            "Un carré apparaît à chaque étape. Appuie sur « Même position » (touche A) quand il est au même endroit qu'il y a n étapes.",
            "A square appears at each step. Press \u{201c}Same position\u{201d} (key A) when it is where it was n steps ago.",
        ),
        GameId::DualNBack => (
            "À chaque étape, un carré et une lettre. Surveille les deux : « Même position » (A) si le carré est au même endroit qu'il y a n étapes, « Même lettre » (L) si c'est la même lettre.",
            "Each step shows a square and a letter. Watch both: \u{201c}Same position\u{201d} (A) if the square is where it was n steps ago, \u{201c}Same letter\u{201d} (L) if the letter is the same.",
        ),
        GameId::OperationSpan => (
            "Dis si chaque calcul est juste, puis retiens la lettre qui suit. À la fin, retrouve toutes les lettres dans l'ordre.",
            "Say whether each equation is true, then remember the letter that follows. At the end, recall all the letters in order.",
        ),
    };
    match lang {
        Lang::Fr => fr,
        Lang::En => en,
    }
}

/// Short glyph of a game for its tile.
pub fn game_icon(game: GameId) -> &'static str {
    match game {
        GameId::Digits => "123",
        GameId::DigitsBackward => "321",
        GameId::Corsi => "▦",
        GameId::CorsiBackward => "▦↺",
        GameId::Matrix => "⊞",
        GameId::NBack => "N",
        GameId::DualNBack => "N²",
        GameId::OperationSpan => "+A",
    }
}

/// A level with its unit, e.g. "6 chiffres" or "n = 2".
pub fn level_label(game: GameId, level: u8, lang: Lang) -> String {
    use jt_memory_engine::games::GameKind;
    let unit = match (game.kind(), lang) {
        (GameKind::NBack { .. }, _) => return format!("n = {level}"),
        (GameKind::DigitSequence, Lang::Fr) => "chiffres",
        (GameKind::DigitSequence, Lang::En) => "digits",
        (GameKind::BlockSequence, Lang::Fr) => "blocs",
        (GameKind::BlockSequence, Lang::En) => "blocks",
        (GameKind::Pattern, Lang::Fr) => "cases",
        (GameKind::Pattern, Lang::En) => "cells",
        (GameKind::OperationSpan, Lang::Fr) => "lettres",
        (GameKind::OperationSpan, Lang::En) => "letters",
    };
    format!("{level} {unit}")
}

/// The colon after a label: French puts a space before it.
pub fn colon(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => " :",
        Lang::En => ":",
    }
}

/// Name of a speed.
pub fn speed_name(speed: Speed, lang: Lang) -> &'static str {
    match (speed, lang) {
        (Speed::Slow, Lang::Fr) => "Lente",
        (Speed::Slow, Lang::En) => "Slow",
        (Speed::Normal, Lang::Fr) => "Normale (celle des études)",
        (Speed::Normal, Lang::En) => "Normal (as in the studies)",
        (Speed::Fast, Lang::Fr) => "Rapide",
        (Speed::Fast, Lang::En) => "Fast",
    }
}

/// A duration in milliseconds as "1 h 05" or "12 min".
pub fn format_duration(ms: u64) -> String {
    let minutes = ms / 60_000;
    if minutes >= 60 {
        format!("{} h {:02}", minutes / 60, minutes % 60)
    } else {
        format!("{minutes} min")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_game_has_texts() {
        for g in GameId::ALL {
            for lang in Lang::ALL {
                assert!(!game_name(g, lang).is_empty());
                assert!(!game_rules(g, lang).is_empty());
            }
        }
        assert_eq!(level_label(GameId::NBack, 2, Lang::Fr), "n = 2");
        assert_eq!(level_label(GameId::Digits, 6, Lang::En), "6 digits");
        assert_eq!(format_duration(3_900_000), "1 h 05");
    }
}
