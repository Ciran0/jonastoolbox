//! The course: every exercise, in order, and how it is graded.

use crate::assembly::{Assembly, COMPONENTS, MAX_MOVES};
use crate::bank::{self, Cable, Choice, Sorting};
use crate::desktop::Action;
use crate::missions::{self, MAX_ACTIONS, Mission, Run};
use crate::parts::{self, Scene};
use crate::quiz::{self, MAX_ANSWERS, Question, Session};
use crate::{Tr, tr};
use serde::{Deserialize, Serialize};

/// A chapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Chapter {
    /// Peripherals.
    Desk,
    /// Ports.
    Ports,
    /// Internal components.
    Inside,
    /// The Windows desktop.
    Desktop,
    /// Windows and files.
    Explorer,
    /// Missions on the simulated desktop.
    Missions,
}

impl Chapter {
    /// Every chapter, in order.
    pub const ALL: [Chapter; 6] = [
        Chapter::Desk,
        Chapter::Ports,
        Chapter::Inside,
        Chapter::Desktop,
        Chapter::Explorer,
        Chapter::Missions,
    ];

    /// Its title.
    pub fn title(self) -> Tr {
        match self {
            Chapter::Desk => tr("Les périphériques", "Peripherals"),
            Chapter::Ports => tr("Les ports", "Ports"),
            Chapter::Inside => tr("Dans le boîtier", "Inside the case"),
            Chapter::Desktop => tr("Le bureau de Windows", "The Windows desktop"),
            Chapter::Explorer => tr("Fenêtres et fichiers", "Windows and files"),
            Chapter::Missions => tr("Missions Windows", "Windows missions"),
        }
    }

    /// The scene to explore, except for the missions.
    pub fn scene(self) -> Option<&'static Scene> {
        Some(match self {
            Chapter::Desk => &parts::DESK,
            Chapter::Ports => &parts::PORTS,
            Chapter::Inside => &parts::INSIDE,
            Chapter::Desktop => &parts::DESKTOP,
            Chapter::Explorer => &parts::EXPLORER,
            Chapter::Missions => return None,
        })
    }
}

/// What an exercise consists of.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    /// Click on the part that is named.
    Locate(&'static Scene),
    /// Name the highlighted part.
    Name(&'static Scene),
    /// Click on the part that does this.
    Role(&'static Scene),
    /// Sort things into groups.
    Sort(&'static Sorting),
    /// Plug cables into the ports.
    Cables(&'static [Cable]),
    /// Multiple-choice questions.
    Choice(&'static [Choice]),
    /// Build a PC.
    Assembly,
    /// A mission on the simulated desktop.
    Mission(&'static Mission),
}

/// An exercise.
#[derive(Debug)]
pub struct Activity {
    /// Stable id, stored with the results: never rename one.
    pub id: &'static str,
    /// Its chapter.
    pub chapter: Chapter,
    /// Its title.
    pub title: Tr,
    /// What it consists of.
    pub kind: Kind,
}

const fn a(id: &'static str, chapter: Chapter, title: Tr, kind: Kind) -> Activity {
    Activity {
        id,
        chapter,
        title,
        kind,
    }
}

const WHERE: Tr = tr("Où est-ce ?", "Where is it?");
const WHAT: Tr = tr("Comment ça s'appelle ?", "What is it called?");
const WHY: Tr = tr("À quoi ça sert ?", "What is it for?");

/// Every exercise.
pub static ACTIVITIES: [Activity; 32] = [
    a(
        "desk-locate",
        Chapter::Desk,
        WHERE,
        Kind::Locate(&parts::DESK),
    ),
    a("desk-name", Chapter::Desk, WHAT, Kind::Name(&parts::DESK)),
    a("desk-role", Chapter::Desk, WHY, Kind::Role(&parts::DESK)),
    a(
        "desk-sort",
        Chapter::Desk,
        tr("Entrée, sortie ou stockage ?", "Input, output or storage?"),
        Kind::Sort(&bank::PERIPHERALS),
    ),
    a(
        "ports-locate",
        Chapter::Ports,
        WHERE,
        Kind::Locate(&parts::PORTS),
    ),
    a(
        "ports-name",
        Chapter::Ports,
        WHAT,
        Kind::Name(&parts::PORTS),
    ),
    a("ports-role", Chapter::Ports, WHY, Kind::Role(&parts::PORTS)),
    a(
        "ports-cables",
        Chapter::Ports,
        tr("Branche les câbles", "Plug in the cables"),
        Kind::Cables(bank::CABLES),
    ),
    a(
        "inside-locate",
        Chapter::Inside,
        WHERE,
        Kind::Locate(&parts::INSIDE),
    ),
    a(
        "inside-name",
        Chapter::Inside,
        WHAT,
        Kind::Name(&parts::INSIDE),
    ),
    a(
        "inside-role",
        Chapter::Inside,
        WHY,
        Kind::Role(&parts::INSIDE),
    ),
    a(
        "inside-assembly",
        Chapter::Inside,
        tr("Monte ton PC", "Build your PC"),
        Kind::Assembly,
    ),
    a(
        "inside-units",
        Chapter::Inside,
        tr("Mémoire, stockage et unités", "Memory, storage and units"),
        Kind::Choice(bank::UNITS),
    ),
    a(
        "desktop-locate",
        Chapter::Desktop,
        WHERE,
        Kind::Locate(&parts::DESKTOP),
    ),
    a(
        "desktop-name",
        Chapter::Desktop,
        WHAT,
        Kind::Name(&parts::DESKTOP),
    ),
    a(
        "desktop-role",
        Chapter::Desktop,
        WHY,
        Kind::Role(&parts::DESKTOP),
    ),
    a(
        "explorer-locate",
        Chapter::Explorer,
        WHERE,
        Kind::Locate(&parts::EXPLORER),
    ),
    a(
        "explorer-name",
        Chapter::Explorer,
        WHAT,
        Kind::Name(&parts::EXPLORER),
    ),
    a(
        "explorer-role",
        Chapter::Explorer,
        WHY,
        Kind::Role(&parts::EXPLORER),
    ),
    a(
        "explorer-types",
        Chapter::Explorer,
        tr("Quel type de fichier ?", "What type of file?"),
        Kind::Sort(&bank::FILE_TYPES),
    ),
    a(
        "explorer-shortcuts",
        Chapter::Explorer,
        tr("Les raccourcis clavier", "Keyboard shortcuts"),
        Kind::Choice(bank::SHORTCUTS),
    ),
    a(
        "mission-start",
        Chapter::Missions,
        tr("Le menu Démarrer", "The Start menu"),
        Kind::Mission(&missions::START),
    ),
    a(
        "mission-windows",
        Chapter::Missions,
        tr("Maîtriser les fenêtres", "Handling windows"),
        Kind::Mission(&missions::WINDOWS),
    ),
    a(
        "mission-folder",
        Chapter::Missions,
        tr("Créer un dossier", "Creating a folder"),
        Kind::Mission(&missions::NEW_FOLDER),
    ),
    a(
        "mission-rename",
        Chapter::Missions,
        tr("Renommer", "Renaming"),
        Kind::Mission(&missions::RENAME),
    ),
    a(
        "mission-move",
        Chapter::Missions,
        tr("Déplacer", "Moving"),
        Kind::Mission(&missions::MOVE),
    ),
    a(
        "mission-copy",
        Chapter::Missions,
        tr("Copier sur une clé USB", "Copying to a USB stick"),
        Kind::Mission(&missions::COPY),
    ),
    a(
        "mission-recycle",
        Chapter::Missions,
        tr("La corbeille", "The recycle bin"),
        Kind::Mission(&missions::RECYCLE),
    ),
    a(
        "mission-find",
        Chapter::Missions,
        tr("Suivre un chemin", "Following a path"),
        Kind::Mission(&missions::FIND),
    ),
    a(
        "mission-write",
        Chapter::Missions,
        tr("Écrire et enregistrer", "Writing and saving"),
        Kind::Mission(&missions::WRITE),
    ),
    a(
        "mission-tidy",
        Chapter::Missions,
        tr("Le grand rangement", "The big tidy-up"),
        Kind::Mission(&missions::TIDY),
    ),
    a(
        "mission-shutdown",
        Chapter::Missions,
        tr("Éteindre proprement", "Shutting down properly"),
        Kind::Mission(&missions::SHUT_DOWN),
    ),
];

/// The exercise with an id, and its position.
pub fn activity(id: &str) -> Option<(usize, &'static Activity)> {
    ACTIVITIES.iter().enumerate().find(|(_, a)| a.id == id)
}

impl Activity {
    /// The questions for a seed (none for the assembly and the missions).
    pub fn questions(&self, seed: u32) -> Vec<Question> {
        match self.kind {
            Kind::Locate(s) => quiz::locate(s, seed),
            Kind::Name(s) => quiz::name(s, seed),
            Kind::Role(s) => quiz::role(s, seed),
            Kind::Sort(s) => quiz::sort(s, seed),
            Kind::Cables(c) => quiz::cables(c, seed),
            Kind::Choice(c) => quiz::choice(c, seed),
            Kind::Assembly | Kind::Mission(_) => Vec::new(),
        }
    }
}

/// What a student did in an exercise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Answers {
    /// The ids chosen, in order.
    Picks(Vec<String>),
    /// Component and place, in order.
    Moves(Vec<(String, String)>),
    /// What was done on the simulated desktop.
    Actions(Vec<Action>),
}

/// The result of a finished exercise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grade {
    /// Right the first time.
    pub correct: u32,
    /// Out of.
    pub total: u32,
    /// 1 to 3.
    pub stars: u8,
    /// What was missed (see [`crate::subject_name`]).
    pub missed: Vec<String>,
}

impl Grade {
    /// Three stars without a mistake, two from 80 %, one for finishing.
    pub fn new(total: usize, missed: &[&'static str]) -> Self {
        let correct = total.saturating_sub(missed.len());
        let stars = if missed.is_empty() {
            3
        } else if correct * 5 >= total * 4 {
            2
        } else {
            1
        };
        Self {
            correct: correct as u32,
            total: total as u32,
            stars,
            missed: missed.iter().map(ToString::to_string).collect(),
        }
    }
}

/// Grades an exercise by replaying the answers. `None`: not finished, or not answers to this
/// exercise.
pub fn grade(activity: &Activity, seed: u32, answers: &Answers) -> Option<Grade> {
    match (activity.kind, answers) {
        (Kind::Mission(m), Answers::Actions(actions)) if actions.len() <= MAX_ACTIONS => {
            let mut run = Run::new(m);
            for a in actions {
                run.act(a.clone()).ok()?;
            }
            run.complete().then(|| Grade::new(m.steps.len(), &[]))
        }
        (Kind::Assembly, Answers::Moves(moves)) if moves.len() <= MAX_MOVES => {
            let mut pc = Assembly::default();
            for (component, slot) in moves {
                pc.place(component, slot);
            }
            pc.complete()
                .then(|| Grade::new(COMPONENTS.len(), pc.missed()))
        }
        (Kind::Assembly | Kind::Mission(_), _) => None,
        (_, Answers::Picks(picks)) if picks.len() <= MAX_ANSWERS => {
            let mut s = Session::new(activity.questions(seed));
            for p in picks {
                s.current()?;
                s.answer(p);
            }
            s.current()
                .is_none()
                .then(|| Grade::new(s.total(), s.missed()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_every_chapter_has_exercises() {
        for (i, x) in ACTIVITIES.iter().enumerate() {
            assert!(ACTIVITIES[..i].iter().all(|y| y.id != x.id), "{}", x.id);
            // The course follows the chapters.
            assert!(i == 0 || ACTIVITIES[i - 1].chapter <= x.chapter);
        }
        for c in Chapter::ALL {
            assert!(ACTIVITIES.iter().any(|x| x.chapter == c));
        }
    }

    #[test]
    fn quizzes_are_graded_by_replaying() {
        for x in ACTIVITIES.iter().filter(|x| !x.questions(7).is_empty()) {
            let right: Vec<String> = x
                .questions(7)
                .iter()
                .map(|q| q.answers[0].to_string())
                .collect();
            let g = grade(x, 7, &Answers::Picks(right.clone())).expect("finished");
            assert_eq!((g.correct, g.stars), (g.total, 3), "{}", x.id);
            // Every subject can be named in the teacher's statistics.
            for q in x.questions(7) {
                assert!(crate::subject_name(q.subject).is_some(), "{}", q.subject);
            }
            // One mistake: two stars; the question is answered again at the end.
            let mut picks = vec!["?".to_string()];
            picks.extend(right[1..].iter().cloned());
            assert_eq!(
                grade(x, 7, &Answers::Picks(picks.clone())),
                None,
                "unfinished"
            );
            picks.push(right[0].clone());
            let g = grade(x, 7, &Answers::Picks(picks)).expect("finished");
            assert_eq!((g.stars, g.missed.len()), (2, 1));
        }
    }

    #[test]
    fn forged_answers_are_refused() {
        let (_, quiz) = activity("desk-locate").expect("exists");
        let (_, build) = activity("inside-assembly").expect("exists");
        let (_, mission) = activity("mission-start").expect("exists");
        let too_many = Answers::Picks(vec!["tower".into(); MAX_ANSWERS + 1]);
        assert_eq!(grade(quiz, 1, &too_many), None);
        assert_eq!(grade(quiz, 1, &Answers::Actions(Vec::new())), None);
        assert_eq!(grade(build, 1, &Answers::Moves(Vec::new())), None);
        assert_eq!(
            grade(mission, 1, &Answers::Actions(vec![Action::ShutDown])),
            None
        );
        assert_eq!(grade(mission, 1, &Answers::Picks(Vec::new())), None);
    }

    #[test]
    fn a_perfect_assembly_gets_three_stars() {
        let (_, build) = activity("inside-assembly").expect("exists");
        let moves = COMPONENTS
            .iter()
            .map(|c| (c.id.to_string(), c.slot.to_string()))
            .collect();
        assert_eq!(
            grade(build, 0, &Answers::Moves(moves)).map(|g| g.stars),
            Some(3)
        );
    }
}
