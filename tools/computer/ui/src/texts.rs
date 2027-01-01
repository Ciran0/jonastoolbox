//! Interface texts of the tool, in French and English. The content (names, questions,
//! missions) is in the engine.

use jt_computer_engine::{Tr, tr};

macro_rules! texts {
    ($($name:ident: $fr:literal, $en:literal;)*) => {
        $(#[doc = $en] pub const $name: Tr = tr($fr, $en);)*
    };
}

texts! {
    LOADING: "Chargement…", "Loading…";
    INTRO: "Explore chaque scène, puis entraîne-toi. Une étoile pour avoir terminé, trois pour un sans-faute.", "Explore each scene, then practise. One star for finishing, three for no mistakes.";
    EXPLORE: "Explorer", "Explore";
    EXPLORE_HELP: "Clique sur un élément du dessin ou de la liste pour savoir ce que c'est.", "Click an element of the drawing or of the list to learn what it is.";
    SEEN: "découverts", "discovered";
    ALL_SEEN: "Tu as tout découvert : passe aux exercices !", "You have discovered everything: on to the exercises!";
    GOOD_TO_KNOW: "Bon à savoir", "Good to know";
    EXERCISES: "Exercices", "Exercises";
    BACK: "Retour", "Back";
    LOCKED: "Pas encore ouvert", "Not open yet";
    CLOSED: "Ton professeur n'a pas encore ouvert ce chapitre.", "Your teacher has not opened this chapter yet.";
    MISSIONS_INTRO: "Un vrai bureau à manipuler, sans aucun risque pour ton ordinateur.", "A real desktop to play with, without any risk for your computer.";
    CLICK_NAME: "Clique sur :", "Click on:";
    CLICK_ROLE: "Clique sur l'élément décrit :", "Click the element described:";
    PLUG_IN: "Où brancher ceci ? Observe la fiche, puis clique sur le bon port.", "Where does this go? Look at the plug, then click the right port.";
    SORT_THIS: "Dans quel groupe ?", "Which group?";
    RIGHT: "Exact !", "Correct!";
    WRONG: "Pas tout à fait.", "Not quite.";
    ANSWER_WAS: "La bonne réponse :", "The right answer:";
    COMES_BACK: "La question reviendra à la fin.", "The question will come back at the end.";
    YOU_CLICKED: "Tu as cliqué sur :", "You clicked on:";
    NEXT: "Continuer", "Continue";
    REMAINING: "restantes", "left";
    SAVING: "Enregistrement…", "Saving…";
    FINISHED: "Exercice terminé !", "Exercise finished!";
    FIRST_TIME: "justes du premier coup", "right the first time";
    TO_REVIEW: "À revoir :", "To review:";
    AGAIN: "Recommencer", "Try again";
    NEXT_EXERCISE: "Exercice suivant", "Next exercise";
    RETRY_SAVE: "Réessayer l'enregistrement", "Try saving again";
    BUILD_HELP: "Choisis un composant, puis clique sur son emplacement dans le boîtier (ou fais-le glisser). L'ordre compte !", "Choose a component, then click its place in the case (or drag it). The order matters!";
    BUILD_TRAY: "Composants à installer", "Components to install";
    BUILD_CHOOSE: "Choisis d'abord un composant.", "Choose a component first.";
    BUILD_WRONG: "ne va pas là.", "does not go there.";
    BUILD_NEEDS: "Pas encore : il faut d'abord installer", "Not yet: first install";
    BUILD_OK: "en place.", "in place.";
    BUILD_DONE: "Le PC est complet : les ventilateurs tournent !", "The PC is complete: the fans are spinning!";
    SLOT: "Emplacement", "Place";
    ELEMENT: "Élément", "Element";
    HOW: "Comment faire ?", "How do I do it?";
    RESTART: "Recommencer la mission", "Restart the mission";
    MISSION_DONE: "Mission accomplie !", "Mission accomplished!";
    // The simulated desktop
    START: "Démarrer", "Start";
    EXPLORER: "Explorateur de fichiers", "File Explorer";
    NOTEPAD: "Bloc-notes", "Notepad";
    SHUT_DOWN: "Arrêter", "Shut down";
    PROGRAMS: "Programmes", "Programs";
    OFF: "L'ordinateur est éteint.", "The computer is off.";
    MINIMIZE: "Réduire", "Minimise";
    MAXIMIZE: "Agrandir", "Maximise";
    CLOSE: "Fermer", "Close";
    UP: "Dossier parent", "Parent folder";
    THIS_PC: "Ce PC", "This PC";
    OPEN: "Ouvrir", "Open";
    CUT: "Couper", "Cut";
    COPY: "Copier", "Copy";
    PASTE: "Coller", "Paste";
    RENAME: "Renommer", "Rename";
    DELETE: "Supprimer", "Delete";
    RESTORE: "Restaurer", "Restore";
    NEW_FOLDER: "Nouveau dossier", "New folder";
    EMPTY_BIN: "Vider la corbeille", "Empty recycle bin";
    EMPTY: "Ce dossier est vide.", "This folder is empty.";
    ITEMS: "élément(s)", "item(s)";
    SAVE: "Enregistrer", "Save";
    SAVE_AS: "Enregistrer sous", "Save as";
    FOLDER: "Dossier", "Folder";
    FILE_NAME: "Nom du fichier", "File name";
    CANCEL: "Annuler", "Cancel";
    DONT_SAVE: "Ne pas enregistrer", "Don't save";
    UNSAVED: "Ce texte n'est pas enregistré. Que veux-tu faire ?", "This text is not saved. What do you want to do?";
    UNTITLED: "Sans titre", "Untitled";
    OPENED_WITH: "Ce fichier s'ouvre avec :", "This file opens with:";
    // Teacher
    STATS_TITLE: "Anatomie d'un ordinateur", "Anatomy of a computer";
    SETTINGS_TITLE: "Réglages pour la classe", "Settings for the class";
    SETTINGS_OPEN: "Chapitres ouverts", "Open chapters";
    SETTINGS_ORDER: "Les exercices s'ouvrent l'un après l'autre", "Exercises open one after the other";
    SETTINGS_HELP: "Aide « Comment faire ? » dans les missions", "\"How do I do it?\" help in missions";
    SETTINGS_SAVED: "Réglages enregistrés", "Settings saved";
    RESULTS: "Résultats des élèves", "Students' results";
    RESULTS_HINT: "Étoiles gagnées par chapitre. Clique sur un élève pour le détail.", "Stars won per chapter. Click a student for the details.";
    NO_STUDENTS: "Aucun élève dans cette classe.", "No students in this class.";
    COL_STUDENT: "Élève", "Student";
    COL_DONE: "Terminés", "Finished";
    COL_TIME: "Temps", "Time";
    COL_LAST: "Dernière activité", "Last activity";
    NEVER: "jamais", "never";
    HARDEST: "Les notions les plus difficiles", "The most difficult notions";
    HARDEST_NONE: "Aucune erreur enregistrée pour l'instant.", "No mistakes recorded so far.";
    MISTAKES: "erreur(s)", "mistake(s)";
    STUDENTS: "élève(s)", "student(s)";
    ATTEMPTS: "essai(s)", "attempt(s)";
    DETAIL: "Détail :", "Details:";
    ABOUT: "À propos", "About";
    ABOUT_TEXT: "Les scènes à explorer conviennent aussi à une projection en classe. Les missions imitent Windows 11 : rien n'est changé sur l'ordinateur de l'élève. Chaque résultat est recalculé par le serveur à partir des réponses ; seul le temps passé est mesuré par le navigateur.", "The scenes to explore also work well on the class projector. The missions imitate Windows 11: nothing changes on the student's computer. Every result is recomputed by the server from the answers; only the time spent is measured by the browser.";
}
