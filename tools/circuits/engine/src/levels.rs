//! The course: every level with its goal, its tests and a reference solution.
//!
//! The path is the classic one of digital electronics courses — from NAND to the other
//! gates, then selection, arithmetic and memory. All texts are original to this project.
//! Level ids are stored in activity records: never change them (add new ones instead).

use crate::circuit::Circuit;
use crate::netlist;
use crate::part::PartKind;

/// A text in both languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tr {
    /// French.
    pub fr: &'static str,
    /// English.
    pub en: &'static str,
}

impl Tr {
    /// The text in French or in English.
    pub fn get(&self, fr: bool) -> &'static str {
        if fr { self.fr } else { self.en }
    }
}

const fn tr(fr: &'static str, en: &'static str) -> Tr {
    Tr { fr, en }
}

/// How a level is tested.
#[derive(Debug, Clone, Copy)]
pub enum Tests {
    /// Every combination of the switches; the function gives the lamps wanted.
    Table(fn(&[bool]) -> Vec<bool>),
    /// Steps played in order without switching the circuit off: the switches, then the
    /// lamps wanted (`-`: anything). Only one switch changes per step, so the answer never
    /// depends on which of two signals arrives first.
    Steps(&'static [(&'static str, &'static str)]),
}

/// A group of levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chapter {
    /// NAND and the gates made from it.
    Gates,
    /// Choosing, comparing, routing.
    Decide,
    /// Binary arithmetic.
    Compute,
    /// Latches, flip-flops, counters.
    Remember,
}

impl Chapter {
    /// The chapters in order.
    pub const ALL: [Self; 4] = [Self::Gates, Self::Decide, Self::Compute, Self::Remember];

    /// The chapter's name.
    pub fn title(self) -> Tr {
        match self {
            Self::Gates => tr("Les portes logiques", "Logic gates"),
            Self::Decide => tr("Choisir et comparer", "Choosing and comparing"),
            Self::Compute => tr("Calculer en binaire", "Computing in binary"),
            Self::Remember => tr("Se souvenir", "Remembering"),
        }
    }
}

/// A level.
#[derive(Debug, Clone, Copy)]
pub struct Level {
    /// Identifies the level in records.
    pub id: &'static str,
    /// Its chapter.
    pub chapter: Chapter,
    /// Its name.
    pub title: Tr,
    /// What the circuit must do.
    pub goal: Tr,
    /// Why it matters, or how to think about it.
    pub about: Tr,
    /// Hints, from vague to precise.
    pub hints: &'static [Tr],
    /// Labels of the switches.
    pub inputs: &'static [&'static str],
    /// Labels of the lamps.
    pub outputs: &'static [&'static str],
    /// The tests.
    pub tests: Tests,
    /// The part that solving the level unlocks for the next ones.
    pub unlocks: Option<PartKind>,
    /// A reference solution (see [`crate::netlist`]). Its size in NAND is the target for
    /// the star.
    pub solution: &'static str,
}

impl Level {
    /// The parts the level offers: those unlocked by the levels before it.
    pub fn parts(&self) -> Vec<PartKind> {
        LEVELS
            .iter()
            .take_while(|l| l.id != self.id)
            .filter_map(|l| l.unlocks)
            .collect()
    }

    /// The design a student starts from: only the switches and the lamps.
    pub fn blank(&self) -> Circuit {
        netlist::blank(self.inputs.len(), self.outputs.len())
    }

    /// The reference solution. (A test checks that all of them are valid; a mistake would
    /// give the blank design.)
    pub fn reference(&self) -> Circuit {
        netlist::parse(self.solution, self.inputs, self.outputs).unwrap_or_else(|_| self.blank())
    }

    /// The size to reach for the star, in NAND gates.
    pub fn target(&self) -> u32 {
        self.reference().nands()
    }
}

/// The level with this id and its position.
pub fn level(id: &str) -> Option<(usize, &'static Level)> {
    LEVELS.iter().enumerate().find(|(_, l)| l.id == id)
}

/// Reads bits as a number, the first one weighing the most.
fn number(bits: &[bool]) -> u32 {
    bits.iter().fold(0, |n, b| n * 2 + u32::from(*b))
}

/// The `count` lowest bits of a number, the heaviest first.
fn bits(n: u32, count: u32) -> Vec<bool> {
    (0..count).rev().map(|b| n >> b & 1 == 1).collect()
}

/// Every level, in order.
pub static LEVELS: &[Level] = &[
    Level {
        id: "wire",
        chapter: Chapter::Gates,
        title: tr("Le premier fil", "The first wire"),
        goal: tr(
            "La lampe Q doit s'allumer quand l'interrupteur A est allumé.",
            "Lamp Q must light up when switch A is on.",
        ),
        about: tr(
            "Dans un circuit logique, un fil n'a que deux états : éteint (0) ou allumé (1). Tire un fil depuis la sortie de l'interrupteur jusqu'à l'entrée de la lampe, clique sur l'interrupteur pour essayer, puis vérifie.",
            "In a logic circuit, a wire has only two states: off (0) or on (1). Drag a wire from the switch's output to the lamp's input, click the switch to try it, then check.",
        ),
        hints: &[tr(
            "Appuie sur le petit rond à droite de A, glisse jusqu'au rond à gauche de Q, puis relâche.",
            "Press the small circle at the right of A, drag to the circle at the left of Q, then release.",
        )],
        inputs: &["A"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0]]),
        unlocks: Some(PartKind::Nand),
        solution: "Q <- A",
    },
    Level {
        id: "nand",
        chapter: Chapter::Gates,
        title: tr("La porte NAND", "The NAND gate"),
        goal: tr(
            "Q doit s'éteindre seulement quand A et B sont allumés tous les deux.",
            "Q must turn off only when A and B are both on.",
        ),
        about: tr(
            "Voici ta première pièce : la porte NAND (« non-et »). Quelques transistors suffisent pour la fabriquer, et on peut construire tout un ordinateur rien qu'avec elle. C'est ce que tu vas commencer à faire.",
            "Here is your first part: the NAND gate (\u{201c}not-and\u{201d}). A few transistors are enough to make one, and a whole computer can be built from nothing else. That is what you are about to start.",
        ),
        hints: &[tr(
            "Ajoute une porte NAND, relie A et B à ses deux entrées et sa sortie à Q.",
            "Add a NAND gate, wire A and B to its two inputs and its output to Q.",
        )],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![!(i[0] && i[1])]),
        unlocks: None,
        solution: "m = nand A B; Q <- m",
    },
    Level {
        id: "not",
        chapter: Chapter::Gates,
        title: tr("L'inverseur", "The inverter"),
        goal: tr(
            "Q doit être le contraire de A.",
            "Q must be the opposite of A.",
        ),
        about: tr(
            "Une sortie peut alimenter plusieurs entrées : tire simplement un deuxième fil depuis le même rond.",
            "One output can feed several inputs: just drag a second wire from the same circle.",
        ),
        hints: &[
            tr(
                "Regarde la table du NAND quand ses deux entrées sont égales.",
                "Look at the NAND table when both inputs are equal.",
            ),
            tr(
                "Relie A aux deux entrées d'une même porte NAND.",
                "Wire A to both inputs of the same NAND gate.",
            ),
        ],
        inputs: &["A"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![!i[0]]),
        unlocks: Some(PartKind::Not),
        solution: "m = nand A A; Q <- m",
    },
    Level {
        id: "and",
        chapter: Chapter::Gates,
        title: tr("La porte ET", "The AND gate"),
        goal: tr(
            "Q doit s'allumer seulement quand A et B sont allumés.",
            "Q must light up only when A and B are both on.",
        ),
        about: tr(
            "Ta porte NOT du niveau précédent est maintenant une pièce : chaque circuit que tu réussis peut devenir une brique du suivant.",
            "Your NOT gate from the previous level is now a part: each circuit you solve can become a brick of the next one.",
        ),
        hints: &[tr(
            "NAND est exactement le contraire de ce que tu veux.",
            "NAND is exactly the opposite of what you want.",
        )],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0] && i[1]]),
        unlocks: Some(PartKind::And),
        solution: "m = nand A B; q = not m; Q <- q",
    },
    Level {
        id: "or",
        chapter: Chapter::Gates,
        title: tr("La porte OU", "The OR gate"),
        goal: tr(
            "Q doit s'allumer quand au moins un des deux interrupteurs est allumé.",
            "Q must light up when at least one of the two switches is on.",
        ),
        about: tr(
            "« A ou B » veut dire la même chose que « il est faux que A et B soient tous les deux éteints ». Cette astuce s'appelle une loi de De Morgan.",
            "\u{201c}A or B\u{201d} means the same as \u{201c}it is false that A and B are both off\u{201d}. This trick is called one of De Morgan's laws.",
        ),
        hints: &[
            tr(
                "Dans quel seul cas Q est-il éteint ? Compare avec le seul cas où un NAND est éteint.",
                "In which single case is Q off? Compare it with the single case where a NAND is off.",
            ),
            tr(
                "Inverse A, inverse B, puis relie les deux à un NAND.",
                "Invert A, invert B, then wire both to a NAND.",
            ),
        ],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0] || i[1]]),
        unlocks: Some(PartKind::Or),
        solution: "a = not A; b = not B; q = nand a b; Q <- q",
    },
    Level {
        id: "nor",
        chapter: Chapter::Gates,
        title: tr("Ni l'un ni l'autre", "Neither one"),
        goal: tr(
            "Q doit s'allumer seulement quand A et B sont éteints tous les deux.",
            "Q must light up only when A and B are both off.",
        ),
        about: tr(
            "Cette porte s'appelle NOR (« non-ou »). Comme NAND, elle suffit à elle seule pour construire toutes les autres.",
            "This gate is called NOR (\u{201c}not-or\u{201d}). Like NAND, it is enough on its own to build all the others.",
        ),
        hints: &[tr(
            "C'est le contraire d'une porte que tu viens de construire.",
            "It is the opposite of a gate you have just built.",
        )],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![!(i[0] || i[1])]),
        unlocks: Some(PartKind::Nor),
        solution: "m = or A B; q = not m; Q <- q",
    },
    Level {
        id: "xor",
        chapter: Chapter::Gates,
        title: tr("L'un ou l'autre", "One or the other"),
        goal: tr(
            "Q doit s'allumer quand A et B sont différents.",
            "Q must light up when A and B are different.",
        ),
        about: tr(
            "C'est l'éclairage d'un escalier : un interrupteur en bas, un en haut, et chacun change toujours l'état de la lampe. Cette porte s'appelle XOR (« ou exclusif »).",
            "This is how a staircase light works: one switch downstairs, one upstairs, and each always changes the lamp. This gate is called XOR (\u{201c}exclusive or\u{201d}).",
        ),
        hints: &[
            tr(
                "Q est allumé si « A ou B » est vrai, mais pas « A et B ».",
                "Q is on if \u{201c}A or B\u{201d} is true, but not \u{201c}A and B\u{201d}.",
            ),
            tr(
                "Pour l'étoile, il faut 4 portes NAND. La première reçoit A et B ; les deux suivantes reçoivent sa sortie et, l'une A, l'autre B.",
                "The star takes 4 NAND gates. The first receives A and B; the next two receive its output and, one of them A, the other B.",
            ),
        ],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0] != i[1]]),
        unlocks: Some(PartKind::Xor),
        solution: "m = nand A B; x = nand A m; y = nand m B; q = nand x y; Q <- q",
    },
    Level {
        id: "xnor",
        chapter: Chapter::Gates,
        title: tr("Pareils", "The same"),
        goal: tr(
            "Q doit s'allumer quand A et B sont égaux.",
            "Q must light up when A and B are equal.",
        ),
        about: tr(
            "Une porte qui répond « oui » quand deux bits sont égaux : c'est la base de toute comparaison, comme celle d'un mot de passe.",
            "A gate that answers \u{201c}yes\u{201d} when two bits are equal: the basis of every comparison, such as checking a password.",
        ),
        hints: &[tr(
            "Différents et égaux sont des contraires.",
            "Different and equal are opposites.",
        )],
        inputs: &["A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0] == i[1]]),
        unlocks: Some(PartKind::Xnor),
        solution: "m = xor A B; q = not m; Q <- q",
    },
    Level {
        id: "alarm",
        chapter: Chapter::Decide,
        title: tr("L'alarme", "The burglar alarm"),
        goal: tr(
            "La sirène doit sonner si l'alarme est activée et que la porte ou la fenêtre est ouverte.",
            "The siren must sound if the alarm is armed and the door or the window is open.",
        ),
        about: tr(
            "ON : l'alarme est activée. P : la porte est ouverte. F : la fenêtre est ouverte. Une phrase avec « et » et « ou » se traduit directement en portes.",
            "ON: the alarm is armed. P: the door is open. F: the window is open. A sentence with \u{201c}and\u{201d} and \u{201c}or\u{201d} translates directly into gates.",
        ),
        hints: &[
            tr(
                "Commence par « la porte ou la fenêtre ».",
                "Start with \u{201c}the door or the window\u{201d}.",
            ),
            tr(
                "Pour l'étoile : « (ON et P) ou (ON et F) » dit la même chose, et se construit avec 3 NAND.",
                "For the star: \u{201c}(ON and P) or (ON and F)\u{201d} says the same thing, and takes 3 NANDs.",
            ),
        ],
        inputs: &["ON", "P", "F"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[0] && (i[1] || i[2])]),
        unlocks: None,
        solution: "x = nand ON P; y = nand ON F; q = nand x y; Q <- q",
    },
    Level {
        id: "majority",
        chapter: Chapter::Decide,
        title: tr("Le vote", "The vote"),
        goal: tr(
            "Trois personnes votent. Q doit s'allumer si au moins deux votent oui.",
            "Three people vote. Q must light up if at least two of them vote yes.",
        ),
        about: tr(
            "Certains avions font calculer la même chose par trois ordinateurs et gardent la réponse de la majorité : une panne isolée ne change rien.",
            "Some aircraft have three computers work out the same thing and keep the majority's answer: a single failure changes nothing.",
        ),
        hints: &[
            tr(
                "Quelles paires de votants peuvent suffire à elles seules ?",
                "Which pairs of voters are enough on their own?",
            ),
            tr(
                "« A et B », ou bien « C, avec A ou B ».",
                "\u{201c}A and B\u{201d}, or else \u{201c}C, with A or B\u{201d}.",
            ),
        ],
        inputs: &["A", "B", "C"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i.iter().filter(|b| **b).count() >= 2]),
        unlocks: None,
        solution: "x = nand A B; o = or A B; y = nand o C; q = nand x y; Q <- q",
    },
    Level {
        id: "mux",
        chapter: Chapter::Decide,
        title: tr("Le sélecteur", "The selector"),
        goal: tr(
            "Quand S est éteint, Q doit suivre A. Quand S est allumé, Q doit suivre B.",
            "When S is off, Q must follow A. When S is on, Q must follow B.",
        ),
        about: tr(
            "Un sélecteur (ou multiplexeur) est le « si… sinon… » des circuits : S choisit laquelle des deux informations passe.",
            "A selector (or multiplexer) is the \u{201c}if… else…\u{201d} of circuits: S chooses which of the two signals gets through.",
        ),
        hints: &[
            tr(
                "Une porte ET laisse passer un signal seulement quand son autre entrée est allumée.",
                "An AND gate lets a signal through only when its other input is on.",
            ),
            tr(
                "« (A et non S) ou (B et S) ».",
                "\u{201c}(A and not S) or (B and S)\u{201d}.",
            ),
        ],
        inputs: &["S", "A", "B"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![if i[0] { i[2] } else { i[1] }]),
        unlocks: Some(PartKind::Mux),
        solution: "n = not S; x = nand n A; y = nand S B; q = nand x y; Q <- q",
    },
    Level {
        id: "demux",
        chapter: Chapter::Decide,
        title: tr("L'aiguillage", "The junction"),
        goal: tr(
            "Envoie D vers la lampe X quand S est éteint, vers la lampe Y quand S est allumé. L'autre lampe reste éteinte.",
            "Send D to lamp X when S is off, to lamp Y when S is on. The other lamp stays off.",
        ),
        about: tr(
            "C'est le contraire du sélecteur : une seule information, plusieurs destinations, comme un train à un aiguillage.",
            "It is the reverse of the selector: one signal, several destinations, like a train at a junction.",
        ),
        hints: &[
            tr("Une porte ET par lampe.", "One AND gate per lamp."),
            tr(
                "Pour l'étoile : si Y n'est pas allumée alors que D l'est, c'est que X doit l'être.",
                "For the star: if Y is not on although D is, then X must be.",
            ),
        ],
        inputs: &["S", "D"],
        outputs: &["X", "Y"],
        tests: Tests::Table(|i| vec![i[1] && !i[0], i[1] && i[0]]),
        unlocks: None,
        solution: "m = nand S D; y = not m; n = nand m D; x = not n; X <- x; Y <- y",
    },
    Level {
        id: "equal2",
        chapter: Chapter::Decide,
        title: tr("Le même nombre", "The same number"),
        goal: tr(
            "Q doit s'allumer quand le nombre A (A2 A1) est égal au nombre B (B2 B1).",
            "Q must light up when the number A (A2 A1) equals the number B (B2 B1).",
        ),
        about: tr(
            "Avec deux fils, on écrit un nombre de 0 à 3 : A2 vaut 2 et A1 vaut 1. Ainsi, A2 allumé et A1 allumé font 3.",
            "Two wires can write a number from 0 to 3: A2 is worth 2 and A1 is worth 1. So A2 on and A1 on make 3.",
        ),
        hints: &[tr(
            "Deux nombres sont égaux quand tous leurs chiffres sont égaux.",
            "Two numbers are equal when all their digits are equal.",
        )],
        inputs: &["A2", "A1", "B2", "B1"],
        outputs: &["Q"],
        tests: Tests::Table(|i| vec![i[..2] == i[2..]]),
        unlocks: None,
        solution: "x = xor A2 B2; y = xor A1 B1; q = nor x y; Q <- q",
    },
    Level {
        id: "decoder",
        chapter: Chapter::Decide,
        title: tr("Une lampe parmi quatre", "One lamp out of four"),
        goal: tr(
            "Allume seulement la lampe dont le numéro est écrit en binaire par S2 S1.",
            "Light only the lamp whose number is written in binary by S2 S1.",
        ),
        about: tr(
            "C'est un décodeur. La mémoire d'un ordinateur s'en sert pour trouver la bonne case à partir de son adresse.",
            "This is a decoder. A computer's memory uses one to find the right cell from its address.",
        ),
        hints: &[
            tr(
                "L3 s'allume pour « S2 et S1 ». Écris la même phrase pour les trois autres lampes.",
                "L3 lights up for \u{201c}S2 and S1\u{201d}. Write the same sentence for the other three lamps.",
            ),
            tr(
                "L2 : « S2 et non S1 ». L0 : « non S2 et non S1 ».",
                "L2: \u{201c}S2 and not S1\u{201d}. L0: \u{201c}not S2 and not S1\u{201d}.",
            ),
        ],
        inputs: &["S2", "S1"],
        outputs: &["L0", "L1", "L2", "L3"],
        tests: Tests::Table(|i| (0..4).map(|n| number(i) == n).collect()),
        unlocks: None,
        solution: "a = not S2; b = not S1; w = and a b; x = and a S1; y = and S2 b; z = and S2 S1; L0 <- w; L1 <- x; L2 <- y; L3 <- z",
    },
    Level {
        id: "half-adder",
        chapter: Chapter::Compute,
        title: tr("Un plus un", "One plus one"),
        goal: tr(
            "Compte les interrupteurs allumés et écris le résultat en binaire : R2 vaut 2, R1 vaut 1.",
            "Count the switches that are on and write the result in binary: R2 is worth 2, R1 is worth 1.",
        ),
        about: tr(
            "1 + 1 = 2, qui s'écrit 10 en binaire : on pose 0 et on reporte 1. Ce circuit s'appelle un demi-additionneur.",
            "1 + 1 = 2, which is written 10 in binary: put down 0 and carry 1. This circuit is called a half adder.",
        ),
        hints: &[
            tr(
                "Regarde chaque colonne de la table séparément : tu connais déjà ces deux portes.",
                "Look at each column of the table separately: you already know both gates.",
            ),
            tr(
                "Pour l'étoile : la première porte NAND du XOR peut servir aussi pour le report.",
                "For the star: the first NAND gate of the XOR can also be used for the carry.",
            ),
        ],
        inputs: &["A", "B"],
        outputs: &["R2", "R1"],
        tests: Tests::Table(|i| vec![i[0] && i[1], i[0] != i[1]]),
        unlocks: Some(PartKind::HalfAdder),
        solution: "m = nand A B; x = nand A m; y = nand m B; s = nand x y; c = not m; R2 <- c; R1 <- s",
    },
    Level {
        id: "full-adder",
        chapter: Chapter::Compute,
        title: tr("Avec le report", "With the carry"),
        goal: tr(
            "Compte les interrupteurs allumés parmi trois et écris le résultat en binaire (R2 R1).",
            "Count how many of the three switches are on and write the result in binary (R2 R1).",
        ),
        about: tr(
            "Dans un calcul écrit, chaque colonne additionne deux chiffres et le report de la colonne d'avant. Il faut donc un circuit qui additionne trois bits. Sur la pièce, Σ est la somme et C le report (carry).",
            "In written addition, each column adds two digits and the carry of the previous column. So we need a circuit that adds three bits. On the part, Σ is the sum and C the carry.",
        ),
        hints: &[
            tr(
                "Additionne A et B, puis ajoute C au résultat : deux demi-additionneurs.",
                "Add A and B, then add C to the result: two half adders.",
            ),
            tr(
                "Un des deux reports suffit pour allumer R2. Pour l'étoile, repars des NAND : chaque XOR en cache un qui est utile au report.",
                "Either of the two carries is enough to light R2. For the star, go back to NANDs: each XOR hides one that is useful for the carry.",
            ),
        ],
        inputs: &["A", "B", "C"],
        outputs: &["R2", "R1"],
        tests: Tests::Table(|i| bits(i.iter().map(|b| u32::from(*b)).sum(), 2)),
        unlocks: Some(PartKind::FullAdder),
        solution: "m = nand A B; x = nand A m; y = nand m B; h = nand x y; n = nand h C; u = nand h n; v = nand n C; s = nand u v; c = nand m n; R2 <- c; R1 <- s",
    },
    Level {
        id: "adder4",
        chapter: Chapter::Compute,
        title: tr("L'additionneur", "The adder"),
        goal: tr(
            "Additionne le nombre A (A8 A4 A2 A1) et le nombre B (B8 B4 B2 B1). Le résultat va de 0 à 30.",
            "Add the number A (A8 A4 A2 A1) and the number B (B8 B4 B2 B1). The result goes from 0 to 30.",
        ),
        about: tr(
            "Le chiffre du nom est le poids du bit : A8 vaut 8. Procède comme sur papier, une colonne à la fois, en commençant par les unités.",
            "The number in the name is the weight of the bit: A8 is worth 8. Work as on paper, one column at a time, starting with the units.",
        ),
        hints: &[
            tr(
                "La colonne des unités n'a pas de report à recevoir : un demi-additionneur suffit.",
                "The units column has no carry to receive: a half adder is enough.",
            ),
            tr(
                "Le report de chaque colonne entre dans la colonne suivante ; le dernier est R16.",
                "Each column's carry goes into the next column; the last one is R16.",
            ),
        ],
        inputs: &["A8", "A4", "A2", "A1", "B8", "B4", "B2", "B1"],
        outputs: &["R16", "R8", "R4", "R2", "R1"],
        tests: Tests::Table(|i| bits(number(&i[..4]) + number(&i[4..]), 5)),
        unlocks: None,
        solution: "a p = half A1 B1; b q = full p A2 B2; c r = full q A4 B4; d s = full r A8 B8; R1 <- a; R2 <- b; R4 <- c; R8 <- d; R16 <- s",
    },
    Level {
        id: "negate",
        chapter: Chapter::Compute,
        title: tr("Le nombre opposé", "The opposite number"),
        goal: tr(
            "Donne l'opposé de A sur 4 bits : le nombre qui, ajouté à A, donne 16 (dont on ne garde que 4 bits : 0).",
            "Give the opposite of A on 4 bits: the number that, added to A, gives 16 (of which only 4 bits are kept: 0).",
        ),
        about: tr(
            "Les ordinateurs écrivent les nombres négatifs ainsi : sur 4 bits, −1 s'écrit 1111 et −3 s'écrit 1101. La recette : inverser tous les bits, puis ajouter 1.",
            "This is how computers write negative numbers: on 4 bits, −1 is written 1111 and −3 is written 1101. The recipe: invert all the bits, then add 1.",
        ),
        hints: &[
            tr(
                "Quatre NOT, puis une chaîne de demi-additionneurs. Le +1 de départ peut venir d'un NOT sans rien à son entrée.",
                "Four NOTs, then a chain of half adders. The +1 at the start can come from a NOT with nothing wired to its input.",
            ),
            tr(
                "Pour l'étoile : N1 est égal à A1, et chaque bit suivant est inversé seulement si un bit plus petit que lui est allumé.",
                "For the star: N1 equals A1, and each further bit is inverted only if some smaller bit is on.",
            ),
        ],
        inputs: &["A8", "A4", "A2", "A1"],
        outputs: &["N8", "N4", "N2", "N1"],
        tests: Tests::Table(|i| bits(16 - number(i), 4)),
        unlocks: None,
        solution: "b = xor A2 A1; o = or A2 A1; c = xor A4 o; p = or A4 o; d = xor A8 p; N1 <- A1; N2 <- b; N4 <- c; N8 <- d",
    },
    Level {
        id: "add-subtract",
        chapter: Chapter::Compute,
        title: tr("Plus ou moins", "Plus or minus"),
        goal: tr(
            "Quand M est éteint, calcule A + B. Quand M est allumé, calcule A − B. Garde seulement 4 bits.",
            "When M is off, compute A + B. When M is on, compute A − B. Keep only 4 bits.",
        ),
        about: tr(
            "Soustraire B, c'est ajouter son opposé : un seul additionneur suffit donc pour les deux opérations. C'est le cœur de l'unité de calcul d'un processeur.",
            "Subtracting B is adding its opposite: a single adder is therefore enough for both operations. This is the heart of a processor's arithmetic unit.",
        ),
        hints: &[
            tr(
                "Un XOR avec M laisse un bit tel quel quand M est éteint et l'inverse quand M est allumé.",
                "A XOR with M leaves a bit as it is when M is off and inverts it when M is on.",
            ),
            tr(
                "Il manque alors le +1 de la recette : fais entrer M comme report dans la colonne des unités.",
                "The +1 of the recipe is then missing: feed M as the carry into the units column.",
            ),
        ],
        inputs: &["M", "A8", "A4", "A2", "A1", "B8", "B4", "B2", "B1"],
        outputs: &["R8", "R4", "R2", "R1"],
        tests: Tests::Table(|i| {
            let (a, b) = (number(&i[1..5]), number(&i[5..]));
            bits(if i[0] { a + 16 - b } else { a + b }, 4)
        }),
        unlocks: None,
        solution: "e = xor M B8; f = xor M B4; g = xor M B2; h = xor M B1; a p = full M A1 h; b q = full p A2 g; c r = full q A4 f; t = xor A8 e; d = xor r t; R1 <- a; R2 <- b; R4 <- c; R8 <- d",
    },
    Level {
        id: "sr-latch",
        chapter: Chapter::Remember,
        title: tr("Un circuit qui se souvient", "A circuit that remembers"),
        goal: tr(
            "Un appui sur S allume Q, un appui sur R l'éteint. Entre les deux, quand S et R sont éteints, Q ne change pas.",
            "Pressing S turns Q on, pressing R turns it off. In between, when S and R are off, Q does not change.",
        ),
        about: tr(
            "Jusqu'ici, les lampes ne dépendaient que des interrupteurs. Pour se souvenir, il faut une boucle : la sortie d'une porte revient vers son entrée en passant par une autre. Les tests se jouent maintenant dans l'ordre, sans couper le courant. S et R ne sont jamais allumés ensemble.",
            "Until now, the lamps depended only on the switches. Remembering takes a loop: the output of a gate comes back to its input through another one. The tests are now played in order, without cutting the power. S and R are never on together.",
        ),
        hints: &[
            tr(
                "Prends deux portes de la même sorte et relie la sortie de chacune à une entrée de l'autre.",
                "Take two gates of the same kind and wire each one's output to an input of the other.",
            ),
            tr(
                "Avec deux NOR, c'est direct. Pour l'étoile, prends deux NAND : ils réagissent quand une entrée s'éteint, donc inverse S et R.",
                "With two NORs, it works directly. For the star, take two NANDs: they react when an input turns off, so invert S and R.",
            ),
        ],
        inputs: &["S", "R"],
        outputs: &["Q"],
        tests: Tests::Steps(&[
            ("10", "1"),
            ("00", "1"),
            ("01", "0"),
            ("00", "0"),
            ("10", "1"),
            ("00", "1"),
            ("10", "1"),
            ("00", "1"),
            ("01", "0"),
            ("00", "0"),
        ]),
        unlocks: None,
        solution: "s = not S; r = not R; q = nand s p; p = nand q r; Q <- q",
    },
    Level {
        id: "latch",
        chapter: Chapter::Remember,
        title: tr("Le verrou D", "The D latch"),
        goal: tr(
            "Quand E est allumé, Q suit D. Quand E est éteint, Q garde sa dernière valeur.",
            "When E is on, Q follows D. When E is off, Q keeps its last value.",
        ),
        about: tr(
            "D est la donnée à retenir et E l'autorisation d'écrire (enable). Voilà une vraie case de mémoire d'un bit.",
            "D is the data to keep and E the permission to write (enable). This is a real one-bit memory cell.",
        ),
        hints: &[
            tr(
                "Un sélecteur dont la sortie revient sur une de ses entrées : tant que E est éteint, il se choisit lui-même.",
                "A selector whose output comes back to one of its inputs: while E is off, it chooses itself.",
            ),
            tr(
                "Relie E à S, D à B, et la sortie Q à A.",
                "Wire E to S, D to B, and the output Q to A.",
            ),
        ],
        inputs: &["D", "E"],
        outputs: &["Q"],
        tests: Tests::Steps(&[
            ("01", "0"),
            ("11", "1"),
            ("10", "1"),
            ("00", "1"),
            ("01", "0"),
            ("00", "0"),
            ("10", "0"),
            ("11", "1"),
            ("10", "1"),
            ("00", "1"),
        ]),
        unlocks: Some(PartKind::Latch),
        solution: "x = nand D E; y = nand x E; q = nand x p; p = nand q y; Q <- q",
    },
    Level {
        id: "flip-flop",
        chapter: Chapter::Remember,
        title: tr("La bascule D", "The D flip-flop"),
        goal: tr(
            "Q prend la valeur de D au moment exact où C s'allume. Le reste du temps, même si C reste allumé, Q ne change pas.",
            "Q takes the value of D at the exact moment C turns on. The rest of the time, even while C stays on, Q does not change.",
        ),
        about: tr(
            "C est l'horloge (clock). Dans un processeur, des millions de bascules avancent ensemble à chaque battement : c'est ce que mesurent les gigahertz.",
            "C is the clock. In a processor, millions of flip-flops step forward together at each tick: that is what gigahertz measure.",
        ),
        hints: &[
            tr(
                "Mets deux verrous l'un derrière l'autre, qui ne sont jamais ouverts en même temps.",
                "Put two latches one behind the other, never open at the same time.",
            ),
            tr(
                "Le premier est ouvert quand C est éteint, le second quand C est allumé.",
                "The first is open when C is off, the second when C is on.",
            ),
        ],
        inputs: &["D", "C"],
        outputs: &["Q"],
        tests: Tests::Steps(&[
            ("00", "-"),
            ("01", "0"),
            ("11", "0"),
            ("10", "0"),
            ("11", "1"),
            ("01", "1"),
            ("00", "1"),
            ("10", "1"),
            ("00", "1"),
            ("01", "0"),
            ("11", "0"),
        ]),
        unlocks: Some(PartKind::FlipFlop),
        solution: "n = not C; m = latch D n; q = latch m C; Q <- q",
    },
    Level {
        id: "toggle",
        chapter: Chapter::Remember,
        title: tr("Un appui sur deux", "Every other press"),
        goal: tr(
            "Q est éteint au départ et change d'état chaque fois que C s'allume.",
            "Q is off at the start and changes each time C turns on.",
        ),
        about: tr(
            "C'est le bouton d'une lampe de bureau : un appui allume, le suivant éteint. La pièce Bascule est éteinte à la mise sous tension.",
            "This is the button of a desk lamp: one press turns it on, the next turns it off. The Flip-flop part is off when the power comes on.",
        ),
        hints: &[tr(
            "À chaque battement, la bascule doit copier le contraire de ce qu'elle contient.",
            "At each tick, the flip-flop must copy the opposite of what it holds.",
        )],
        inputs: &["C"],
        outputs: &["Q"],
        tests: Tests::Steps(&[
            ("0", "0"),
            ("1", "1"),
            ("0", "1"),
            ("1", "0"),
            ("0", "0"),
            ("1", "1"),
            ("0", "1"),
        ]),
        unlocks: None,
        solution: "n = not q; q = flipflop n C; Q <- q",
    },
    Level {
        id: "counter",
        chapter: Chapter::Remember,
        title: tr("Le compteur", "The counter"),
        goal: tr(
            "Compte les appuis sur C en binaire (Q2 Q1) : 0, 1, 2, 3, puis de nouveau 0.",
            "Count the presses on C in binary (Q2 Q1): 0, 1, 2, 3, then 0 again.",
        ),
        about: tr(
            "Les compteurs sont partout : montres, minuteries, et dans un processeur, le compteur qui sait quelle instruction vient ensuite.",
            "Counters are everywhere: watches, timers and, in a processor, the counter that knows which instruction comes next.",
        ),
        hints: &[
            tr(
                "Q1 change à chaque appui : tu viens de construire ce circuit.",
                "Q1 changes at every press: you have just built that circuit.",
            ),
            tr(
                "Q2 change quand Q1 passe de 1 à 0, c'est-à-dire quand « non Q1 » s'allume.",
                "Q2 changes when Q1 goes from 1 to 0, that is, when \u{201c}not Q1\u{201d} turns on.",
            ),
        ],
        inputs: &["C"],
        outputs: &["Q2", "Q1"],
        tests: Tests::Steps(&[
            ("0", "00"),
            ("1", "01"),
            ("0", "01"),
            ("1", "10"),
            ("0", "10"),
            ("1", "11"),
            ("0", "11"),
            ("1", "00"),
            ("0", "00"),
            ("1", "01"),
        ]),
        unlocks: None,
        solution: "n = not q; q = flipflop n C; m = not r; r = flipflop m n; Q1 <- q; Q2 <- r",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{check_level, rows};
    use crate::circuit::CircuitError;
    use std::collections::BTreeSet;

    #[test]
    fn every_reference_solves_its_level_with_the_parts_offered() {
        for l in LEVELS {
            let c = netlist::parse(l.solution, l.inputs, l.outputs)
                .unwrap_or_else(|e| panic!("{}: {e}", l.id));
            let r = check_level(l, &c).unwrap_or_else(|e| panic!("{}: {e:?}", l.id));
            assert!(r.solved, "{}: {:#?}", l.id, r.rows);
            assert!(!r.oscillates);
        }
    }

    #[test]
    fn a_blank_design_solves_nothing() {
        for l in LEVELS {
            assert!(
                !check_level(l, &l.blank()).expect("valid").solved,
                "{}",
                l.id
            );
        }
    }

    /// A part must behave like the circuit that unlocked it, and be worth as many NANDs as
    /// the reference: otherwise the star of later levels would be unfair.
    #[test]
    fn unlocked_parts_match_their_levels() {
        let mut offered = Vec::new();
        for l in LEVELS {
            let Some(kind) = l.unlocks else { continue };
            offered.push(kind);
            if kind == PartKind::Nand {
                continue;
            }
            assert_eq!(kind.nands(), l.target(), "{}", l.id);
            let mut c = l.blank();
            let part = c.add(kind, 300, 200);
            let n = l.inputs.len() as u32;
            for i in 0..kind.inputs() as u8 {
                let from = crate::Pin {
                    part: u32::from(i) + 1,
                    pin: 0,
                };
                assert!(c.connect(from, crate::Pin { part, pin: i }));
            }
            for o in 0..kind.outputs() as u8 {
                // Adders give the sum first; the levels show the carry first.
                let lamp = n + kind.outputs() as u32 - u32::from(o);
                assert!(c.connect(
                    crate::Pin { part, pin: o },
                    crate::Pin { part: lamp, pin: 0 }
                ));
            }
            // Not offered in its own level, so test it in a level that allows it.
            assert_eq!(check_level(l, &c), Err(CircuitError::ForbiddenPart));
            let sim_rows = rows(l);
            let mut sim = crate::Sim::new(&c);
            for row in sim_rows {
                crate::check::press(&mut sim, &c, &row.inputs);
                let got = crate::check::lamps(&sim, &c);
                for (g, e) in got.iter().zip(&row.expected) {
                    assert!(e.is_none_or(|e| e == *g), "{} {row:?} {got:?}", l.id);
                }
            }
        }
        assert_eq!(offered, PartKind::UNLOCKABLE);
    }

    #[test]
    fn levels_are_well_formed() {
        let ids: BTreeSet<_> = LEVELS.iter().map(|l| l.id).collect();
        assert_eq!(ids.len(), LEVELS.len());
        for l in LEVELS {
            assert!(!l.hints.is_empty(), "{}", l.id);
            for r in rows(l) {
                assert_eq!(r.inputs.len(), l.inputs.len(), "{}", l.id);
                assert_eq!(r.expected.len(), l.outputs.len(), "{}", l.id);
            }
            if let Tests::Steps(steps) = l.tests {
                for w in steps.windows(2) {
                    let changes = w[0].0.bytes().zip(w[1].0.bytes()).filter(|(a, b)| a != b);
                    assert_eq!(changes.count(), 1, "{}", l.id);
                }
            }
        }
    }

    #[test]
    fn other_natural_solutions_are_accepted() {
        let ok = |id: &str, net: &str| {
            let (_, l) = level(id).expect("exists");
            let c = netlist::parse(net, l.inputs, l.outputs).expect("parses");
            let r = check_level(l, &c).expect("valid");
            assert!(r.solved, "{id}: {:#?}", r.rows);
        };
        ok("xor", "o = or A B; n = nand A B; q = and o n; Q <- q");
        ok("sr-latch", "q = nor R p; p = nor S q; Q <- q");
        ok("latch", "q = mux E q D; Q <- q");
        ok(
            "full-adder",
            "s c = half A B; t d = half s C; e = or c d; R1 <- t; R2 <- e",
        );
        ok(
            "negate",
            "one = not; a = not A1; b = not A2; c = not A4; d = not A8; w p = half one a; x q = half p b; y r = half q c; z = xor r d; N1 <- w; N2 <- x; N4 <- y; N8 <- z",
        );
        // A flip-flop from NAND gates only.
        ok(
            "flip-flop",
            "n = not C; a = nand D n; b = nand a n; m = nand a w; w = nand m b; x = nand m C; y = nand x C; q = nand x p; p = nand q y; Q <- q",
        );
        // A counter whose flip-flops share the clock.
        ok(
            "counter",
            "n = not q; q = flipflop n C; d = xor q r; r = flipflop d C; Q1 <- q; Q2 <- r",
        );
    }

    #[test]
    fn a_latch_is_not_a_flip_flop() {
        let (_, l) = level("flip-flop").expect("exists");
        let c = netlist::parse("q = latch D C; Q <- q", l.inputs, l.outputs).expect("parses");
        assert!(!check_level(l, &c).expect("valid").solved);
    }

    #[test]
    fn tampered_designs_and_oscillations_are_reported() {
        let (_, l) = level("not").expect("exists");
        let mut c = l.reference();
        c.add(PartKind::Switch, 0, 0);
        assert_eq!(check_level(l, &c), Err(CircuitError::WrongPins));
        let c = netlist::parse("m = nand m A; Q <- m", l.inputs, l.outputs).expect("parses");
        let r = check_level(l, &c).expect("valid");
        assert!(r.oscillates && !r.solved);
    }
}
