//! The scenes: what there is to see, what it is called and what it is for.
//!
//! The drawings are in the UI crate; a test there checks that every part is drawn. Part ids
//! are stored with the students' results (what they missed): never rename one.

use crate::{Tr, tr};

/// Something to recognise in a scene.
#[derive(Debug, PartialEq, Eq)]
pub struct Part {
    /// Stable id, unique over all scenes.
    pub id: &'static str,
    /// Its name.
    pub name: Tr,
    /// What it is for, without naming it (also used as a question).
    pub role: Tr,
    /// Something worth knowing.
    pub tip: Tr,
}

/// An illustrated scene.
#[derive(Debug, PartialEq, Eq)]
pub struct Scene {
    /// Stable id.
    pub id: &'static str,
    /// Its title.
    pub title: Tr,
    /// Its parts, in the order in which they are presented.
    pub parts: &'static [Part],
}

const fn p(id: &'static str, name: Tr, role: Tr, tip: Tr) -> Part {
    Part {
        id,
        name,
        role,
        tip,
    }
}

/// The part with an id, in any scene.
pub fn part(id: &str) -> Option<&'static Part> {
    SCENES.iter().flat_map(|s| s.parts).find(|p| p.id == id)
}

/// The workstation.
pub static DESK: Scene = Scene {
    id: "desk",
    title: tr("Le poste de travail", "The workstation"),
    parts: &[
        p(
            "tower",
            tr("L'unité centrale (la tour)", "The system unit (the tower)"),
            tr(
                "Le boîtier qui contient les composants qui calculent et enregistrent.",
                "The case holding the components that compute and store.",
            ),
            tr(
                "On l'appelle souvent « l'ordinateur », alors que l'écran n'en est qu'un accessoire. Dans un portable, tout est réuni sous le clavier.",
                "People often call it \"the computer\"; the screen is only an accessory. In a laptop, everything sits under the keyboard.",
            ),
        ),
        p(
            "router",
            tr("Le routeur (la box)", "The router"),
            tr(
                "Il relie les appareils de la maison entre eux et à Internet, par câble ou en Wi-Fi.",
                "It connects the devices in the house to each other and to the internet, by cable or Wi-Fi.",
            ),
            tr(
                "Wi-Fi et Internet, ce n'est pas la même chose : le Wi-Fi est le lien sans fil avec la box, pas Internet lui-même.",
                "Wi-Fi and the internet are different things: Wi-Fi is the wireless link to the router, not the internet itself.",
            ),
        ),
        p(
            "external-drive",
            tr("Le disque dur externe", "The external drive"),
            tr(
                "Il enregistre de grandes quantités de fichiers en dehors de l'ordinateur.",
                "It stores large amounts of files outside the computer.",
            ),
            tr(
                "Idéal pour une sauvegarde : si l'ordinateur tombe en panne, tes fichiers existent encore ailleurs.",
                "Ideal for a backup: if the computer breaks down, your files still exist elsewhere.",
            ),
        ),
        p(
            "projector",
            tr("Le projecteur", "The projector"),
            tr(
                "Il affiche l'image de l'ordinateur en très grand sur un mur ou une toile.",
                "It shows the computer's picture very large on a wall or a screen.",
            ),
            tr(
                "Le raccourci Windows + P choisit ce qu'il affiche : la même image que l'écran, ou une autre.",
                "The shortcut Windows + P chooses what it shows: the same picture as the screen, or another one.",
            ),
        ),
        p(
            "monitor",
            tr("L'écran (le moniteur)", "The screen (the monitor)"),
            tr(
                "Il affiche les images envoyées par l'ordinateur.",
                "It displays the pictures sent by the computer.",
            ),
            tr(
                "Sa taille se mesure en pouces, en diagonale : 24 pouces font environ 61 cm.",
                "Its size is measured diagonally, in inches: 24 inches is about 61 cm.",
            ),
        ),
        p(
            "webcam",
            tr("La webcam", "The webcam"),
            tr(
                "Elle filme l'utilisateur, par exemple pour un appel vidéo.",
                "It films the user, for example for a video call.",
            ),
            tr(
                "Un petit voyant indique en général qu'elle filme. Un cache protège ta vie privée.",
                "A small light usually shows that it is filming. A cover protects your privacy.",
            ),
        ),
        p(
            "keyboard",
            tr("Le clavier", "The keyboard"),
            tr(
                "Il sert à écrire du texte et à donner des ordres avec des raccourcis.",
                "It is used to type text and to give commands with shortcuts.",
            ),
            tr(
                "En Belgique, les claviers sont AZERTY : ce sont les six premières lettres.",
                "Belgian keyboards are AZERTY: those are the first six letters.",
            ),
        ),
        p(
            "mouse",
            tr("La souris", "The mouse"),
            tr(
                "Elle déplace le pointeur ; ses boutons servent à sélectionner et à ouvrir.",
                "It moves the pointer; its buttons select and open things.",
            ),
            tr(
                "Clic gauche : sélectionner. Double-clic : ouvrir. Clic droit : afficher un menu.",
                "Left click: select. Double click: open. Right click: show a menu.",
            ),
        ),
        p(
            "speakers",
            tr("Le haut-parleur (l'enceinte)", "The speaker"),
            tr(
                "Il diffuse les sons de l'ordinateur dans la pièce.",
                "It plays the computer's sounds in the room.",
            ),
            tr(
                "Beaucoup d'écrans et tous les portables en contiennent de petits.",
                "Many screens and all laptops contain small ones.",
            ),
        ),
        p(
            "headset",
            tr("Le casque-micro", "The headset"),
            tr(
                "Il permet à la fois d'écouter et de parler.",
                "It lets you both listen and talk.",
            ),
            tr(
                "Il envoie du son et en reçoit : c'est un périphérique d'entrée ET de sortie.",
                "It sends sound and receives it: it is an input AND an output device.",
            ),
        ),
        p(
            "microphone",
            tr("Le microphone", "The microphone"),
            tr(
                "Il capte la voix et les sons pour l'ordinateur.",
                "It captures voices and sounds for the computer.",
            ),
            tr(
                "Il transforme les vibrations de l'air en signal électrique, puis en nombres.",
                "It turns vibrations of the air into an electric signal, then into numbers.",
            ),
        ),
        p(
            "touchscreen",
            tr("L'écran tactile", "The touchscreen"),
            tr(
                "Il affiche une image et réagit au toucher des doigts.",
                "It shows a picture and reacts to the touch of fingers.",
            ),
            tr(
                "Comme celui d'un téléphone : il affiche (sortie) et reçoit tes gestes (entrée).",
                "Like the one on a phone: it displays (output) and receives your gestures (input).",
            ),
        ),
        p(
            "printer",
            tr("L'imprimante", "The printer"),
            tr(
                "Elle met un document sur papier.",
                "It puts a document on paper.",
            ),
            tr(
                "À jet d'encre (gouttes d'encre liquide) ou laser (poudre appelée toner).",
                "Inkjet (drops of liquid ink) or laser (a powder called toner).",
            ),
        ),
        p(
            "scanner",
            tr("Le scanner", "The scanner"),
            tr(
                "Il transforme une feuille de papier en image sur l'ordinateur.",
                "It turns a sheet of paper into a picture on the computer.",
            ),
            tr(
                "C'est l'inverse de l'imprimante. Les appareils « multifonctions » réunissent les deux.",
                "It is the opposite of a printer. \"All-in-one\" devices combine both.",
            ),
        ),
        p(
            "usb-stick",
            tr("La clé USB", "The USB stick"),
            tr(
                "Elle transporte des fichiers d'un ordinateur à un autre dans la poche.",
                "It carries files from one computer to another in your pocket.",
            ),
            tr(
                "Avant de la retirer, éjecte-la. Et n'ouvre jamais une clé trouvée par terre !",
                "Eject it before pulling it out. And never open a stick found on the ground!",
            ),
        ),
    ],
};

/// The ports.
pub static PORTS: Scene = Scene {
    id: "ports",
    title: tr("Les ports", "The ports"),
    parts: &[
        p(
            "power-socket",
            tr("La prise d'alimentation", "The power socket"),
            tr(
                "Elle amène l'électricité à l'ordinateur.",
                "It brings electricity to the computer.",
            ),
            tr(
                "C'est la seule prise de l'appareil reliée au courant de 230 volts.",
                "It is the only socket of the machine connected to 230-volt mains.",
            ),
        ),
        p(
            "power-switch",
            tr(
                "L'interrupteur de l'alimentation",
                "The power supply switch",
            ),
            tr(
                "Il coupe complètement le courant, avec les positions I et O.",
                "It cuts the electricity completely, with positions I and O.",
            ),
            tr(
                "I = allumé, O = éteint. Si un PC « mort » ne démarre pas, vérifie-le d'abord !",
                "I = on, O = off. If a \"dead\" PC will not start, check it first!",
            ),
        ),
        p(
            "ps2",
            tr("Le port PS/2", "The PS/2 port"),
            tr(
                "Une ancienne prise ronde pour le clavier ou la souris.",
                "An old round socket for the keyboard or the mouse.",
            ),
            tr(
                "Remplacé par l'USB. Violet pour le clavier, vert pour la souris.",
                "Replaced by USB. Purple for the keyboard, green for the mouse.",
            ),
        ),
        p(
            "usb-a",
            tr("Le port USB-A (USB 2.0)", "The USB-A port (USB 2.0)"),
            tr(
                "La prise rectangulaire courante, à languette noire, pour le clavier, la souris…",
                "The common rectangular socket, with a black tab, for the keyboard, the mouse…",
            ),
            tr(
                "USB veut dire Universal Serial Bus. La fiche n'entre que dans un sens.",
                "USB stands for Universal Serial Bus. The plug only fits one way round.",
            ),
        ),
        p(
            "usb3",
            tr("Le port USB 3", "The USB 3 port"),
            tr(
                "La même forme que l'USB-A, mais bien plus rapide : sa languette est souvent bleue.",
                "The same shape as USB-A but much faster: its tab is often blue.",
            ),
            tr(
                "Branche plutôt ici une clé USB ou un disque externe : la copie sera plus rapide.",
                "Plug a USB stick or an external drive here: copying will be faster.",
            ),
        ),
        p(
            "usb-c",
            tr("Le port USB-C", "The USB-C port"),
            tr(
                "Une petite prise ovale qui accepte la fiche dans les deux sens.",
                "A small oval socket that takes the plug either way round.",
            ),
            tr(
                "Selon l'appareil, elle peut transporter des données, l'image et le courant de charge.",
                "Depending on the device, it can carry data, pictures and charging power.",
            ),
        ),
        p(
            "ethernet",
            tr("Le port Ethernet (RJ45)", "The Ethernet port (RJ45)"),
            tr(
                "Il relie l'ordinateur au réseau par un câble.",
                "It connects the computer to the network with a cable.",
            ),
            tr(
                "Plus stable que le Wi-Fi. Ses voyants clignotent quand des données passent.",
                "Steadier than Wi-Fi. Its lights blink when data goes through.",
            ),
        ),
        p(
            "antenna",
            tr("Les prises d'antenne Wi-Fi", "The Wi-Fi antenna connectors"),
            tr(
                "On y visse les antennes pour le réseau sans fil.",
                "The antennas for the wireless network are screwed on here.",
            ),
            tr(
                "Sans ses antennes, l'ordinateur capte très mal le Wi-Fi.",
                "Without its antennas, the computer hardly picks up Wi-Fi.",
            ),
        ),
        p(
            "mic-in",
            tr("L'entrée micro (rose)", "The microphone input (pink)"),
            tr(
                "Une petite prise ronde rose qui reçoit le son d'un micro.",
                "A small round pink socket that receives sound from a microphone.",
            ),
            tr(
                "Cette prise s'appelle un « jack » ; elle mesure 3,5 mm.",
                "This socket is called a \"jack\"; it measures 3.5 mm.",
            ),
        ),
        p(
            "audio-out",
            tr("La sortie audio (verte)", "The audio output (green)"),
            tr(
                "Une petite prise ronde verte qui envoie le son aux haut-parleurs.",
                "A small round green socket that sends sound to the speakers.",
            ),
            tr(
                "Pas de son ? Vérifie que la fiche est bien dans la prise verte.",
                "No sound? Check that the plug is in the green socket.",
            ),
        ),
        p(
            "hdmi",
            tr("Le port HDMI", "The HDMI port"),
            tr(
                "Il envoie l'image et le son vers un écran ou une télévision.",
                "It sends picture and sound to a screen or a television.",
            ),
            tr(
                "Un seul câble pour l'image et le son. Ses deux coins du bas sont coupés.",
                "One cable for picture and sound. Its two lower corners are cut.",
            ),
        ),
        p(
            "displayport",
            tr("Le DisplayPort", "The DisplayPort"),
            tr(
                "Il envoie l'image à un écran ; un seul de ses coins est coupé.",
                "It sends the picture to a screen; only one of its corners is cut.",
            ),
            tr(
                "Courant sur les écrans d'ordinateur. Son câble se verrouille : appuie sur le clip pour le retirer.",
                "Common on computer screens. Its cable locks: press the clip to remove it.",
            ),
        ),
        p(
            "dvi",
            tr("Le port DVI", "The DVI port"),
            tr(
                "Une ancienne grande prise blanche pour écran, avec une longue fente et beaucoup de trous.",
                "An older large white screen socket with a long slot and many holes.",
            ),
            tr(
                "Il a remplacé le VGA, puis le HDMI et le DisplayPort l'ont remplacé.",
                "It replaced VGA, then HDMI and DisplayPort replaced it.",
            ),
        ),
        p(
            "vga",
            tr("Le port VGA", "The VGA port"),
            tr(
                "Une ancienne prise bleue à 15 trous, pour écrans et projecteurs.",
                "An old blue socket with 15 holes, for screens and projectors.",
            ),
            tr(
                "Il date de 1987 et transporte l'image sans le son. On le voit encore sur de vieux projecteurs.",
                "It dates from 1987 and carries the picture without sound. Old projectors still have it.",
            ),
        ),
    ],
};

/// Inside the case.
pub static INSIDE: Scene = Scene {
    id: "inside",
    title: tr("Dans le boîtier", "Inside the case"),
    parts: &[
        p(
            "case",
            tr("Le boîtier", "The case"),
            tr(
                "La coque de métal qui protège et maintient tous les composants.",
                "The metal shell that protects and holds all the components.",
            ),
            tr(
                "Avant de l'ouvrir : éteins, débranche, et touche du métal pour décharger l'électricité statique.",
                "Before opening it: switch off, unplug, and touch metal to discharge static electricity.",
            ),
        ),
        p(
            "motherboard",
            tr("La carte mère", "The motherboard"),
            tr(
                "La grande carte qui relie tous les composants entre eux.",
                "The large board that connects all the components together.",
            ),
            tr(
                "Ses fines lignes sont des pistes de cuivre : les routes des données.",
                "Its thin lines are copper tracks: the roads of the data.",
            ),
        ),
        p(
            "cpu",
            tr("Le processeur (CPU)", "The processor (CPU)"),
            tr(
                "Il exécute les instructions des programmes : c'est lui qui calcule.",
                "It carries out the programs' instructions: it does the computing.",
            ),
            tr(
                "Sa vitesse s'exprime en gigahertz : 4 GHz, c'est 4 milliards de battements par seconde.",
                "Its speed is given in gigahertz: 4 GHz is 4 billion ticks per second.",
            ),
        ),
        p(
            "cooler",
            tr("Le ventirad (refroidisseur)", "The CPU cooler"),
            tr(
                "Il évacue la chaleur du processeur, avec du métal et un ventilateur.",
                "It removes the processor's heat, with metal and a fan.",
            ),
            tr(
                "Ici il est démonté pour montrer le processeur ; normalement il est posé dessus.",
                "It is taken off here to show the processor; normally it sits on top of it.",
            ),
        ),
        p(
            "ram",
            tr("La mémoire vive (RAM)", "The memory (RAM)"),
            tr(
                "Elle garde les données des programmes ouverts, et s'efface quand on éteint.",
                "It holds the data of open programs, and is erased when the power goes off.",
            ),
            tr(
                "C'est la table de travail : plus elle est grande, plus on peut ouvrir de choses à la fois.",
                "It is the work table: the larger it is, the more things you can have open at once.",
            ),
        ),
        p(
            "ssd",
            tr("Le SSD (M.2)", "The SSD (M.2)"),
            tr(
                "Il enregistre Windows, les programmes et les fichiers sur des puces, très rapidement.",
                "It stores Windows, programs and files on chips, very quickly.",
            ),
            tr(
                "Rien ne bouge dedans : il est silencieux et résiste mieux aux chocs qu'un disque dur.",
                "Nothing moves inside: it is silent and withstands knocks better than a hard disk.",
            ),
        ),
        p(
            "sata",
            tr("Les ports SATA", "The SATA ports"),
            tr(
                "Ils relient les disques à la carte mère par un câble plat.",
                "They connect the drives to the motherboard with a flat cable.",
            ),
            tr(
                "Il faut deux câbles par disque : un pour les données, un pour le courant.",
                "Each drive needs two cables: one for data, one for power.",
            ),
        ),
        p(
            "pcie",
            tr("Le port d'extension PCI Express", "The PCI Express slot"),
            tr(
                "Une longue fente où l'on ajoute une carte (graphique, son, réseau…).",
                "A long slot where a card is added (graphics, sound, network…).",
            ),
            tr(
                "Grâce à lui, on peut améliorer un PC sans tout remplacer.",
                "Thanks to it, a PC can be upgraded without replacing everything.",
            ),
        ),
        p(
            "gpu",
            tr("La carte graphique (GPU)", "The graphics card (GPU)"),
            tr(
                "Elle calcule les images affichées à l'écran, surtout dans les jeux et la 3D.",
                "It computes the pictures shown on the screen, especially in games and 3D.",
            ),
            tr(
                "Elle sert aussi à l'intelligence artificielle, car elle fait des milliers de calculs en même temps.",
                "It is also used for artificial intelligence, as it does thousands of computations at once.",
            ),
        ),
        p(
            "battery",
            tr("La pile", "The battery"),
            tr(
                "Elle garde l'heure et les réglages de base quand l'ordinateur est débranché.",
                "It keeps the time and basic settings when the computer is unplugged.",
            ),
            tr(
                "Un vieux PC qui oublie l'heure à chaque démarrage a sans doute une pile vide.",
                "An old PC that forgets the time at each start probably has an empty battery.",
            ),
        ),
        p(
            "power-connector",
            tr("Le connecteur d'alimentation", "The power connector"),
            tr(
                "Il amène le courant de l'alimentation à la carte mère, par un gros faisceau de fils.",
                "It brings power from the power supply to the motherboard, through a thick bundle of wires.",
            ),
            tr(
                "Il a 24 broches et un clip, pour ne pas le brancher à l'envers.",
                "It has 24 pins and a clip, so that it cannot be plugged in backwards.",
            ),
        ),
        p(
            "fan",
            tr("Le ventilateur du boîtier", "The case fan"),
            tr(
                "Il fait circuler l'air frais dans l'ordinateur.",
                "It moves fresh air through the computer.",
            ),
            tr(
                "La poussière le bouche : un nettoyage de temps en temps évite la surchauffe et le bruit.",
                "Dust clogs it: cleaning it now and then avoids overheating and noise.",
            ),
        ),
        p(
            "psu",
            tr("Le bloc d'alimentation", "The power supply"),
            tr(
                "Il transforme le 230 volts de la prise en basses tensions pour les composants.",
                "It turns the 230 volts of the wall socket into low voltages for the components.",
            ),
            tr(
                "Ne l'ouvre jamais, même débranché : il garde une charge dangereuse.",
                "Never open it, even unplugged: it keeps a dangerous charge.",
            ),
        ),
        p(
            "hdd",
            tr("Le disque dur", "The hard disk"),
            tr(
                "Il enregistre beaucoup de fichiers sur des plateaux qui tournent.",
                "It stores many files on spinning platters.",
            ),
            tr(
                "Moins cher mais plus lent qu'un SSD, et fragile aux chocs. Il garde tout, même éteint.",
                "Cheaper but slower than an SSD, and sensitive to knocks. It keeps everything, even when off.",
            ),
        ),
    ],
};

/// The Windows desktop.
pub static DESKTOP: Scene = Scene {
    id: "desktop",
    title: tr("Le bureau de Windows", "The Windows desktop"),
    parts: &[
        p(
            "desktop",
            tr("Le bureau", "The desktop"),
            tr(
                "Le premier écran de Windows, où l'on pose des icônes et où s'ouvrent les fenêtres.",
                "The first screen of Windows, where icons are placed and windows open.",
            ),
            tr(
                "C'est un vrai dossier de l'ordinateur ! Trop rempli, il devient vite illisible.",
                "It is a real folder on the computer! When too full, it soon becomes unreadable.",
            ),
        ),
        p(
            "recycle-bin",
            tr("La corbeille", "The recycle bin"),
            tr(
                "Elle garde les fichiers supprimés jusqu'à ce qu'on la vide.",
                "It keeps deleted files until it is emptied.",
            ),
            tr(
                "Supprimé par erreur ? Ouvre-la, clic droit sur le fichier, « Restaurer ».",
                "Deleted by mistake? Open it, right-click the file, \"Restore\".",
            ),
        ),
        p(
            "folder",
            tr("Un dossier", "A folder"),
            tr(
                "Il sert à ranger des fichiers, et même d'autres dossiers.",
                "It is used to organise files, and even other folders.",
            ),
            tr(
                "Comme une farde dans ton cartable : donne-lui un nom clair.",
                "Like a binder in your school bag: give it a clear name.",
            ),
        ),
        p(
            "file",
            tr("Un fichier", "A file"),
            tr(
                "Un document enregistré : un texte, une image, une chanson…",
                "A saved document: a text, a picture, a song…",
            ),
            tr(
                "Son icône montre en général le programme qui l'ouvrira.",
                "Its icon usually shows the program that will open it.",
            ),
        ),
        p(
            "shortcut",
            tr("Un raccourci", "A shortcut"),
            tr(
                "Une icône avec une petite flèche, qui ouvre un élément rangé ailleurs.",
                "An icon with a small arrow that opens something kept elsewhere.",
            ),
            tr(
                "Supprimer le raccourci ne supprime pas le programme ni le fichier.",
                "Deleting the shortcut does not delete the program or the file.",
            ),
        ),
        p(
            "context-menu",
            tr("Le menu contextuel", "The context menu"),
            tr(
                "Le menu qui apparaît avec un clic droit, adapté à l'endroit où l'on clique.",
                "The menu shown by a right click, suited to the place you click.",
            ),
            tr(
                "Perdu ? Un clic droit montre presque toujours ce qu'on peut faire.",
                "Lost? A right click nearly always shows what can be done.",
            ),
        ),
        p(
            "pointer",
            tr("Le pointeur", "The pointer"),
            tr(
                "La petite flèche qui suit les mouvements de la souris.",
                "The small arrow that follows the movements of the mouse.",
            ),
            tr(
                "Il change de forme : une main sur un lien, une barre dans un texte, un cercle quand il faut attendre.",
                "It changes shape: a hand on a link, a bar in a text, a circle when you must wait.",
            ),
        ),
        p(
            "taskbar",
            tr("La barre des tâches", "The taskbar"),
            tr(
                "La bande en bas de l'écran, avec les programmes ouverts et épinglés.",
                "The strip at the bottom of the screen, with open and pinned programs.",
            ),
            tr(
                "Un petit trait sous une icône montre que le programme est ouvert.",
                "A small line under an icon shows that the program is open.",
            ),
        ),
        p(
            "start",
            tr("Le bouton Démarrer", "The Start button"),
            tr(
                "Il ouvre le menu qui contient tous les programmes et le bouton pour éteindre.",
                "It opens the menu with all the programs and the power button.",
            ),
            tr(
                "La touche Windows du clavier fait la même chose.",
                "The Windows key on the keyboard does the same.",
            ),
        ),
        p(
            "search",
            tr("La recherche", "The search box"),
            tr(
                "On y tape un nom pour retrouver un programme, un fichier ou un réglage.",
                "Type a name here to find a program, a file or a setting.",
            ),
            tr(
                "Encore plus rapide : appuie sur la touche Windows et écris directement.",
                "Even faster: press the Windows key and just start typing.",
            ),
        ),
        p(
            "pinned",
            tr("Les programmes épinglés", "The pinned programs"),
            tr(
                "Des icônes toujours visibles dans la barre, pour lancer ses programmes favoris.",
                "Icons always visible in the bar, to start your favourite programs.",
            ),
            tr(
                "Clic droit sur un programme ouvert : « Épingler à la barre des tâches ».",
                "Right-click an open program: \"Pin to taskbar\".",
            ),
        ),
        p(
            "network",
            tr("L'icône du réseau", "The network icon"),
            tr(
                "Elle montre si l'ordinateur est connecté, et permet de choisir un Wi-Fi.",
                "It shows whether the computer is connected, and lets you choose a Wi-Fi network.",
            ),
            tr(
                "Un globe barré à la place des ondes signifie : pas d'accès à Internet.",
                "A crossed-out globe instead of the waves means: no internet access.",
            ),
        ),
        p(
            "volume",
            tr("L'icône du volume", "The volume icon"),
            tr(
                "Elle règle la force du son ou le coupe.",
                "It sets how loud the sound is, or mutes it.",
            ),
            tr(
                "Une petite croix à côté du haut-parleur : le son est coupé.",
                "A small cross next to the speaker: the sound is off.",
            ),
        ),
        p(
            "clock",
            tr("L'horloge", "The clock"),
            tr(
                "Elle affiche l'heure et la date ; un clic ouvre le calendrier.",
                "It shows the time and date; a click opens the calendar.",
            ),
            tr(
                "C'est aussi là que Windows affiche les notifications.",
                "Windows shows notifications there too.",
            ),
        ),
    ],
};

/// A File Explorer window.
pub static EXPLORER: Scene = Scene {
    id: "explorer",
    title: tr("Une fenêtre de l'Explorateur", "A File Explorer window"),
    parts: &[
        p(
            "title-bar",
            tr("La barre de titre", "The title bar"),
            tr(
                "Le haut de la fenêtre : on la fait glisser pour déplacer la fenêtre.",
                "The top of the window: drag it to move the window.",
            ),
            tr(
                "Un double-clic dessus agrandit la fenêtre.",
                "Double-clicking it maximises the window.",
            ),
        ),
        p(
            "tab",
            tr("Un onglet", "A tab"),
            tr(
                "Il permet d'ouvrir plusieurs dossiers dans la même fenêtre.",
                "It lets you open several folders in the same window.",
            ),
            tr(
                "Comme dans un navigateur web : Ctrl + T en ouvre un nouveau.",
                "As in a web browser: Ctrl + T opens a new one.",
            ),
        ),
        p(
            "minimize",
            tr("Le bouton Réduire", "The Minimise button"),
            tr(
                "Il cache la fenêtre dans la barre des tâches, sans la fermer.",
                "It hides the window in the taskbar without closing it.",
            ),
            tr(
                "Pour la retrouver, clique sur son icône dans la barre des tâches.",
                "To get it back, click its icon in the taskbar.",
            ),
        ),
        p(
            "maximize",
            tr("Le bouton Agrandir", "The Maximise button"),
            tr(
                "Il donne à la fenêtre tout l'écran ; un second clic lui rend sa taille.",
                "It gives the window the whole screen; a second click restores its size.",
            ),
            tr(
                "Windows + flèche gauche place la fenêtre sur la moitié de l'écran.",
                "Windows + left arrow puts the window on half of the screen.",
            ),
        ),
        p(
            "close",
            tr("Le bouton Fermer", "The Close button"),
            tr(
                "La croix qui ferme la fenêtre.",
                "The cross that closes the window.",
            ),
            tr(
                "Si le travail n'est pas enregistré, le programme demande quoi faire : lis avant de cliquer !",
                "If your work is not saved, the program asks what to do: read before clicking!",
            ),
        ),
        p(
            "back",
            tr("Les flèches de navigation", "The navigation arrows"),
            tr(
                "Elles reviennent au dossier précédent, ou remontent d'un niveau.",
                "They go back to the previous folder, or up one level.",
            ),
            tr(
                "La flèche vers le haut ouvre le dossier qui contient celui-ci.",
                "The up arrow opens the folder containing this one.",
            ),
        ),
        p(
            "address-bar",
            tr("La barre d'adresse", "The address bar"),
            tr(
                "Elle montre le chemin du dossier ouvert.",
                "It shows the path of the open folder.",
            ),
            tr(
                "Le chemin se lit de gauche à droite : Ce PC › Documents › École.",
                "Read the path from left to right: This PC › Documents › School.",
            ),
        ),
        p(
            "exp-search",
            tr("La recherche dans le dossier", "The folder search box"),
            tr(
                "Elle cherche un fichier dans le dossier ouvert.",
                "It looks for a file in the open folder.",
            ),
            tr(
                "Essaie *.jpg pour trouver toutes les photos.",
                "Try *.jpg to find all the photos.",
            ),
        ),
        p(
            "command-bar",
            tr("La barre de commandes", "The command bar"),
            tr(
                "Des boutons pour créer, couper, copier, coller, renommer ou supprimer.",
                "Buttons to create, cut, copy, paste, rename or delete.",
            ),
            tr(
                "Les boutons gris ne sont pas utilisables : sélectionne d'abord un élément.",
                "Grey buttons cannot be used: select an item first.",
            ),
        ),
        p(
            "nav-pane",
            tr("Le volet de navigation", "The navigation pane"),
            tr(
                "La colonne de gauche, pour passer rapidement d'un emplacement à un autre.",
                "The left column, to jump quickly from one place to another.",
            ),
            tr(
                "Les petites flèches déplient les dossiers sans les ouvrir.",
                "The small arrows unfold folders without opening them.",
            ),
        ),
        p(
            "drive",
            tr("Un lecteur (C:)", "A drive (C:)"),
            tr(
                "L'espace de stockage principal de l'ordinateur, désigné par une lettre.",
                "The computer's main storage space, named with a letter.",
            ),
            tr(
                "C: contient Windows. Une clé USB reçoit une autre lettre, par exemple E:.",
                "C: contains Windows. A USB stick gets another letter, such as E:.",
            ),
        ),
        p(
            "exp-folder",
            tr("Un dossier dans la fenêtre", "A folder in the window"),
            tr(
                "Une pochette jaune : un double-clic montre son contenu.",
                "A yellow wallet: a double click shows its contents.",
            ),
            tr(
                "Un dossier placé dans un autre s'appelle un sous-dossier.",
                "A folder placed inside another is called a subfolder.",
            ),
        ),
        p(
            "extension",
            tr("L'extension du fichier", "The file extension"),
            tr(
                "Les lettres après le point, qui indiquent le type de fichier.",
                "The letters after the dot, which tell the type of file.",
            ),
            tr(
                "Si on ne la voit pas : Afficher › Afficher › Extensions de noms de fichiers.",
                "If you cannot see it: View › Show › File name extensions.",
            ),
        ),
        p(
            "scrollbar",
            tr("La barre de défilement", "The scroll bar"),
            tr(
                "Elle fait monter et descendre le contenu quand il est trop long.",
                "It moves the contents up and down when they are too long.",
            ),
            tr(
                "La molette de la souris fait la même chose.",
                "The mouse wheel does the same.",
            ),
        ),
        p(
            "status-bar",
            tr("La barre d'état", "The status bar"),
            tr(
                "Le bas de la fenêtre, qui indique le nombre d'éléments et leur taille.",
                "The bottom of the window, showing the number of items and their size.",
            ),
            tr(
                "Pratique pour vérifier combien de fichiers sont sélectionnés.",
                "Handy to check how many files are selected.",
            ),
        ),
    ],
};

/// Every scene, in the order of the course.
pub static SCENES: [&Scene; 5] = [&DESK, &PORTS, &INSIDE, &DESKTOP, &EXPLORER];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique_and_texts_are_filled() {
        let mut seen = HashSet::new();
        for p in SCENES.iter().flat_map(|s| s.parts) {
            assert!(seen.insert(p.id), "{} appears twice", p.id);
            for t in [p.name, p.role, p.tip] {
                assert!(t.fr.len() > 4 && t.en.len() > 4, "{}", p.id);
            }
        }
        assert!(SCENES.iter().all(|s| s.parts.len() >= 12));
    }
}
