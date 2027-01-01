//! Missions: tasks to carry out on the simulated desktop.
//!
//! A mission is a list of steps; each one is a condition on the state of the computer,
//! checked after every action. How the student gets there does not matter: dragging a file
//! or cutting and pasting it are both right.

use crate::desktop::{
    Action, App, BIN, DESKTOP, DOCUMENTS, Desktop, MUSIC, PICTURES, Refusal, Size, USB,
};
use crate::{Tr, tr};

/// Most actions recorded in one mission.
pub const MAX_ACTIONS: usize = 400;

/// One thing to do.
#[derive(Debug)]
pub struct Step {
    /// The instruction.
    pub text: Tr,
    /// How to do it, shown on demand.
    pub help: Tr,
    /// Whether it is done.
    pub done: fn(&Desktop) -> bool,
}

/// A mission.
#[derive(Debug)]
pub struct Mission {
    /// The situation.
    pub story: Tr,
    /// The computer at the start.
    pub setup: fn() -> Desktop,
    /// What to do, in order.
    pub steps: &'static [Step],
}

const fn s(text: Tr, help: Tr, done: fn(&Desktop) -> bool) -> Step {
    Step { text, help, done }
}

fn showing(d: &Desktop, name: &str) -> bool {
    d.windows.iter().any(|w| match &w.app {
        App::Explorer(f) | App::Viewer(f) | App::Notepad { file: Some(f), .. } => {
            d.node(*f).is_some_and(|n| n.name == name)
        }
        App::Notepad { .. } => false,
    })
}

fn notepad(d: &Desktop, test: fn(&str) -> bool) -> bool {
    d.windows
        .iter()
        .any(|w| matches!(&w.app, App::Notepad { text, .. } if test(text)))
}

fn explorer(d: &Desktop, size: Option<Size>) -> bool {
    d.windows
        .iter()
        .any(|w| matches!(w.app, App::Explorer(_)) && size.is_none_or(|s| w.size == s))
}

/// Whether the folder `folder` of the desktop contains all these files.
fn folder_has(d: &Desktop, folder: &str, files: &[&str]) -> bool {
    d.child(DESKTOP, folder)
        .is_some_and(|f| files.iter().all(|n| d.has(f.id, n)))
}

const ON_RIGHT_CLICK: Tr = tr(
    "Clic droit sur l'élément (ou sélectionne-le et utilise les boutons en haut de la fenêtre).",
    "Right-click the item (or select it and use the buttons at the top of the window).",
);

/// The Start menu.
pub static START: Mission = Mission {
    story: tr(
        "Tu veux prendre une note rapide. Tous les programmes se trouvent dans le menu Démarrer.",
        "You want to write a quick note. All programs are in the Start menu.",
    ),
    setup: || Desktop::new(&[("Vacances", DESKTOP), ("liste.txt", DESKTOP)]),
    steps: &[
        s(
            tr("Ouvre le menu Démarrer.", "Open the Start menu."),
            tr(
                "C'est l'icône à quatre carrés, dans la barre des tâches.",
                "It is the icon with four squares, in the taskbar.",
            ),
            |d| d.start_open,
        ),
        s(
            tr("Lance le Bloc-notes.", "Start Notepad."),
            tr(
                "Dans le menu Démarrer, clique sur « Bloc-notes ».",
                "In the Start menu, click \"Notepad\".",
            ),
            |d| notepad(d, |_| true),
        ),
        s(
            tr(
                "Ferme la fenêtre du Bloc-notes.",
                "Close the Notepad window.",
            ),
            tr(
                "La croix, en haut à droite de la fenêtre.",
                "The cross, at the top right of the window.",
            ),
            |d| !notepad(d, |_| true),
        ),
    ],
};

/// Window buttons.
pub static WINDOWS: Mission = Mission {
    story: tr(
        "Une fenêtre se réduit, s'agrandit et se ferme. Entraîne-toi avec l'Explorateur de fichiers.",
        "A window can be minimised, maximised and closed. Practise with File Explorer.",
    ),
    setup: || Desktop::new(&[("exposé.docx", DOCUMENTS), ("budget.xlsx", DOCUMENTS)]),
    steps: &[
        s(
            tr("Ouvre l'Explorateur de fichiers.", "Open File Explorer."),
            tr(
                "L'icône en forme de dossier jaune, dans la barre des tâches.",
                "The yellow folder icon in the taskbar.",
            ),
            |d| explorer(d, None),
        ),
        s(
            tr(
                "Réduis la fenêtre dans la barre des tâches.",
                "Minimise the window to the taskbar.",
            ),
            tr(
                "Le petit trait, en haut à droite de la fenêtre.",
                "The small line at the top right of the window.",
            ),
            |d| explorer(d, Some(Size::Minimized)),
        ),
        s(
            tr("Fais réapparaître la fenêtre.", "Bring the window back."),
            tr(
                "Clique sur son icône dans la barre des tâches : un trait dessous montre qu'elle est ouverte.",
                "Click its icon in the taskbar: a line under it shows that it is open.",
            ),
            |d| explorer(d, None) && !explorer(d, Some(Size::Minimized)),
        ),
        s(
            tr(
                "Agrandis-la à tout l'écran.",
                "Maximise it to the whole screen.",
            ),
            tr(
                "Le carré, à côté de la croix.",
                "The square, next to the cross.",
            ),
            |d| explorer(d, Some(Size::Maximized)),
        ),
        s(
            tr("Ferme-la.", "Close it."),
            tr(
                "La croix, en haut à droite.",
                "The cross, at the top right.",
            ),
            |d| !explorer(d, None),
        ),
    ],
};

/// Creating and opening a folder.
pub static NEW_FOLDER: Mission = Mission {
    story: tr(
        "Une nouvelle branche commence : il lui faut un dossier.",
        "A new subject is starting: it needs a folder.",
    ),
    setup: || Desktop::new(&[("Français", DESKTOP), ("Maths", DESKTOP)]),
    steps: &[
        s(
            tr(
                "Crée un nouveau dossier sur le bureau.",
                "Create a new folder on the desktop.",
            ),
            tr(
                "Clic droit sur un endroit vide du bureau, puis « Nouveau dossier ».",
                "Right-click an empty spot of the desktop, then \"New folder\".",
            ),
            |d| d.children(DESKTOP).iter().filter(|n| n.folder).count() > 2,
        ),
        s(
            tr("Nomme-le Sciences.", "Name it Sciences."),
            tr(
                "Écris le nom puis appuie sur Entrée. Trop tard ? Clic droit sur le dossier, puis « Renommer ».",
                "Type the name, then press Enter. Too late? Right-click the folder, then \"Rename\".",
            ),
            |d| d.child(DESKTOP, "Sciences").is_some_and(|n| n.folder),
        ),
        s(
            tr("Ouvre le dossier Sciences.", "Open the Sciences folder."),
            tr("Un double-clic sur le dossier.", "Double-click the folder."),
            |d| {
                d.windows.iter().any(|w| matches!(w.app, App::Explorer(f) if d.node(f).is_some_and(|n| n.name.to_lowercase() == "sciences")))
            },
        ),
    ],
};

/// Renaming.
pub static RENAME: Mission = Mission {
    story: tr(
        "Dans un mois, personne ne saura ce que contient « document1 ». Donne des noms clairs.",
        "In a month, nobody will know what \"document1\" contains. Give clear names.",
    ),
    setup: || {
        Desktop::new(&[
            ("document1.docx", DESKTOP),
            ("Nouveau dossier", DESKTOP),
            ("IMG_2041.jpg", DESKTOP),
        ])
    },
    steps: &[
        s(
            tr(
                "Renomme document1.docx en Volcans.",
                "Rename document1.docx to Volcans.",
            ),
            tr(
                "Clic droit sur le fichier, puis « Renommer ». L'extension .docx reste.",
                "Right-click the file, then \"Rename\". The .docx extension stays.",
            ),
            |d| d.has(DESKTOP, "Volcans.docx"),
        ),
        s(
            tr(
                "Renomme IMG_2041.jpg en Plage.",
                "Rename IMG_2041.jpg to Plage.",
            ),
            ON_RIGHT_CLICK,
            |d| d.has(DESKTOP, "Plage.jpg"),
        ),
        s(
            tr(
                "Renomme « Nouveau dossier » en Vacances.",
                "Rename \"Nouveau dossier\" to Vacances.",
            ),
            ON_RIGHT_CLICK,
            |d| d.has(DESKTOP, "Vacances"),
        ),
    ],
};

/// Moving.
pub static MOVE: Mission = Mission {
    story: tr(
        "Ton exposé d'histoire est éparpillé sur le bureau. Range-le.",
        "Your history project is scattered over the desktop. Tidy it up.",
    ),
    setup: || {
        Desktop::new(&[
            ("Histoire", DESKTOP),
            ("exposé Rome.docx", DESKTOP),
            ("carte Rome.png", DESKTOP),
            ("recette crêpes.txt", DESKTOP),
        ])
    },
    steps: &[
        s(
            tr(
                "Déplace « exposé Rome.docx » dans le dossier Histoire.",
                "Move \"exposé Rome.docx\" into the Histoire folder.",
            ),
            tr(
                "Fais glisser le fichier sur le dossier. Ou bien : clic droit, « Couper », ouvre le dossier, puis « Coller ».",
                "Drag the file onto the folder. Or: right-click, \"Cut\", open the folder, then \"Paste\".",
            ),
            |d| {
                folder_has(d, "Histoire", &["exposé Rome.docx"])
                    && !d.has(DESKTOP, "exposé Rome.docx")
            },
        ),
        s(
            tr(
                "Déplace aussi « carte Rome.png ».",
                "Move \"carte Rome.png\" as well.",
            ),
            tr("De la même façon.", "In the same way."),
            |d| {
                folder_has(d, "Histoire", &["exposé Rome.docx", "carte Rome.png"])
                    && !d.has(DESKTOP, "carte Rome.png")
            },
        ),
        s(
            tr(
                "Ouvre le dossier pour vérifier.",
                "Open the folder to check.",
            ),
            tr("Un double-clic sur Histoire.", "Double-click Histoire."),
            |d| showing(d, "Histoire"),
        ),
    ],
};

/// Copying to a USB stick.
pub static COPY: Mission = Mission {
    story: tr(
        "Tu présentes ton travail demain. Emporte une copie sur ta clé USB, et garde l'original.",
        "You are presenting your work tomorrow. Take a copy on your USB stick, and keep the original.",
    ),
    setup: || {
        Desktop::new(&[
            ("présentation.pptx", DOCUMENTS),
            ("brouillon.docx", DOCUMENTS),
            ("musique.mp3", USB),
        ])
    },
    steps: &[
        s(
            tr("Ouvre le dossier Documents.", "Open the Documents folder."),
            tr(
                "Ouvre l'Explorateur avec le dossier jaune de la barre des tâches.",
                "Open File Explorer with the yellow folder in the taskbar.",
            ),
            |d| d.windows.iter().any(|w| w.app == App::Explorer(DOCUMENTS)),
        ),
        s(
            tr(
                "Copie « présentation.pptx ».",
                "Copy \"présentation.pptx\".",
            ),
            tr(
                "Clic droit sur le fichier, puis « Copier » (ou Ctrl + C).",
                "Right-click the file, then \"Copy\" (or Ctrl + C).",
            ),
            |d| {
                d.clipboard.is_some_and(|(id, cut)| {
                    !cut && d.node(id).is_some_and(|n| n.name == "présentation.pptx")
                }) || d.has(USB, "présentation.pptx")
            },
        ),
        s(
            tr("Colle-la sur la clé USB.", "Paste it on the USB stick."),
            tr(
                "Clique sur la clé USB dans le volet de gauche, puis « Coller » (ou Ctrl + V).",
                "Click the USB stick in the left pane, then \"Paste\" (or Ctrl + V).",
            ),
            |d| d.has(USB, "présentation.pptx") && d.has(DOCUMENTS, "présentation.pptx"),
        ),
    ],
};

/// The recycle bin.
pub static RECYCLE: Mission = Mission {
    story: tr(
        "Un fichier à jeter, et un autre supprimé par erreur…",
        "One file to throw away, and another deleted by mistake…",
    ),
    setup: || {
        let mut d = Desktop::new(&[
            ("photo de classe.jpg", DESKTOP),
            ("vieux brouillon.txt", DESKTOP),
            ("Devoirs", DESKTOP),
        ]);
        // The first file already is in the bin.
        let _ = d.apply(&Action::Delete(6));
        d
    },
    steps: &[
        s(
            tr(
                "Supprime « vieux brouillon.txt ».",
                "Delete \"vieux brouillon.txt\".",
            ),
            tr(
                "Clic droit, puis « Supprimer » (ou la touche Suppr).",
                "Right-click, then \"Delete\" (or the Delete key).",
            ),
            |d| !d.has(DESKTOP, "vieux brouillon.txt"),
        ),
        s(
            tr("Ouvre la corbeille.", "Open the recycle bin."),
            tr(
                "Un double-clic sur la corbeille du bureau.",
                "Double-click the recycle bin on the desktop.",
            ),
            |d| d.windows.iter().any(|w| w.app == App::Explorer(BIN)),
        ),
        s(
            tr(
                "Restaure « photo de classe.jpg ».",
                "Restore \"photo de classe.jpg\".",
            ),
            tr(
                "Dans la corbeille, clic droit sur la photo, puis « Restaurer ».",
                "In the recycle bin, right-click the photo, then \"Restore\".",
            ),
            |d| d.has(DESKTOP, "photo de classe.jpg"),
        ),
        s(
            tr("Vide la corbeille.", "Empty the recycle bin."),
            tr(
                "Le bouton « Vider la corbeille », en haut de la fenêtre.",
                "The \"Empty recycle bin\" button at the top of the window.",
            ),
            |d| d.children(BIN).is_empty(),
        ),
    ],
};

/// Finding a file by following a path.
pub static FIND: Mission = Mission {
    story: tr(
        "Ton professeur écrit : « le poème est dans Documents › École › Français ». Suis ce chemin.",
        "Your teacher writes: \"the poem is in Documents › École › Français\". Follow this path.",
    ),
    setup: || {
        Desktop::new(&[("École", DOCUMENTS), ("Jeux", DOCUMENTS), ("Français", 6), ("Maths", 6), ("poème.txt", 8), ("dictée.docx", 8), ("fractions.pdf", 9), ("scores.txt", 7)])
            .with_text("poème.txt", "Les fenêtres s'ouvrent,\nles dossiers s'emboîtent :\nau bout du chemin,\nce que l'on cherchait.")
    },
    steps: &[
        s(
            tr("Ouvre le dossier Documents.", "Open the Documents folder."),
            tr(
                "Commence par l'Explorateur, dans la barre des tâches.",
                "Start with File Explorer, in the taskbar.",
            ),
            |d| {
                d.windows
                    .iter()
                    .any(|w| matches!(w.app, App::Explorer(f) if d.root(f) == DOCUMENTS))
            },
        ),
        s(
            tr(
                "Va dans École, puis dans Français.",
                "Go into École, then into Français.",
            ),
            tr(
                "Double-clic sur chaque dossier. La barre d'adresse montre où tu es.",
                "Double-click each folder. The address bar shows where you are.",
            ),
            |d| showing(d, "Français"),
        ),
        s(
            tr("Ouvre « poème.txt ».", "Open \"poème.txt\"."),
            tr("Un double-clic sur le fichier.", "Double-click the file."),
            |d| showing(d, "poème.txt"),
        ),
    ],
};

/// Writing and saving.
pub static WRITE: Mission = Mission {
    story: tr(
        "Écris un petit texte et enregistre-le au bon endroit, sous un nom clair.",
        "Write a short text and save it in the right place under a clear name.",
    ),
    setup: || Desktop::new(&[("École", DOCUMENTS)]),
    steps: &[
        s(
            tr("Ouvre le Bloc-notes.", "Open Notepad."),
            tr("Il est dans le menu Démarrer.", "It is in the Start menu."),
            |d| notepad(d, |_| true),
        ),
        s(
            tr(
                "Écris une phrase d'au moins 15 caractères.",
                "Write a sentence of at least 15 characters.",
            ),
            tr(
                "Clique dans la fenêtre et écris.",
                "Click in the window and type.",
            ),
            |d| notepad(d, |t| t.trim().chars().count() >= 15) || d.has(DOCUMENTS, "journal.txt"),
        ),
        s(
            tr(
                "Enregistre ton texte dans Documents sous le nom journal.",
                "Save it in Documents under the name journal.",
            ),
            tr(
                "« Enregistrer » (ou Ctrl + S), choisis Documents, puis écris le nom.",
                "\"Save\" (or Ctrl + S), choose Documents, then type the name.",
            ),
            |d| {
                d.child(DOCUMENTS, "journal.txt")
                    .is_some_and(|n| !n.text.trim().is_empty())
            },
        ),
        s(
            tr("Ferme le Bloc-notes.", "Close Notepad."),
            tr(
                "La croix : rien ne sera perdu, le texte est enregistré.",
                "The cross: nothing will be lost, the text is saved.",
            ),
            |d| !notepad(d, |_| true),
        ),
    ],
};

/// Tidying everything.
pub static TIDY: Mission = Mission {
    story: tr(
        "Le bureau déborde ! Range chaque fichier à sa place, d'après son extension.",
        "The desktop is overflowing! Put each file in its place, according to its extension.",
    ),
    setup: || {
        Desktop::new(&[
            ("lettre.docx", DESKTOP),
            ("horaire.pdf", DESKTOP),
            ("chat.jpg", DESKTOP),
            ("capture.png", DESKTOP),
            ("chanson.mp3", DESKTOP),
            ("podcast.mp3", DESKTOP),
        ])
    },
    steps: &[
        s(
            tr(
                "Mets les deux textes dans Documents.",
                "Put the two texts in Documents.",
            ),
            tr(
                "Ouvre l'Explorateur : tu peux faire glisser un fichier du bureau vers un dossier du volet de gauche.",
                "Open File Explorer: you can drag a file from the desktop onto a folder of the left pane.",
            ),
            |d| d.has(DOCUMENTS, "lettre.docx") && d.has(DOCUMENTS, "horaire.pdf"),
        ),
        s(
            tr(
                "Mets les deux images dans Images.",
                "Put the two pictures in Pictures.",
            ),
            tr(
                ".jpg et .png sont des images.",
                ".jpg and .png are pictures.",
            ),
            |d| d.has(PICTURES, "chat.jpg") && d.has(PICTURES, "capture.png"),
        ),
        s(
            tr(
                "Mets les deux sons dans Musique.",
                "Put the two sounds in Music.",
            ),
            tr(".mp3 : du son.", ".mp3: sound."),
            |d| d.has(MUSIC, "chanson.mp3") && d.has(MUSIC, "podcast.mp3"),
        ),
        s(
            tr(
                "Il ne doit plus rien rester sur le bureau.",
                "Nothing may be left on the desktop.",
            ),
            tr(
                "Supprime les copies que tu aurais laissées.",
                "Delete any copies you left there.",
            ),
            |d| d.children(DESKTOP).is_empty(),
        ),
    ],
};

/// Saving and shutting down.
pub static SHUT_DOWN: Mission = Mission {
    story: tr(
        "La cloche sonne, et ton texte n'est pas encore enregistré. Quitte proprement.",
        "The bell rings, and your text is not saved yet. Leave properly.",
    ),
    setup: || {
        let mut d =
            Desktop::new(&[("résumé.txt", DESKTOP)]).with_text("résumé.txt", "Chapitre 3 :");
        let _ = d.apply(&Action::Open(6));
        let _ = d.apply(&Action::Type(
            1,
            "Chapitre 3 : le processeur calcule, la mémoire retient.".into(),
        ));
        d
    },
    steps: &[
        s(
            tr("Enregistre le texte ouvert.", "Save the open text."),
            tr(
                "« Enregistrer », en haut du Bloc-notes, ou Ctrl + S.",
                "\"Save\" at the top of Notepad, or Ctrl + S.",
            ),
            |d| d.nodes.iter().any(|n| n.text.contains("processeur")),
        ),
        s(
            tr("Ferme la fenêtre.", "Close the window."),
            tr(
                "La croix, en haut à droite.",
                "The cross, at the top right.",
            ),
            |d| d.windows.is_empty(),
        ),
        s(
            tr(
                "Éteins l'ordinateur avec le menu Démarrer.",
                "Shut the computer down with the Start menu.",
            ),
            tr(
                "Menu Démarrer, puis « Arrêter ». N'utilise pas le bouton du boîtier !",
                "Start menu, then \"Shut down\". Do not use the button on the case!",
            ),
            |d| d.off,
        ),
    ],
};

/// A mission being carried out.
#[derive(Debug, Clone)]
pub struct Run {
    mission: &'static Mission,
    /// The computer now.
    pub desktop: Desktop,
    step: usize,
    log: Vec<Action>,
    /// Whether the last recorded action completed a step: it then stays in the log.
    keep_last: bool,
}

impl PartialEq for Run {
    fn eq(&self, other: &Self) -> bool {
        self.step == other.step && self.log == other.log && self.desktop == other.desktop
    }
}

impl Run {
    /// Starts a mission.
    pub fn new(mission: &'static Mission) -> Self {
        Self {
            mission,
            desktop: (mission.setup)(),
            step: 0,
            log: Vec::new(),
            keep_last: false,
        }
    }

    /// Carries out an action, records it and ticks the steps it completes.
    pub fn act(&mut self, action: Action) -> Result<(), Refusal> {
        // Typing sends the whole text at each key: only the last one is kept, unless a step
        // was completed in between (the replay must complete it too).
        let same_text = matches!(
            (&action, self.log.last()),
            (Action::Type(a, _), Some(Action::Type(b, _))) if a == b
        );
        if self.log.len() >= MAX_ACTIONS && !(same_text && !self.keep_last) {
            return Err(Refusal::Full);
        }
        self.desktop.apply(&action)?;
        let before = self.step;
        while let Some(s) = self.mission.steps.get(self.step)
            && (s.done)(&self.desktop)
        {
            self.step += 1;
        }
        if same_text && !self.keep_last {
            self.log.pop();
        }
        self.log.push(action);
        self.keep_last = self.step > before;
        Ok(())
    }

    /// Steps done.
    pub fn step(&self) -> usize {
        self.step
    }

    /// Whether every step is done.
    pub fn complete(&self) -> bool {
        self.step == self.mission.steps.len()
    }

    /// What was done, to send to the server.
    pub fn log(&self) -> &[Action] {
        &self.log
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::Program::{Explorer, Notepad};

    /// Plays actions, then checks the mission is complete and that the log replays the same.
    fn solve(m: &'static Mission, actions: Vec<Action>) {
        let mut run = Run::new(m);
        assert!(
            !(m.steps[0].done)(&run.desktop),
            "the first step is already done"
        );
        for (i, a) in actions.iter().enumerate() {
            assert!(!run.complete(), "already complete before action {i}");
            run.act(a.clone())
                .unwrap_or_else(|e| panic!("{a:?}: {e:?}"));
        }
        assert!(run.complete(), "stopped at step {}", run.step());
        let mut again = Run::new(m);
        for a in run.log() {
            again.act(a.clone()).expect("replays");
        }
        assert!(again.complete());
    }

    #[test]
    fn every_mission_can_be_done() {
        use Action::*;
        solve(&START, vec![ToggleStart, Launch(Notepad), Close(1)]);
        solve(
            &WINDOWS,
            vec![
                Launch(Explorer),
                Minimize(1),
                Focus(1),
                ToggleMaximize(1),
                Close(1),
            ],
        );
        solve(
            &NEW_FOLDER,
            vec![NewFolder(DESKTOP), Rename(8, "sciences".into()), Open(8)],
        );
        solve(
            &RENAME,
            vec![
                Rename(6, "Volcans".into()),
                Rename(8, "plage".into()),
                Rename(7, "Vacances".into()),
            ],
        );
        solve(&MOVE, vec![Move(7, 6), Cut(8), Paste(6), Open(6)]);
        solve(
            &COPY,
            vec![Launch(Explorer), Copy(6), Browse(1, USB), Paste(USB)],
        );
        solve(&RECYCLE, vec![Delete(7), Open(BIN), Restore(6), EmptyBin]);
        solve(
            &FIND,
            vec![Launch(Explorer), Browse(1, 6), Browse(1, 8), Open(10)],
        );
        solve(
            &WRITE,
            vec![
                Launch(Notepad),
                Type(1, "Il fait beau aujourd'hui.".into()),
                SaveAs(1, DOCUMENTS, "journal".into()),
                Close(1),
            ],
        );
        solve(
            &TIDY,
            vec![
                Move(6, DOCUMENTS),
                Move(7, DOCUMENTS),
                Move(8, PICTURES),
                Move(9, PICTURES),
                Move(10, MUSIC),
                Move(11, MUSIC),
            ],
        );
        solve(&SHUT_DOWN, vec![Save(1), Close(1), ToggleStart, ShutDown]);
    }

    #[test]
    fn typing_is_recorded_once_but_never_loses_a_step() {
        let mut run = Run::new(&WRITE);
        run.act(Action::Launch(Notepad)).expect("ok");
        let text = "Une phrase assez longue";
        for i in 1..=text.len() {
            run.act(Action::Type(1, text[..i].into())).expect("ok");
        }
        // Erased afterwards: the step stays done, also when replayed.
        run.act(Action::Type(1, "court".into())).expect("ok");
        assert_eq!(run.step(), 2);
        assert_eq!(
            run.log().len(),
            3,
            "launch, the 15 characters, the final text"
        );
        let mut again = Run::new(&WRITE);
        for a in run.log() {
            again.act(a.clone()).expect("replays");
        }
        assert_eq!(again, run);
    }
}
