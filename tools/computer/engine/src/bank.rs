//! The material of the exercises that are not about pointing at a scene: things to sort,
//! cables to plug in, multiple-choice questions.
//!
//! Ids are stored with the students' results: never rename one.

use crate::{Tr, tr};

/// A group things are sorted into.
#[derive(Debug)]
pub struct Bin {
    /// Stable id.
    pub id: &'static str,
    /// Its name.
    pub name: Tr,
}

/// Something to sort.
#[derive(Debug)]
pub struct Item {
    /// Stable id (that of a part when there is one).
    pub id: &'static str,
    /// Its name.
    pub name: Tr,
    /// The id of the right bin.
    pub bin: &'static str,
    /// Why.
    pub why: Tr,
}

/// A sorting exercise.
#[derive(Debug)]
pub struct Sorting {
    /// The groups.
    pub bins: &'static [Bin],
    /// The things to sort.
    pub items: &'static [Item],
}

/// A cable to plug into the back of the PC.
#[derive(Debug)]
pub struct Cable {
    /// Stable id.
    pub id: &'static str,
    /// What is to be connected.
    pub name: Tr,
    /// The ports that fit, best first.
    pub ports: &'static [&'static str],
    /// Why.
    pub why: Tr,
}

/// A multiple-choice question.
#[derive(Debug)]
pub struct Choice {
    /// Stable id.
    pub id: &'static str,
    /// The question.
    pub question: Tr,
    /// The answers; the first one is right (they are shuffled when shown).
    pub options: [Tr; 4],
    /// Why.
    pub why: Tr,
}

const fn bin(id: &'static str, name: Tr) -> Bin {
    Bin { id, name }
}
const fn item(id: &'static str, name: Tr, bin: &'static str, why: Tr) -> Item {
    Item { id, name, bin, why }
}
const fn cable(id: &'static str, name: Tr, ports: &'static [&'static str], why: Tr) -> Cable {
    Cable {
        id,
        name,
        ports,
        why,
    }
}
const fn same(t: &'static str) -> Tr {
    tr(t, t)
}

/// Input, output, both or storage?
pub static PERIPHERALS: Sorting = Sorting {
    bins: &[
        bin("input", tr("Entrée", "Input")),
        bin("output", tr("Sortie", "Output")),
        bin("both", tr("Entrée et sortie", "Input and output")),
        bin("storage", tr("Stockage", "Storage")),
    ],
    items: &[
        item(
            "sort-keyboard",
            tr("Le clavier", "The keyboard"),
            "input",
            tr(
                "Il envoie ce que tu tapes à l'ordinateur.",
                "It sends what you type to the computer.",
            ),
        ),
        item(
            "sort-mouse",
            tr("La souris", "The mouse"),
            "input",
            tr(
                "Elle envoie ses mouvements et ses clics à l'ordinateur.",
                "It sends its movements and clicks to the computer.",
            ),
        ),
        item(
            "sort-webcam",
            tr("La webcam", "The webcam"),
            "input",
            tr(
                "Elle envoie des images à l'ordinateur.",
                "It sends pictures to the computer.",
            ),
        ),
        item(
            "sort-microphone",
            tr("Le microphone", "The microphone"),
            "input",
            tr(
                "Il envoie du son à l'ordinateur.",
                "It sends sound to the computer.",
            ),
        ),
        item(
            "sort-scanner",
            tr("Le scanner", "The scanner"),
            "input",
            tr(
                "Il envoie l'image d'une feuille à l'ordinateur.",
                "It sends the picture of a sheet to the computer.",
            ),
        ),
        item(
            "sort-monitor",
            tr("L'écran (non tactile)", "The screen (not touch)"),
            "output",
            tr(
                "Il montre ce que l'ordinateur lui envoie.",
                "It shows what the computer sends it.",
            ),
        ),
        item(
            "sort-speakers",
            tr("Le haut-parleur", "The speaker"),
            "output",
            tr(
                "Il joue le son que l'ordinateur lui envoie.",
                "It plays the sound the computer sends it.",
            ),
        ),
        item(
            "sort-printer",
            tr("L'imprimante", "The printer"),
            "output",
            tr(
                "Elle met sur papier ce que l'ordinateur lui envoie.",
                "It puts on paper what the computer sends it.",
            ),
        ),
        item(
            "sort-projector",
            tr("Le projecteur", "The projector"),
            "output",
            tr(
                "Il affiche l'image que l'ordinateur lui envoie.",
                "It displays the picture the computer sends it.",
            ),
        ),
        item(
            "sort-headset",
            tr("Le casque-micro", "The headset"),
            "both",
            tr(
                "Les écouteurs reçoivent du son, le micro en envoie.",
                "The earphones receive sound, the microphone sends it.",
            ),
        ),
        item(
            "sort-touchscreen",
            tr("L'écran tactile", "The touchscreen"),
            "both",
            tr(
                "Il affiche une image et envoie la position de tes doigts.",
                "It shows a picture and sends the position of your fingers.",
            ),
        ),
        item(
            "sort-usb-stick",
            tr("La clé USB", "The USB stick"),
            "storage",
            tr("Elle conserve des fichiers.", "It keeps files."),
        ),
        item(
            "sort-external-drive",
            tr("Le disque dur externe", "The external drive"),
            "storage",
            tr("Il conserve des fichiers.", "It keeps files."),
        ),
    ],
};

/// What kind of file is it?
pub static FILE_TYPES: Sorting = Sorting {
    bins: &[
        bin("document", tr("Document", "Document")),
        bin("image", tr("Image", "Picture")),
        bin("media", tr("Son ou vidéo", "Sound or video")),
        bin("program", tr("Programme", "Program")),
        bin("archive", tr("Archive compressée", "Compressed archive")),
    ],
    items: &[
        item(
            "ext-docx",
            same("rapport.docx"),
            "document",
            tr(
                ".docx : un texte mis en page avec Word.",
                ".docx: a text laid out with Word.",
            ),
        ),
        item(
            "ext-pdf",
            same("horaire.pdf"),
            "document",
            tr(
                ".pdf : un document qui a le même aspect partout.",
                ".pdf: a document that looks the same everywhere.",
            ),
        ),
        item(
            "ext-txt",
            same("notes.txt"),
            "document",
            tr(
                ".txt : du texte simple, sans mise en forme.",
                ".txt: plain text, without formatting.",
            ),
        ),
        item(
            "ext-xlsx",
            same("budget.xlsx"),
            "document",
            tr(
                ".xlsx : un tableau de calcul Excel.",
                ".xlsx: an Excel spreadsheet.",
            ),
        ),
        item(
            "ext-pptx",
            same("volcans.pptx"),
            "document",
            tr(
                ".pptx : une présentation PowerPoint.",
                ".pptx: a PowerPoint presentation.",
            ),
        ),
        item(
            "ext-jpg",
            same("plage.jpg"),
            "image",
            tr(".jpg : une photo.", ".jpg: a photo."),
        ),
        item(
            "ext-png",
            same("logo.png"),
            "image",
            tr(
                ".png : une image, souvent un dessin ou une capture d'écran.",
                ".png: a picture, often a drawing or a screenshot.",
            ),
        ),
        item(
            "ext-mp3",
            same("chanson.mp3"),
            "media",
            tr(
                ".mp3 : de la musique ou un enregistrement.",
                ".mp3: music or a recording.",
            ),
        ),
        item(
            "ext-mp4",
            same("match.mp4"),
            "media",
            tr(".mp4 : une vidéo.", ".mp4: a video."),
        ),
        item(
            "ext-exe",
            same("installer.exe"),
            "program",
            tr(
                ".exe : un programme. Ne l'ouvre que si tu es sûr de son origine !",
                ".exe: a program. Only open it if you are sure where it comes from!",
            ),
        ),
        item(
            "ext-jpg-exe",
            same("photo.jpg.exe"),
            "program",
            tr(
                "Seule la dernière extension compte : c'est un programme déguisé en photo. Un piège classique !",
                "Only the last extension counts: it is a program dressed up as a photo. A classic trap!",
            ),
        ),
        item(
            "ext-zip",
            same("photos.zip"),
            "archive",
            tr(
                ".zip : plusieurs fichiers réunis et compressés en un seul.",
                ".zip: several files packed and compressed into one.",
            ),
        ),
    ],
};

/// Cables to plug in.
pub static CABLES: &[Cable] = &[
    cable(
        "cable-power",
        tr(
            "Le câble qui vient de la prise murale",
            "The cable from the wall socket",
        ),
        &["power-socket"],
        tr(
            "Trois broches, une forme que rien d'autre n'utilise.",
            "Three pins, a shape nothing else uses.",
        ),
    ),
    cable(
        "cable-hdmi",
        tr(
            "Une télévision, avec un câble HDMI",
            "A television, with an HDMI cable",
        ),
        &["hdmi"],
        tr(
            "Le HDMI transporte l'image et le son.",
            "HDMI carries picture and sound.",
        ),
    ),
    cable(
        "cable-displayport",
        tr(
            "Un écran, avec un câble DisplayPort",
            "A screen, with a DisplayPort cable",
        ),
        &["displayport"],
        tr(
            "Regarde les coins : un seul est coupé.",
            "Look at the corners: only one is cut.",
        ),
    ),
    cable(
        "cable-vga",
        tr(
            "Un vieux projecteur, avec une fiche bleue",
            "An old projector, with a blue plug",
        ),
        &["vga"],
        tr(
            "Le VGA a 15 broches, sur trois rangées.",
            "VGA has 15 pins, in three rows.",
        ),
    ),
    cable(
        "cable-dvi",
        tr(
            "Un ancien écran, avec une large fiche blanche",
            "An older screen, with a wide white plug",
        ),
        &["dvi"],
        tr(
            "La longue broche plate est le signe du DVI.",
            "The long flat pin is the mark of DVI.",
        ),
    ),
    cable(
        "cable-mouse",
        tr("Une souris USB", "A USB mouse"),
        &["usb-a", "usb3"],
        tr(
            "N'importe quel port USB-A convient ; une souris n'a pas besoin du plus rapide.",
            "Any USB-A port will do; a mouse does not need the fastest one.",
        ),
    ),
    cable(
        "cable-drive",
        tr(
            "Un disque externe USB 3, le plus rapidement possible",
            "A USB 3 external drive, as fast as possible",
        ),
        &["usb3"],
        tr(
            "Languette bleue : USB 3, environ dix fois plus rapide que l'USB 2.0.",
            "Blue tab: USB 3, about ten times faster than USB 2.0.",
        ),
    ),
    cable(
        "cable-phone",
        tr(
            "Un téléphone récent, avec une petite fiche ovale",
            "A recent phone, with a small oval plug",
        ),
        &["usb-c"],
        tr(
            "L'USB-C se branche dans les deux sens.",
            "USB-C plugs in either way round.",
        ),
    ),
    cable(
        "cable-network",
        tr(
            "Le câble réseau qui vient de la box",
            "The network cable from the router",
        ),
        &["ethernet"],
        tr(
            "La fiche RJ45 a un clip qui fait « clic ».",
            "The RJ45 plug has a clip that clicks.",
        ),
    ),
    cable(
        "cable-speakers",
        tr(
            "Des haut-parleurs, avec une fiche jack verte",
            "Speakers, with a green jack plug",
        ),
        &["audio-out"],
        tr(
            "Vert avec vert : le son sort par là.",
            "Green with green: the sound comes out there.",
        ),
    ),
    cable(
        "cable-microphone",
        tr(
            "Un micro, avec une fiche jack rose",
            "A microphone, with a pink jack plug",
        ),
        &["mic-in"],
        tr(
            "Rose avec rose : le son entre par là.",
            "Pink with pink: the sound goes in there.",
        ),
    ),
    cable(
        "cable-antenna",
        tr("Une antenne Wi-Fi à visser", "A Wi-Fi antenna to screw on"),
        &["antenna"],
        tr(
            "Le filetage doré reçoit l'antenne.",
            "The golden thread takes the antenna.",
        ),
    ),
    cable(
        "cable-old-keyboard",
        tr(
            "Un très vieux clavier, avec une fiche ronde",
            "A very old keyboard, with a round plug",
        ),
        &["ps2"],
        tr(
            "Le PS/2 est rond, avec six petites broches.",
            "PS/2 is round, with six small pins.",
        ),
    ),
];

const fn q(id: &'static str, question: Tr, options: [Tr; 4], why: Tr) -> Choice {
    Choice {
        id,
        question,
        options,
        why,
    }
}

/// Units and the roles of memory and storage.
pub static UNITS: &[Choice] = &[
    q(
        "unit-byte",
        tr(
            "Combien de bits y a-t-il dans un octet ?",
            "How many bits are there in a byte?",
        ),
        [same("8"), same("2"), same("10"), same("100")],
        tr(
            "Un octet (byte) = 8 bits, chacun valant 0 ou 1.",
            "One byte = 8 bits, each worth 0 or 1.",
        ),
    ),
    q(
        "unit-order",
        tr(
            "Quelle liste va du plus petit au plus grand ?",
            "Which list goes from smallest to largest?",
        ),
        [
            tr("Ko, Mo, Go, To", "KB, MB, GB, TB"),
            tr("Mo, Ko, Go, To", "MB, KB, GB, TB"),
            tr("Go, Mo, To, Ko", "GB, MB, TB, KB"),
            tr("To, Go, Mo, Ko", "TB, GB, MB, KB"),
        ],
        tr(
            "Chaque unité vaut environ 1000 fois la précédente : kilo, méga, giga, téra.",
            "Each unit is about 1000 times the previous one: kilo, mega, giga, tera.",
        ),
    ),
    q(
        "unit-go",
        tr(
            "Environ combien de mégaoctets dans un gigaoctet ?",
            "About how many megabytes are in a gigabyte?",
        ),
        [same("1000"), same("10"), same("100"), same("1 000 000")],
        tr(
            "1 Go = 1000 Mo (ou 1024, selon la façon de compter).",
            "1 GB = 1000 MB (or 1024, depending on how you count).",
        ),
    ),
    q(
        "unit-photo",
        tr(
            "Quelle est la taille habituelle d'une photo de téléphone ?",
            "What is the usual size of a phone photo?",
        ),
        [
            tr("Quelques Mo", "A few MB"),
            tr("Quelques octets", "A few bytes"),
            tr("Quelques Go", "A few GB"),
            tr("Quelques To", "A few TB"),
        ],
        tr(
            "Entre 2 et 5 Mo : une clé de 32 Go peut en contenir des milliers.",
            "Between 2 and 5 MB: a 32 GB stick can hold thousands.",
        ),
    ),
    q(
        "unit-lost",
        tr(
            "L'ordinateur s'éteint d'un coup. Où était le texte non enregistré ?",
            "The computer suddenly switches off. Where was the unsaved text?",
        ),
        [
            tr(
                "Dans la mémoire vive, il est perdu",
                "In the memory (RAM), it is lost",
            ),
            tr("Sur le SSD, il est gardé", "On the SSD, it is kept"),
            tr("Dans l'écran", "In the screen"),
            tr("Dans la corbeille", "In the recycle bin"),
        ],
        tr(
            "La RAM s'efface sans courant. Enregistrer copie le texte sur le SSD.",
            "RAM is erased without power. Saving copies the text to the SSD.",
        ),
    ),
    q(
        "unit-ssd",
        tr(
            "Pourquoi remplacer un disque dur par un SSD ?",
            "Why replace a hard disk with an SSD?",
        ),
        [
            tr(
                "Windows et les programmes démarrent plus vite",
                "Windows and programs start faster",
            ),
            tr("L'écran devient plus grand", "The screen becomes larger"),
            tr("Internet est plus rapide", "The internet is faster"),
            tr("Le son est meilleur", "The sound is better"),
        ],
        tr(
            "Un SSD n'a aucune pièce mobile : il lit les fichiers bien plus vite.",
            "An SSD has no moving parts: it reads files much faster.",
        ),
    ),
    q(
        "unit-ram",
        tr(
            "Ton PC ralentit quand beaucoup de programmes sont ouverts. Que lui manque-t-il sans doute ?",
            "Your PC slows down when many programs are open. What does it probably lack?",
        ),
        [
            tr("De la mémoire vive", "Memory (RAM)"),
            tr("Un écran plus grand", "A larger screen"),
            tr("Une imprimante", "A printer"),
            tr("Des ports USB", "USB ports"),
        ],
        tr(
            "Chaque programme ouvert occupe de la RAM. Quand elle est pleine, tout ralentit.",
            "Each open program takes up RAM. When it is full, everything slows down.",
        ),
    ),
    q(
        "unit-os",
        tr("Windows, qu'est-ce que c'est ?", "What is Windows?"),
        [
            tr(
                "Un système d'exploitation (un logiciel)",
                "An operating system (software)",
            ),
            tr(
                "Un composant de la carte mère",
                "A component of the motherboard",
            ),
            tr("Un site web", "A website"),
            tr("Une marque d'écran", "A brand of screen"),
        ],
        tr(
            "Le système d'exploitation fait le lien entre le matériel, les programmes et toi. Il en existe d'autres : macOS, Linux, Android…",
            "The operating system links the hardware, the programs and you. There are others: macOS, Linux, Android…",
        ),
    ),
    q(
        "unit-hardware",
        tr(
            "Lequel de ces éléments est du matériel (hardware) ?",
            "Which of these is hardware?",
        ),
        [
            tr("Le processeur", "The processor"),
            same("Windows"),
            tr("Un navigateur web", "A web browser"),
            tr("Un fichier", "A file"),
        ],
        tr(
            "Le matériel se touche. Les logiciels (software) sont des instructions.",
            "Hardware can be touched. Software is made of instructions.",
        ),
    ),
];

/// Keyboard shortcuts.
pub static SHORTCUTS: &[Choice] = &[
    q(
        "key-copy",
        tr(
            "Quel raccourci copie l'élément sélectionné ?",
            "Which shortcut copies the selected item?",
        ),
        [
            same("Ctrl + C"),
            same("Ctrl + V"),
            same("Ctrl + X"),
            same("Ctrl + P"),
        ],
        tr("C comme copier.", "C for copy."),
    ),
    q(
        "key-paste",
        tr(
            "Quel raccourci colle ce qui a été copié ?",
            "Which shortcut pastes what was copied?",
        ),
        [
            same("Ctrl + V"),
            same("Ctrl + C"),
            same("Ctrl + Z"),
            same("Ctrl + S"),
        ],
        tr("V est juste à côté du C.", "V is right next to C."),
    ),
    q(
        "key-cut",
        tr(
            "Quel raccourci coupe (pour déplacer) ?",
            "Which shortcut cuts (to move something)?",
        ),
        [
            same("Ctrl + X"),
            same("Ctrl + C"),
            same("Ctrl + F"),
            same("Ctrl + A"),
        ],
        tr(
            "X ressemble à une paire de ciseaux.",
            "X looks like a pair of scissors.",
        ),
    ),
    q(
        "key-undo",
        tr(
            "Tu viens de faire une erreur. Quel raccourci l'annule ?",
            "You have just made a mistake. Which shortcut undoes it?",
        ),
        [
            same("Ctrl + Z"),
            same("Ctrl + A"),
            same("Ctrl + S"),
            same("Alt + F4"),
        ],
        tr(
            "Ctrl + Z annule, Ctrl + Y rétablit.",
            "Ctrl + Z undoes, Ctrl + Y redoes.",
        ),
    ),
    q(
        "key-save",
        tr(
            "Quel raccourci enregistre ton travail ?",
            "Which shortcut saves your work?",
        ),
        [
            same("Ctrl + S"),
            same("Ctrl + E"),
            same("Ctrl + P"),
            same("Ctrl + N"),
        ],
        tr(
            "S comme « save ». À utiliser très souvent !",
            "S for save. Use it very often!",
        ),
    ),
    q(
        "key-all",
        tr(
            "Quel raccourci sélectionne tout ?",
            "Which shortcut selects everything?",
        ),
        [
            same("Ctrl + A"),
            same("Ctrl + T"),
            same("Ctrl + V"),
            same("Ctrl + F"),
        ],
        tr("A comme « all » (tout).", "A for all."),
    ),
    q(
        "key-find",
        tr(
            "Quel raccourci cherche un mot dans une page ?",
            "Which shortcut looks for a word in a page?",
        ),
        [
            same("Ctrl + F"),
            same("Ctrl + C"),
            same("Ctrl + X"),
            same("Ctrl + Z"),
        ],
        tr("F comme « find » (trouver).", "F for find."),
    ),
    q(
        "key-switch",
        tr(
            "Comment passer d'une fenêtre ouverte à l'autre ?",
            "How do you switch from one open window to another?",
        ),
        [
            same("Alt + Tab"),
            same("Ctrl + S"),
            same("Alt + F4"),
            same("Ctrl + P"),
        ],
        tr(
            "Garde Alt enfoncé et appuie plusieurs fois sur Tab.",
            "Hold Alt and press Tab several times.",
        ),
    ),
    q(
        "key-lock",
        tr(
            "Tu quittes ton PC un moment. Comment verrouiller la session ?",
            "You are leaving your PC for a moment. How do you lock it?",
        ),
        [
            same("Windows + L"),
            same("Windows + E"),
            same("Windows + D"),
            same("Ctrl + L"),
        ],
        tr(
            "L comme « lock ». Personne ne peut alors utiliser ton compte.",
            "L for lock. Then nobody can use your account.",
        ),
    ),
    q(
        "key-explorer",
        tr(
            "Quel raccourci ouvre l'Explorateur de fichiers ?",
            "Which shortcut opens File Explorer?",
        ),
        [
            same("Windows + E"),
            same("Windows + L"),
            same("Windows + P"),
            same("Ctrl + E"),
        ],
        tr("E comme Explorateur.", "E for Explorer."),
    ),
    q(
        "key-desktop",
        tr(
            "Quel raccourci montre le bureau ?",
            "Which shortcut shows the desktop?",
        ),
        [
            same("Windows + D"),
            same("Windows + E"),
            same("Ctrl + D"),
            same("Alt + Tab"),
        ],
        tr(
            "D comme « desktop ». Une deuxième fois, et les fenêtres reviennent.",
            "D for desktop. Once more, and the windows come back.",
        ),
    ),
    q(
        "key-screenshot",
        tr(
            "Comment capturer une partie de l'écran ?",
            "How do you capture part of the screen?",
        ),
        [
            same("Windows + Maj/Shift + S"),
            same("Ctrl + P"),
            same("Windows + L"),
            same("Alt + F4"),
        ],
        tr(
            "L'écran s'assombrit : dessine ensuite la zone avec la souris.",
            "The screen dims: then draw the area with the mouse.",
        ),
    ),
];

/// The name of a subject of this file.
pub fn subject_name(id: &str) -> Option<Tr> {
    let items = PERIPHERALS.items.iter().chain(FILE_TYPES.items);
    items
        .map(|i| (i.id, i.name))
        .chain(CABLES.iter().map(|c| (c.id, c.name)))
        .chain(UNITS.iter().chain(SHORTCUTS).map(|c| (c.id, c.question)))
        .find(|(i, _)| *i == id)
        .map(|(_, name)| name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parts;

    #[test]
    fn the_material_is_consistent() {
        for s in [&PERIPHERALS, &FILE_TYPES] {
            for i in s.items {
                assert!(s.bins.iter().any(|b| b.id == i.bin), "{}", i.id);
            }
            for b in s.bins {
                assert!(s.items.iter().any(|i| i.bin == b.id), "{} is empty", b.id);
            }
        }
        for c in CABLES {
            assert!(!c.ports.is_empty());
            for p in c.ports {
                assert!(parts::PORTS.parts.iter().any(|x| x.id == *p), "{p}");
            }
        }
        for c in UNITS.iter().chain(SHORTCUTS) {
            for (i, a) in c.options.iter().enumerate() {
                assert!(
                    c.options[..i].iter().all(|b| b != a),
                    "{}: same answer twice",
                    c.id
                );
            }
        }
    }

    #[test]
    fn subjects_are_unique() {
        let mut ids: Vec<&str> = PERIPHERALS
            .items
            .iter()
            .chain(FILE_TYPES.items)
            .map(|i| i.id)
            .collect();
        ids.extend(CABLES.iter().map(|c| c.id));
        ids.extend(UNITS.iter().chain(SHORTCUTS).map(|c| c.id));
        ids.extend(parts::SCENES.iter().flat_map(|s| s.parts).map(|p| p.id));
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }
}
