//! The course: lessons (explanations and examples) and exercises with automatic checks.
//!
//! The progression follows the usual path of a first programming course in GDScript (in the
//! spirit of GDQuest's *Learn GDScript From Zero*): printing, calling functions, variables,
//! types, operators, writing functions, parameters and return values, conditions, loops,
//! arrays, dictionaries, static types, `match`, vectors. All texts and exercises are
//! original to this project.
//!
//! In texts, `backticks` mark code. Exercise and lesson ids are stored in activity
//! records: never change them (add new ones instead).

/// A text in French and English.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tr {
    /// French.
    pub fr: &'static str,
    /// English.
    pub en: &'static str,
}

impl Tr {
    /// The text in French (`fr`) or English.
    pub fn get(&self, fr: bool) -> &'static str {
        if fr { self.fr } else { self.en }
    }
}

const fn tr(fr: &'static str, en: &'static str) -> Tr {
    Tr { fr, en }
}

/// A piece of a lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// A paragraph.
    P(Tr),
    /// A code example (runnable in the page).
    Code(&'static str),
    /// A highlighted tip.
    Tip(Tr),
}

/// Something a program must use, for [`Check::Uses`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Construct {
    /// A `for` loop.
    For,
    /// A `while` loop.
    While,
    /// An `if`.
    If,
    /// A `match`.
    Match,
    /// A function with this name is defined.
    Func(&'static str),
    /// This function is called.
    Call(&'static str),
    /// This method is called.
    Method(&'static str),
}

/// An automatic check of an exercise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Check {
    /// The program prints exactly these lines.
    Output(&'static [&'static str]),
    /// Calling `call` (GDScript, e.g. `square(3)`) gives `expected` (a GDScript literal).
    Returns {
        /// The call.
        call: &'static str,
        /// The expected value.
        expected: &'static str,
    },
    /// The turtle draws the same picture as the solution.
    Drawing,
    /// The program uses this construct.
    Uses(Construct),
}

impl Check {
    /// What the check verifies, for the student.
    pub fn describe(&self, fr: bool) -> String {
        match self {
            Check::Output(lines) => {
                let shown = lines.join(" ⏎ ");
                if fr {
                    format!("Le programme affiche : {shown}")
                } else {
                    format!("The program prints: {shown}")
                }
            }
            Check::Returns { call, expected } => {
                if fr {
                    format!("`{call}` renvoie `{expected}`")
                } else {
                    format!("`{call}` returns `{expected}`")
                }
            }
            Check::Drawing => {
                if fr {
                    "Le dessin correspond au modèle".into()
                } else {
                    "The drawing matches the model".into()
                }
            }
            Check::Uses(c) => {
                let (fr_text, en_text) = match c {
                    Construct::For => (
                        "Utilise une boucle `for`".to_string(),
                        "Uses a `for` loop".to_string(),
                    ),
                    Construct::While => (
                        "Utilise une boucle `while`".into(),
                        "Uses a `while` loop".into(),
                    ),
                    Construct::If => ("Utilise `if`".into(), "Uses `if`".into()),
                    Construct::Match => ("Utilise `match`".into(), "Uses `match`".into()),
                    Construct::Func(n) => (
                        format!("Définit la fonction `{n}()`"),
                        format!("Defines the function `{n}()`"),
                    ),
                    Construct::Call(n) => (format!("Appelle `{n}()`"), format!("Calls `{n}()`")),
                    Construct::Method(n) => (format!("Utilise `.{n}()`"), format!("Uses `.{n}()`")),
                };
                if fr { fr_text } else { en_text }
            }
        }
    }
}

/// An exercise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exercise {
    /// Stable id, e.g. `"hello"`; unique in the course.
    pub id: &'static str,
    /// Title.
    pub title: Tr,
    /// What to do.
    pub goal: Tr,
    /// The code the editor starts with.
    pub starter: &'static str,
    /// A correct solution (checked by the tests).
    pub solution: &'static str,
    /// Hints, revealed one at a time.
    pub hints: &'static [Tr],
    /// The checks.
    pub checks: &'static [Check],
    /// Whether the turtle's drawing is shown.
    pub turtle: bool,
}

/// A lesson.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lesson {
    /// Stable id.
    pub id: &'static str,
    /// Title.
    pub title: Tr,
    /// Explanations and examples.
    pub body: &'static [Block],
    /// Exercises, in order.
    pub exercises: &'static [Exercise],
}

/// The lesson with this id.
pub fn lesson(id: &str) -> Option<&'static Lesson> {
    LESSONS.iter().find(|l| l.id == id)
}

/// The exercise with this id, and the index of its lesson.
pub fn exercise(id: &str) -> Option<(usize, &'static Exercise)> {
    LESSONS
        .iter()
        .enumerate()
        .find_map(|(i, l)| l.exercises.iter().find(|e| e.id == id).map(|e| (i, e)))
}

/// Total number of exercises.
pub fn exercise_count() -> usize {
    LESSONS.iter().map(|l| l.exercises.len()).sum()
}

/// The course.
pub static LESSONS: &[Lesson] = &[
    // ------------------------------------------------------------------ 1
    Lesson {
        id: "first-program",
        title: tr("Ton premier programme", "Your first program"),
        body: &[
            Block::P(tr(
                "Un programme est une liste d'instructions que l'ordinateur exécute dans l'ordre, de haut en bas. En GDScript, le langage du moteur de jeu Godot, les instructions sont rangées dans des **fonctions**. La fonction `_ready()` est lancée automatiquement au démarrage : c'est là que nous écrirons notre code.",
                "A program is a list of instructions the computer runs in order, from top to bottom. In GDScript, the language of the Godot game engine, instructions live inside **functions**. The `_ready()` function runs automatically at start-up: that is where we will write our code.",
            )),
            Block::Code(
                "func _ready():\n\tprint(\"Hello!\")\n\tprint(\"I am learning GDScript.\")",
            ),
            Block::P(tr(
                "`print()` affiche du texte dans la console. Le texte est écrit entre guillemets. Les lignes qui appartiennent à la fonction sont décalées vers la droite : c'est l'**indentation**. Sans elle, GDScript ne sait pas ce qui fait partie de la fonction.",
                "`print()` shows text in the console. The text goes between quotes. The lines that belong to the function are shifted to the right: that is the **indentation**. Without it, GDScript cannot tell what is part of the function.",
            )),
            Block::Tip(tr(
                "Pour indenter, appuie sur la touche Tab. Clique sur « Exécuter » sous un exemple pour le lancer.",
                "To indent, press the Tab key. Click \u{201c}Run\u{201d} under an example to try it.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "hello",
                title: tr("Dis bonjour", "Say hello"),
                goal: tr(
                    "Affiche exactement `Hello, Godot!` (avec la virgule et le point d'exclamation).",
                    "Print exactly `Hello, Godot!` (with the comma and the exclamation mark).",
                ),
                starter: "func _ready():\n\tprint(\"...\")\n",
                solution: "func _ready():\n\tprint(\"Hello, Godot!\")\n",
                hints: &[tr(
                    "Remplace les trois points entre les guillemets.",
                    "Replace the three dots between the quotes.",
                )],
                checks: &[Check::Output(&["Hello, Godot!"])],
                turtle: false,
            },
            Exercise {
                id: "two-lines",
                title: tr("Deux lignes", "Two lines"),
                goal: tr(
                    "Affiche `My name is Robi.` puis, sur une deuxième ligne, `I love games.`",
                    "Print `My name is Robi.` then, on a second line, `I love games.`",
                ),
                starter: "func _ready():\n\tprint(\"My name is Robi.\")\n",
                solution: "func _ready():\n\tprint(\"My name is Robi.\")\n\tprint(\"I love games.\")\n",
                hints: &[tr(
                    "Chaque `print()` affiche une ligne. Ajoute une deuxième ligne, indentée comme la première.",
                    "Each `print()` prints one line. Add a second line, indented like the first.",
                )],
                checks: &[Check::Output(&["My name is Robi.", "I love games."])],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 2
    Lesson {
        id: "calling-functions",
        title: tr(
            "Appeler des fonctions : la tortue",
            "Calling functions: the turtle",
        ),
        body: &[
            Block::P(tr(
                "Une fonction est une action qui porte un nom. Pour l'**appeler**, on écrit son nom suivi de parenthèses. Entre les parenthèses, on donne des **arguments** : les informations dont la fonction a besoin.",
                "A function is an action with a name. To **call** it, write its name followed by parentheses. Inside the parentheses go the **arguments**: the information the function needs.",
            )),
            Block::P(tr(
                "Notre tortue sait dessiner. `move_forward(100)` la fait avancer de 100 pixels en traçant un trait. `turn_right(90)` la fait tourner de 90 degrés vers la droite, `turn_left(90)` vers la gauche. `jump(x, y)` la déplace sans dessiner.",
                "Our turtle can draw. `move_forward(100)` moves it 100 pixels forward, drawing a line. `turn_right(90)` turns it 90 degrees to the right, `turn_left(90)` to the left. `jump(x, y)` moves it without drawing.",
            )),
            Block::Code(
                "func _ready():\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(50)",
            ),
            Block::Tip(tr(
                "Les instructions s'exécutent dans l'ordre : la tortue avance, puis tourne, puis avance encore.",
                "Instructions run in order: the turtle moves, then turns, then moves again.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "square",
                title: tr("Un carré", "A square"),
                goal: tr(
                    "Dessine un carré dont les côtés mesurent 100 pixels.",
                    "Draw a square whose sides are 100 pixels long.",
                ),
                starter: "func _ready():\n\tmove_forward(100)\n\tturn_right(90)\n",
                solution: "func _ready():\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n",
                hints: &[
                    tr(
                        "Un carré a 4 côtés et 4 coins.",
                        "A square has 4 sides and 4 corners.",
                    ),
                    tr(
                        "Répète « avancer de 100, tourner de 90 » quatre fois.",
                        "Repeat \u{201c}move 100, turn 90\u{201d} four times.",
                    ),
                ],
                checks: &[Check::Drawing],
                turtle: true,
            },
            Exercise {
                id: "stairs",
                title: tr("Un escalier", "Stairs"),
                goal: tr(
                    "Dessine un escalier de 3 marches qui monte vers la droite : pour chaque marche, la tortue avance de 50, tourne à gauche, avance de 50 (elle monte), puis tourne à droite.",
                    "Draw stairs of 3 steps going up to the right: for each step, the turtle moves 50, turns left, moves 50 (going up), then turns right.",
                ),
                starter: "func _ready():\n\tmove_forward(50)\n\tturn_left(90)\n\tmove_forward(50)\n\tturn_right(90)\n",
                solution: "func _ready():\n\tmove_forward(50)\n\tturn_left(90)\n\tmove_forward(50)\n\tturn_right(90)\n\tmove_forward(50)\n\tturn_left(90)\n\tmove_forward(50)\n\tturn_right(90)\n\tmove_forward(50)\n\tturn_left(90)\n\tmove_forward(50)\n\tturn_right(90)\n",
                hints: &[tr(
                    "Le code de départ dessine une marche. Il en faut trois.",
                    "The starting code draws one step. You need three.",
                )],
                checks: &[Check::Drawing],
                turtle: true,
            },
        ],
    },
    // ------------------------------------------------------------------ 3
    Lesson {
        id: "variables",
        title: tr("Les variables", "Variables"),
        body: &[
            Block::P(tr(
                "Une **variable** est une boîte qui porte un nom et contient une valeur. On la crée avec le mot `var`, puis on peut lire sa valeur ou la changer.",
                "A **variable** is a box with a name that holds a value. You create it with the word `var`, then you can read its value or change it.",
            )),
            Block::Code(
                "func _ready():\n\tvar health = 100\n\tprint(health)\n\thealth = 80\n\tprint(health)",
            ),
            Block::P(tr(
                "On écrit `var` seulement la première fois, pour créer la variable. Ensuite, on utilise juste son nom. Un nom de variable ne contient ni espace ni accent : on écrit par exemple `health` ou `max_speed`.",
                "You write `var` only the first time, to create the variable. After that, just use its name. A variable name has no spaces or accents: write for example `health` or `max_speed`.",
            )),
            Block::Tip(tr(
                "Si GDScript dit qu'un nom « n'est pas déclaré », vérifie l'orthographe : une seule lettre de différence suffit pour que ce soit un autre nom.",
                "If GDScript says a name is \u{201c}not declared\u{201d}, check the spelling: one letter of difference makes it another name.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "lives",
                title: tr("Trois vies", "Three lives"),
                goal: tr(
                    "Crée une variable `lives` qui vaut 3 et affiche-la. Ensuite, donne-lui la valeur 2 et affiche-la de nouveau.",
                    "Create a variable `lives` set to 3 and print it. Then give it the value 2 and print it again.",
                ),
                starter: "func _ready():\n\tvar lives = 3\n",
                solution: "func _ready():\n\tvar lives = 3\n\tprint(lives)\n\tlives = 2\n\tprint(lives)\n",
                hints: &[tr(
                    "Pour afficher une variable, écris son nom dans `print()`, sans guillemets.",
                    "To print a variable, put its name in `print()`, without quotes.",
                )],
                checks: &[Check::Output(&["3", "2"])],
                turtle: false,
            },
            Exercise {
                id: "fix-name",
                title: tr("Trouve l'erreur", "Find the bug"),
                goal: tr(
                    "Ce programme devrait afficher `10`, mais il contient une erreur. Exécute-le, lis le message d'erreur et corrige-le.",
                    "This program should print `10`, but it has a bug. Run it, read the error message and fix it.",
                ),
                starter: "func _ready():\n\tvar energy = 10\n\tprint(enrgy)\n",
                solution: "func _ready():\n\tvar energy = 10\n\tprint(energy)\n",
                hints: &[tr(
                    "Compare lettre par lettre le nom de la variable et ce qui est écrit dans `print()`.",
                    "Compare the variable's name and what is written in `print()`, letter by letter.",
                )],
                checks: &[Check::Output(&["10"])],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 4
    Lesson {
        id: "types",
        title: tr("Nombres, textes et booléens", "Numbers, text and booleans"),
        body: &[
            Block::P(tr(
                "Chaque valeur a un **type**. `int` : un nombre entier (3, -12). `float` : un nombre à virgule, écrit avec un point (2.5). `String` : du texte entre guillemets. `bool` : `true` (vrai) ou `false` (faux).",
                "Every value has a **type**. `int`: a whole number (3, -12). `float`: a decimal number, written with a dot (2.5). `String`: text between quotes. `bool`: `true` or `false`.",
            )),
            Block::P(tr(
                "Le signe `+` additionne des nombres et colle des textes. Mais un texte et un nombre ne se collent pas directement : il faut d'abord transformer le nombre en texte avec `str()`.",
                "The `+` sign adds numbers and joins strings. But a string and a number cannot be joined directly: first turn the number into text with `str()`.",
            )),
            Block::Code(
                "func _ready():\n\tvar player = \"Robi\"\n\tvar score = 42\n\tprint(player + \" has \" + str(score) + \" points\")",
            ),
            Block::Tip(tr(
                "Attention : en GDScript, diviser deux entiers donne un entier. `7 / 2` vaut `3`. Pour obtenir `3.5`, il faut un float : `7 / 2.0`.",
                "Careful: in GDScript, dividing two integers gives an integer. `7 / 2` is `3`. To get `3.5`, you need a float: `7 / 2.0`.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "score-text",
                title: tr("Afficher le score", "Show the score"),
                goal: tr(
                    "Ce programme doit afficher `Score: 15`, mais il provoque une erreur. Corrige-le.",
                    "This program should print `Score: 15`, but it causes an error. Fix it.",
                ),
                starter: "func _ready():\n\tvar score = 15\n\tprint(\"Score: \" + score)\n",
                solution: "func _ready():\n\tvar score = 15\n\tprint(\"Score: \" + str(score))\n",
                hints: &[tr(
                    "On ne peut pas coller un `int` à un `String`. Quelle fonction transforme un nombre en texte ?",
                    "You cannot join an `int` to a `String`. Which function turns a number into text?",
                )],
                checks: &[Check::Output(&["Score: 15"])],
                turtle: false,
            },
            Exercise {
                id: "average",
                title: tr("Une moyenne", "An average"),
                goal: tr(
                    "Robi a obtenu 7 points en deux parties. Affiche sa moyenne par partie : `3.5`.",
                    "Robi scored 7 points in two games. Print the average per game: `3.5`.",
                ),
                starter: "func _ready():\n\tvar total = 7\n\tvar games = 2\n\tprint(total / games)\n",
                solution: "func _ready():\n\tvar total = 7\n\tvar games = 2\n\tprint(total / float(games))\n",
                hints: &[tr(
                    "Deux `int` divisés donnent un `int`. Transforme l'un des deux en `float` avec `float()`, ou écris `2.0`.",
                    "Two `int`s divided give an `int`. Turn one of them into a `float` with `float()`, or write `2.0`.",
                )],
                checks: &[Check::Output(&["3.5"])],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 5
    Lesson {
        id: "operators",
        title: tr("Calculer et modifier", "Computing and updating"),
        body: &[
            Block::P(tr(
                "Les opérateurs `+`, `-`, `*` (fois) et `/` (divisé par) font les calculs. `%` donne le **reste** de la division entière : `17 % 5` vaut `2`.",
                "The operators `+`, `-`, `*` (times) and `/` (divided by) do the maths. `%` gives the **remainder** of the integer division: `17 % 5` is `2`.",
            )),
            Block::P(tr(
                "Pour changer une variable à partir de sa propre valeur, on peut écrire `health = health - 10`, ou plus court : `health -= 10`. De même pour `+=`, `*=` et `/=`.",
                "To change a variable from its own value, write `health = health - 10`, or shorter: `health -= 10`. The same goes for `+=`, `*=` and `/=`.",
            )),
            Block::Code(
                "func _ready():\n\tvar coins = 10\n\tcoins += 5\n\tcoins *= 2\n\tprint(coins)\n\tprint(17 % 5)",
            ),
        ],
        exercises: &[
            Exercise {
                id: "ouch",
                title: tr("Aïe !", "Ouch!"),
                goal: tr(
                    "Le héros a 100 points de vie. Il reçoit trois coups de 15 points. Après chaque coup, affiche ses points de vie : `85`, `70`, `55`.",
                    "The hero has 100 health points. They take three hits of 15 points. After each hit, print their health: `85`, `70`, `55`.",
                ),
                starter: "func _ready():\n\tvar health = 100\n",
                solution: "func _ready():\n\tvar health = 100\n\thealth -= 15\n\tprint(health)\n\thealth -= 15\n\tprint(health)\n\thealth -= 15\n\tprint(health)\n",
                hints: &[tr(
                    "Utilise `health -= 15` puis `print(health)`, trois fois.",
                    "Use `health -= 15` then `print(health)`, three times.",
                )],
                checks: &[Check::Output(&["85", "70", "55"])],
                turtle: false,
            },
            Exercise {
                id: "share-candies",
                title: tr("Partager des bonbons", "Sharing candies"),
                goal: tr(
                    "Robi partage 47 bonbons entre 5 amis. Affiche combien chacun en reçoit (`9`), puis combien il en reste (`2`).",
                    "Robi shares 47 candies between 5 friends. Print how many each one gets (`9`), then how many are left (`2`).",
                ),
                starter: "func _ready():\n\tvar candies = 47\n\tvar friends = 5\n",
                solution: "func _ready():\n\tvar candies = 47\n\tvar friends = 5\n\tprint(candies / friends)\n\tprint(candies % friends)\n",
                hints: &[tr(
                    "La division de deux entiers donne le nombre par ami ; `%` donne le reste.",
                    "Dividing two integers gives the number per friend; `%` gives the remainder.",
                )],
                checks: &[Check::Output(&["9", "2"])],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 6
    Lesson {
        id: "own-functions",
        title: tr("Écrire ses fonctions", "Writing functions"),
        body: &[
            Block::P(tr(
                "On peut créer ses propres fonctions avec `func`, un nom, des parenthèses et deux-points. Le corps de la fonction est indenté. Une fonction ne fait rien tant qu'on ne l'appelle pas.",
                "You can create your own functions with `func`, a name, parentheses and a colon. The body of the function is indented. A function does nothing until it is called.",
            )),
            Block::Code(
                "func greet():\n\tprint(\"Hello!\")\n\tprint(\"Welcome to the game.\")\n\nfunc _ready():\n\tgreet()\n\tgreet()",
            ),
            Block::P(tr(
                "Écrire une fonction évite de répéter le même code : on l'écrit une fois, on l'appelle autant de fois qu'on veut.",
                "Writing a function avoids repeating the same code: write it once, call it as many times as you like.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "cheer",
                title: tr("Encourager", "Cheering"),
                goal: tr(
                    "Écris une fonction `cheer()` qui affiche `Go!`, et appelle-la deux fois dans `_ready()`.",
                    "Write a function `cheer()` that prints `Go!`, and call it twice in `_ready()`.",
                ),
                starter: "func _ready():\n\tprint(\"Go!\")\n\tprint(\"Go!\")\n",
                solution: "func cheer():\n\tprint(\"Go!\")\n\nfunc _ready():\n\tcheer()\n\tcheer()\n",
                hints: &[tr(
                    "Commence par `func cheer():` sur une ligne non indentée, avant `func _ready():`.",
                    "Start with `func cheer():` on a non-indented line, before `func _ready():`.",
                )],
                checks: &[
                    Check::Uses(Construct::Func("cheer")),
                    Check::Output(&["Go!", "Go!"]),
                ],
                turtle: false,
            },
            Exercise {
                id: "two-squares",
                title: tr("Deux carrés", "Two squares"),
                goal: tr(
                    "Complète la fonction `draw_square()` pour qu'elle dessine un carré de 100 pixels. Le programme dessinera alors deux carrés côte à côte.",
                    "Complete the function `draw_square()` so that it draws a 100-pixel square. The program will then draw two squares side by side.",
                ),
                starter: "func draw_square():\n\tpass\n\nfunc _ready():\n\tdraw_square()\n\tjump(150, 0)\n\tdraw_square()\n",
                solution: "func draw_square():\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n\tmove_forward(100)\n\tturn_right(90)\n\nfunc _ready():\n\tdraw_square()\n\tjump(150, 0)\n\tdraw_square()\n",
                hints: &[tr(
                    "`pass` veut dire « ne rien faire ». Remplace-le par les instructions du carré.",
                    "`pass` means \u{201c}do nothing\u{201d}. Replace it with the square's instructions.",
                )],
                checks: &[Check::Uses(Construct::Func("draw_square")), Check::Drawing],
                turtle: true,
            },
        ],
    },
    // ------------------------------------------------------------------ 7
    Lesson {
        id: "parameters-return",
        title: tr(
            "Paramètres et valeur de retour",
            "Parameters and return values",
        ),
        body: &[
            Block::P(tr(
                "Une fonction peut recevoir des **paramètres** : des variables remplies par les arguments de l'appel. `func draw_line(length):` reçoit une longueur.",
                "A function can take **parameters**: variables filled with the arguments of the call. `func draw_line(length):` receives a length.",
            )),
            Block::P(tr(
                "Une fonction peut aussi **renvoyer** une valeur avec `return`. L'appel est alors remplacé par cette valeur : on peut l'afficher ou la ranger dans une variable.",
                "A function can also **return** a value with `return`. The call is then replaced by that value: you can print it or store it in a variable.",
            )),
            Block::Code(
                "func double(n):\n\treturn n * 2\n\nfunc _ready():\n\tvar result = double(21)\n\tprint(result)",
            ),
            Block::Tip(tr(
                "`return` arrête la fonction : les lignes qui suivent ne sont pas exécutées.",
                "`return` stops the function: the lines after it do not run.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "square-number",
                title: tr("Le carré d'un nombre", "Squaring a number"),
                goal: tr(
                    "Complète la fonction `square(n)` pour qu'elle renvoie `n` multiplié par lui-même.",
                    "Complete the function `square(n)` so that it returns `n` multiplied by itself.",
                ),
                starter: "func square(n):\n\tpass\n\nfunc _ready():\n\tprint(square(5))\n",
                solution: "func square(n):\n\treturn n * n\n\nfunc _ready():\n\tprint(square(5))\n",
                hints: &[tr("Utilise `return n * n`.", "Use `return n * n`.")],
                checks: &[
                    Check::Returns {
                        call: "square(3)",
                        expected: "9",
                    },
                    Check::Returns {
                        call: "square(-4)",
                        expected: "16",
                    },
                    Check::Returns {
                        call: "square(0)",
                        expected: "0",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "full-name",
                title: tr("Nom complet", "Full name"),
                goal: tr(
                    "Écris une fonction `full_name(first, last)` qui renvoie le prénom et le nom séparés par une espace, par exemple `\"Ada Lovelace\"`.",
                    "Write a function `full_name(first, last)` that returns the first and last names separated by a space, for example `\"Ada Lovelace\"`.",
                ),
                starter: "func _ready():\n\tprint(full_name(\"Ada\", \"Lovelace\"))\n",
                solution: "func full_name(first, last):\n\treturn first + \" \" + last\n\nfunc _ready():\n\tprint(full_name(\"Ada\", \"Lovelace\"))\n",
                hints: &[tr(
                    "Colle trois textes avec `+` : le prénom, `\" \"` et le nom.",
                    "Join three strings with `+`: the first name, `\" \"` and the last name.",
                )],
                checks: &[
                    Check::Returns {
                        call: "full_name(\"Ada\", \"Lovelace\")",
                        expected: "\"Ada Lovelace\"",
                    },
                    Check::Returns {
                        call: "full_name(\"Alan\", \"Turing\")",
                        expected: "\"Alan Turing\"",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "rectangle",
                title: tr("Un rectangle sur mesure", "A custom rectangle"),
                goal: tr(
                    "Écris une fonction `draw_rectangle(width, height)` qui dessine un rectangle, puis appelle-la dans `_ready()` avec une largeur de 200 et une hauteur de 100.",
                    "Write a function `draw_rectangle(width, height)` that draws a rectangle, then call it in `_ready()` with a width of 200 and a height of 100.",
                ),
                starter: "func _ready():\n\tpass\n",
                solution: "func draw_rectangle(width, height):\n\tmove_forward(width)\n\tturn_right(90)\n\tmove_forward(height)\n\tturn_right(90)\n\tmove_forward(width)\n\tturn_right(90)\n\tmove_forward(height)\n\tturn_right(90)\n\nfunc _ready():\n\tdraw_rectangle(200, 100)\n",
                hints: &[tr(
                    "Dans la fonction, utilise `move_forward(width)` et `move_forward(height)` au lieu de nombres fixes.",
                    "Inside the function, use `move_forward(width)` and `move_forward(height)` instead of fixed numbers.",
                )],
                checks: &[
                    Check::Uses(Construct::Func("draw_rectangle")),
                    Check::Drawing,
                ],
                turtle: true,
            },
        ],
    },
    // ------------------------------------------------------------------ 8
    Lesson {
        id: "conditions",
        title: tr("Les conditions", "Conditions"),
        body: &[
            Block::P(tr(
                "`if` exécute un bloc seulement si une condition est vraie. On compare avec `==` (égal), `!=` (différent), `<`, `>`, `<=` et `>=`. `elif` teste une autre condition si la première est fausse, et `else` attrape tous les autres cas.",
                "`if` runs a block only when a condition is true. Compare with `==` (equal), `!=` (not equal), `<`, `>`, `<=` and `>=`. `elif` tests another condition when the first is false, and `else` catches every other case.",
            )),
            Block::Code(
                "func _ready():\n\tvar health = 30\n\tif health <= 0:\n\t\tprint(\"Game over\")\n\telif health < 50:\n\t\tprint(\"Careful!\")\n\telse:\n\t\tprint(\"All good\")",
            ),
            Block::Tip(tr(
                "`=` donne une valeur à une variable ; `==` compare deux valeurs. Ne les confonds pas !",
                "`=` gives a value to a variable; `==` compares two values. Don't mix them up!",
            )),
        ],
        exercises: &[
            Exercise {
                id: "describe-number",
                title: tr("Positif ou négatif ?", "Positive or negative?"),
                goal: tr(
                    "Écris `describe(n)` qui renvoie `\"positive\"` si `n` est plus grand que 0, `\"negative\"` s'il est plus petit, et `\"zero\"` sinon.",
                    "Write `describe(n)` that returns `\"positive\"` if `n` is greater than 0, `\"negative\"` if it is smaller, and `\"zero\"` otherwise.",
                ),
                starter: "func describe(n):\n\treturn \"positive\"\n",
                solution: "func describe(n):\n\tif n > 0:\n\t\treturn \"positive\"\n\telif n < 0:\n\t\treturn \"negative\"\n\telse:\n\t\treturn \"zero\"\n",
                hints: &[tr(
                    "Trois cas : `if`, `elif`, `else`, chacun avec son `return`.",
                    "Three cases: `if`, `elif`, `else`, each with its own `return`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "describe(5)",
                        expected: "\"positive\"",
                    },
                    Check::Returns {
                        call: "describe(-2)",
                        expected: "\"negative\"",
                    },
                    Check::Returns {
                        call: "describe(0)",
                        expected: "\"zero\"",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "grade",
                title: tr("Une mention", "A grade"),
                goal: tr(
                    "Écris `grade(points)` (sur 20) qui renvoie `\"A\"` à partir de 16, `\"B\"` à partir de 12, `\"C\"` à partir de 10 et `\"D\"` en dessous.",
                    "Write `grade(points)` (out of 20) that returns `\"A\"` from 16, `\"B\"` from 12, `\"C\"` from 10 and `\"D\"` below.",
                ),
                starter: "func grade(points):\n\tpass\n",
                solution: "func grade(points):\n\tif points >= 16:\n\t\treturn \"A\"\n\telif points >= 12:\n\t\treturn \"B\"\n\telif points >= 10:\n\t\treturn \"C\"\n\treturn \"D\"\n",
                hints: &[tr(
                    "Teste d'abord la plus grande limite : `if points >= 16:`. L'ordre des tests compte.",
                    "Test the highest limit first: `if points >= 16:`. The order of the tests matters.",
                )],
                checks: &[
                    Check::Returns {
                        call: "grade(18)",
                        expected: "\"A\"",
                    },
                    Check::Returns {
                        call: "grade(16)",
                        expected: "\"A\"",
                    },
                    Check::Returns {
                        call: "grade(12)",
                        expected: "\"B\"",
                    },
                    Check::Returns {
                        call: "grade(11)",
                        expected: "\"C\"",
                    },
                    Check::Returns {
                        call: "grade(4)",
                        expected: "\"D\"",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 9
    Lesson {
        id: "logic",
        title: tr("Et, ou, non", "And, or, not"),
        body: &[
            Block::P(tr(
                "On combine des conditions avec `and` (les deux doivent être vraies), `or` (au moins une doit être vraie) et `not` (inverse : vrai devient faux).",
                "Combine conditions with `and` (both must be true), `or` (at least one must be true) and `not` (reverses: true becomes false).",
            )),
            Block::Code(
                "func _ready():\n\tvar age = 14\n\tvar has_ticket = true\n\tif age >= 12 and has_ticket:\n\t\tprint(\"Welcome!\")\n\tif not has_ticket or age < 12:\n\t\tprint(\"Sorry...\")",
            ),
            Block::Tip(tr(
                "Une comparaison donne déjà un booléen : `return age >= 12` renvoie `true` ou `false` sans besoin de `if`.",
                "A comparison already gives a boolean: `return age >= 12` returns `true` or `false` without needing `if`.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "can-ride",
                title: tr("Le grand huit", "The roller coaster"),
                goal: tr(
                    "Écris `can_ride(height, age)` qui renvoie `true` si la taille est d'au moins 120 (cm) **et** l'âge d'au moins 8 ans, sinon `false`.",
                    "Write `can_ride(height, age)` that returns `true` if the height is at least 120 (cm) **and** the age at least 8, otherwise `false`.",
                ),
                starter: "func can_ride(height, age):\n\treturn false\n",
                solution: "func can_ride(height, age):\n\treturn height >= 120 and age >= 8\n",
                hints: &[tr(
                    "`return height >= 120 and age >= 8` suffit.",
                    "`return height >= 120 and age >= 8` is enough.",
                )],
                checks: &[
                    Check::Returns {
                        call: "can_ride(130, 10)",
                        expected: "true",
                    },
                    Check::Returns {
                        call: "can_ride(120, 8)",
                        expected: "true",
                    },
                    Check::Returns {
                        call: "can_ride(110, 10)",
                        expected: "false",
                    },
                    Check::Returns {
                        call: "can_ride(150, 7)",
                        expected: "false",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "weekend",
                title: tr("C'est le week-end ?", "Is it the weekend?"),
                goal: tr(
                    "Écris `is_weekend(day)` qui renvoie `true` si `day` vaut `\"saturday\"` **ou** `\"sunday\"`.",
                    "Write `is_weekend(day)` that returns `true` if `day` is `\"saturday\"` **or** `\"sunday\"`.",
                ),
                starter: "func is_weekend(day):\n\treturn day == \"saturday\"\n",
                solution: "func is_weekend(day):\n\treturn day == \"saturday\" or day == \"sunday\"\n",
                hints: &[tr(
                    "Il faut deux comparaisons complètes : `day == \"saturday\" or day == \"sunday\"`.",
                    "You need two full comparisons: `day == \"saturday\" or day == \"sunday\"`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "is_weekend(\"saturday\")",
                        expected: "true",
                    },
                    Check::Returns {
                        call: "is_weekend(\"sunday\")",
                        expected: "true",
                    },
                    Check::Returns {
                        call: "is_weekend(\"monday\")",
                        expected: "false",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 10
    Lesson {
        id: "while-loops",
        title: tr("Répéter avec while", "Repeating with while"),
        body: &[
            Block::P(tr(
                "Une boucle `while` répète son bloc **tant que** sa condition est vraie. Le bloc doit changer quelque chose, sinon la condition reste vraie et la boucle ne s'arrête jamais.",
                "A `while` loop repeats its block **as long as** its condition is true. The block must change something, otherwise the condition stays true and the loop never stops.",
            )),
            Block::Code(
                "func _ready():\n\tvar n = 3\n\twhile n > 0:\n\t\tprint(n)\n\t\tn -= 1\n\tprint(\"Go!\")",
            ),
            Block::Tip(tr(
                "Si ton programme dit qu'il a fait « trop d'étapes », c'est sûrement une boucle sans fin.",
                "If your program says it took \u{201c}too many steps\u{201d}, it is probably an endless loop.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "countdown",
                title: tr("Compte à rebours", "Countdown"),
                goal: tr(
                    "Avec une boucle `while`, affiche 5, 4, 3, 2, 1 (une ligne chacun), puis `Liftoff!`.",
                    "With a `while` loop, print 5, 4, 3, 2, 1 (one line each), then `Liftoff!`.",
                ),
                starter: "func _ready():\n\tvar n = 5\n\tprint(\"Liftoff!\")\n",
                solution: "func _ready():\n\tvar n = 5\n\twhile n > 0:\n\t\tprint(n)\n\t\tn -= 1\n\tprint(\"Liftoff!\")\n",
                hints: &[tr(
                    "Dans la boucle : affiche `n`, puis diminue-le de 1.",
                    "Inside the loop: print `n`, then decrease it by 1.",
                )],
                checks: &[
                    Check::Uses(Construct::While),
                    Check::Output(&["5", "4", "3", "2", "1", "Liftoff!"]),
                ],
                turtle: false,
            },
            Exercise {
                id: "doubling",
                title: tr("Toujours le double", "Doubling"),
                goal: tr(
                    "Pars de 1 et double le nombre tant qu'il est plus petit que 100, en l'affichant à chaque fois : 1, 2, 4, 8, 16, 32, 64.",
                    "Start from 1 and double the number while it is below 100, printing it each time: 1, 2, 4, 8, 16, 32, 64.",
                ),
                starter: "func _ready():\n\tvar n = 1\n",
                solution: "func _ready():\n\tvar n = 1\n\twhile n < 100:\n\t\tprint(n)\n\t\tn *= 2\n",
                hints: &[tr("`n *= 2` double `n`.", "`n *= 2` doubles `n`.")],
                checks: &[
                    Check::Uses(Construct::While),
                    Check::Output(&["1", "2", "4", "8", "16", "32", "64"]),
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 11
    Lesson {
        id: "for-loops",
        title: tr("Répéter avec for", "Repeating with for"),
        body: &[
            Block::P(tr(
                "`for i in range(5):` répète le bloc 5 fois ; `i` vaut 0, puis 1, 2, 3 et 4. `range(1, 4)` donne 1, 2, 3 (la fin n'est pas comprise) et `range(0, 10, 2)` compte de 2 en 2.",
                "`for i in range(5):` repeats the block 5 times; `i` is 0, then 1, 2, 3 and 4. `range(1, 4)` gives 1, 2, 3 (the end is not included) and `range(0, 10, 2)` counts in steps of 2.",
            )),
            Block::Code(
                "func _ready():\n\tfor i in range(1, 4):\n\t\tprint(\"Round \" + str(i))\n\tfor i in range(4):\n\t\tmove_forward(80)\n\t\tturn_right(90)",
            ),
            Block::Tip(tr(
                "Utilise `for` quand tu sais combien de fois répéter, `while` quand tu répètes jusqu'à ce qu'une condition change.",
                "Use `for` when you know how many times to repeat, `while` when you repeat until a condition changes.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "sum-100",
                title: tr("De 1 à 100", "From 1 to 100"),
                goal: tr(
                    "Avec une boucle `for`, calcule la somme des nombres de 1 à 100 et affiche-la.",
                    "With a `for` loop, compute the sum of the numbers from 1 to 100 and print it.",
                ),
                starter: "func _ready():\n\tvar total = 0\n\tprint(total)\n",
                solution: "func _ready():\n\tvar total = 0\n\tfor i in range(1, 101):\n\t\ttotal += i\n\tprint(total)\n",
                hints: &[
                    tr(
                        "`range(1, 101)` va de 1 à 100.",
                        "`range(1, 101)` goes from 1 to 100.",
                    ),
                    tr(
                        "Dans la boucle, ajoute `i` à `total`.",
                        "Inside the loop, add `i` to `total`.",
                    ),
                ],
                checks: &[Check::Uses(Construct::For), Check::Output(&["5050"])],
                turtle: false,
            },
            Exercise {
                id: "hexagon",
                title: tr("Un hexagone", "A hexagon"),
                goal: tr(
                    "Avec une boucle `for`, dessine un hexagone régulier (6 côtés de 80 pixels). À chaque coin, la tortue tourne de 360 / 6 = 60 degrés.",
                    "With a `for` loop, draw a regular hexagon (6 sides of 80 pixels). At each corner, the turtle turns 360 / 6 = 60 degrees.",
                ),
                starter: "func _ready():\n\tmove_forward(80)\n\tturn_right(60)\n",
                solution: "func _ready():\n\tfor i in range(6):\n\t\tmove_forward(80)\n\t\tturn_right(60)\n",
                hints: &[tr(
                    "Mets les deux instructions dans une boucle `for i in range(6):`.",
                    "Put the two instructions inside a `for i in range(6):` loop.",
                )],
                checks: &[Check::Uses(Construct::For), Check::Drawing],
                turtle: true,
            },
            Exercise {
                id: "times-table",
                title: tr("La table de 7", "The 7 times table"),
                goal: tr(
                    "Affiche la table de 7, de `7 x 1 = 7` à `7 x 10 = 70`, une ligne par multiplication.",
                    "Print the 7 times table, from `7 x 1 = 7` to `7 x 10 = 70`, one line per multiplication.",
                ),
                starter: "func _ready():\n\tprint(\"7 x 1 = 7\")\n",
                solution: "func _ready():\n\tfor i in range(1, 11):\n\t\tprint(\"7 x \" + str(i) + \" = \" + str(7 * i))\n",
                hints: &[tr(
                    "Construis chaque ligne avec `\"7 x \" + str(i) + \" = \" + str(7 * i)`.",
                    "Build each line with `\"7 x \" + str(i) + \" = \" + str(7 * i)`.",
                )],
                checks: &[Check::Output(&[
                    "7 x 1 = 7",
                    "7 x 2 = 14",
                    "7 x 3 = 21",
                    "7 x 4 = 28",
                    "7 x 5 = 35",
                    "7 x 6 = 42",
                    "7 x 7 = 49",
                    "7 x 8 = 56",
                    "7 x 9 = 63",
                    "7 x 10 = 70",
                ])],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 12
    Lesson {
        id: "arrays",
        title: tr("Les tableaux", "Arrays"),
        body: &[
            Block::P(tr(
                "Un **tableau** (`Array`) range plusieurs valeurs dans l'ordre, entre crochets. On lit un élément par son **indice**, qui commence à 0 : `items[0]` est le premier. `size()` donne le nombre d'éléments et `append()` en ajoute un à la fin.",
                "An **array** (`Array`) stores several values in order, between square brackets. Read an element by its **index**, which starts at 0: `items[0]` is the first one. `size()` gives the number of elements and `append()` adds one at the end.",
            )),
            Block::Code(
                "func _ready():\n\tvar fruits = [\"apple\", \"kiwi\"]\n\tfruits.append(\"mango\")\n\tprint(fruits[0])\n\tprint(fruits.size())\n\tfor fruit in fruits:\n\t\tprint(\"I like \" + fruit)",
            ),
            Block::Tip(tr(
                "`for x in array:` parcourt les éléments un par un : pas besoin d'indice.",
                "`for x in array:` goes through the elements one by one: no index needed.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "array-total",
                title: tr("Le total", "The total"),
                goal: tr(
                    "Écris `total(numbers)` qui renvoie la somme des nombres du tableau (0 pour un tableau vide).",
                    "Write `total(numbers)` that returns the sum of the numbers in the array (0 for an empty array).",
                ),
                starter: "func total(numbers):\n\tvar sum = 0\n\treturn sum\n",
                solution: "func total(numbers):\n\tvar sum = 0\n\tfor n in numbers:\n\t\tsum += n\n\treturn sum\n",
                hints: &[tr(
                    "Parcours le tableau avec `for n in numbers:` et ajoute chaque `n` à `sum`.",
                    "Go through the array with `for n in numbers:` and add each `n` to `sum`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "total([1, 2, 3])",
                        expected: "6",
                    },
                    Check::Returns {
                        call: "total([10, -4])",
                        expected: "6",
                    },
                    Check::Returns {
                        call: "total([])",
                        expected: "0",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "array-biggest",
                title: tr("Le plus grand", "The biggest"),
                goal: tr(
                    "Écris `biggest(numbers)` qui renvoie le plus grand nombre d'un tableau non vide, sans utiliser `max()`.",
                    "Write `biggest(numbers)` that returns the biggest number of a non-empty array, without using `max()`.",
                ),
                starter: "func biggest(numbers):\n\treturn numbers[0]\n",
                solution: "func biggest(numbers):\n\tvar best = numbers[0]\n\tfor n in numbers:\n\t\tif n > best:\n\t\t\tbest = n\n\treturn best\n",
                hints: &[
                    tr(
                        "Garde le meilleur trouvé jusqu'ici dans une variable, en commençant par le premier élément.",
                        "Keep the best found so far in a variable, starting with the first element.",
                    ),
                    tr(
                        "Pour chaque nombre, s'il est plus grand que le meilleur, il devient le meilleur.",
                        "For each number, if it is bigger than the best, it becomes the best.",
                    ),
                ],
                checks: &[
                    Check::Returns {
                        call: "biggest([3, 9, 2])",
                        expected: "9",
                    },
                    Check::Returns {
                        call: "biggest([-5, -2, -9])",
                        expected: "-2",
                    },
                    Check::Returns {
                        call: "biggest([7])",
                        expected: "7",
                    },
                    Check::Uses(Construct::For),
                ],
                turtle: false,
            },
            Exercise {
                id: "array-evens",
                title: tr("Les nombres pairs", "Even numbers"),
                goal: tr(
                    "Écris `evens(numbers)` qui renvoie un **nouveau** tableau contenant seulement les nombres pairs, dans le même ordre.",
                    "Write `evens(numbers)` that returns a **new** array containing only the even numbers, in the same order.",
                ),
                starter: "func evens(numbers):\n\tvar result = []\n\treturn result\n",
                solution: "func evens(numbers):\n\tvar result = []\n\tfor n in numbers:\n\t\tif n % 2 == 0:\n\t\t\tresult.append(n)\n\treturn result\n",
                hints: &[tr(
                    "Un nombre est pair si `n % 2 == 0`. Ajoute-le alors avec `result.append(n)`.",
                    "A number is even if `n % 2 == 0`. Then add it with `result.append(n)`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "evens([1, 2, 3, 4])",
                        expected: "[2, 4]",
                    },
                    Check::Returns {
                        call: "evens([7, 9])",
                        expected: "[]",
                    },
                    Check::Returns {
                        call: "evens([0, -2, 5])",
                        expected: "[0, -2]",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 13
    Lesson {
        id: "dictionaries",
        title: tr("Les dictionnaires", "Dictionaries"),
        body: &[
            Block::P(tr(
                "Un **dictionnaire** (`Dictionary`) associe des **clés** à des **valeurs**, entre accolades : `{\"potion\": 2, \"sword\": 1}`. On lit une valeur avec sa clé : `inventory[\"potion\"]`. On ajoute ou change une valeur de la même façon : `inventory[\"key\"] = 1`.",
                "A **dictionary** (`Dictionary`) links **keys** to **values**, between curly braces: `{\"potion\": 2, \"sword\": 1}`. Read a value with its key: `inventory[\"potion\"]`. Add or change a value the same way: `inventory[\"key\"] = 1`.",
            )),
            Block::Code(
                "func _ready():\n\tvar inventory = {\"potion\": 2, \"sword\": 1}\n\tinventory[\"potion\"] += 1\n\tinventory[\"shield\"] = 1\n\tprint(inventory)\n\tif inventory.has(\"sword\"):\n\t\tprint(\"Ready to fight!\")\n\tfor item in inventory:\n\t\tprint(item + \": \" + str(inventory[item]))",
            ),
            Block::Tip(tr(
                "`for key in dictionary:` parcourt les clés. Lire une clé qui n'existe pas provoque une erreur : vérifie d'abord avec `has()`.",
                "`for key in dictionary:` goes through the keys. Reading a key that does not exist is an error: check first with `has()`.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "count-items",
                title: tr("Compter l'inventaire", "Counting the inventory"),
                goal: tr(
                    "Écris `count_items(inventory)` qui renvoie le nombre total d'objets, c'est-à-dire la somme de toutes les valeurs.",
                    "Write `count_items(inventory)` that returns the total number of items, that is the sum of all the values.",
                ),
                starter: "func count_items(inventory):\n\treturn inventory.size()\n",
                solution: "func count_items(inventory):\n\tvar total = 0\n\tfor item in inventory:\n\t\ttotal += inventory[item]\n\treturn total\n",
                hints: &[tr(
                    "`size()` compte les clés, pas les objets. Parcours les clés et additionne `inventory[item]`.",
                    "`size()` counts the keys, not the items. Go through the keys and add up `inventory[item]`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "count_items({\"potion\": 2, \"sword\": 1})",
                        expected: "3",
                    },
                    Check::Returns {
                        call: "count_items({\"arrow\": 20})",
                        expected: "20",
                    },
                    Check::Returns {
                        call: "count_items({})",
                        expected: "0",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "add-item",
                title: tr("Ramasser un objet", "Picking up an item"),
                goal: tr(
                    "Écris `add_item(inventory, item)` qui ajoute 1 au nombre de `item` (en le créant s'il n'existe pas encore) et renvoie l'inventaire.",
                    "Write `add_item(inventory, item)` that adds 1 to the count of `item` (creating it if it does not exist yet) and returns the inventory.",
                ),
                starter: "func add_item(inventory, item):\n\tinventory[item] += 1\n\treturn inventory\n",
                solution: "func add_item(inventory, item):\n\tif inventory.has(item):\n\t\tinventory[item] += 1\n\telse:\n\t\tinventory[item] = 1\n\treturn inventory\n",
                hints: &[tr(
                    "Que se passe-t-il si `item` n'est pas encore dans le dictionnaire ? Utilise `has()`.",
                    "What happens if `item` is not in the dictionary yet? Use `has()`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "add_item({\"potion\": 1}, \"potion\")",
                        expected: "{\"potion\": 2}",
                    },
                    Check::Returns {
                        call: "add_item({}, \"key\")",
                        expected: "{\"key\": 1}",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 14
    Lesson {
        id: "static-types",
        title: tr("Les types statiques", "Static types"),
        body: &[
            Block::P(tr(
                "On peut indiquer le type d'une variable : `var speed: float = 2.5`. GDScript refuse alors d'y mettre une valeur d'un autre type, ce qui révèle des erreurs plus tôt. `var lives := 3` choisit le type automatiquement d'après la valeur.",
                "You can state the type of a variable: `var speed: float = 2.5`. GDScript then refuses values of another type, which reveals mistakes earlier. `var lives := 3` picks the type automatically from the value.",
            )),
            Block::P(tr(
                "Les paramètres et la valeur de retour d'une fonction peuvent aussi être typés : `func half(n: float) -> float:`.",
                "A function's parameters and return value can be typed too: `func half(n: float) -> float:`.",
            )),
            Block::Code(
                "func half(n: float) -> float:\n\treturn n / 2\n\nfunc _ready():\n\tvar lives: int = 3\n\tprint(half(lives))",
            ),
            Block::Tip(tr(
                "Godot conseille de typer son code : l'éditeur peut alors mieux t'aider et le jeu est plus rapide.",
                "Godot recommends typing your code: the editor can then help you better and the game runs faster.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "fix-type",
                title: tr("Mauvais type", "Wrong type"),
                goal: tr(
                    "Ce programme doit afficher `Robi`, mais le type de la variable ne convient pas. Corrige-le.",
                    "This program should print `Robi`, but the variable's type is wrong. Fix it.",
                ),
                starter: "func _ready():\n\tvar hero_name: int = \"Robi\"\n\tprint(hero_name)\n",
                solution: "func _ready():\n\tvar hero_name: String = \"Robi\"\n\tprint(hero_name)\n",
                hints: &[tr(
                    "Un texte est de type `String`.",
                    "Text has the type `String`.",
                )],
                checks: &[Check::Output(&["Robi"])],
                turtle: false,
            },
            Exercise {
                id: "typed-average",
                title: tr("Une moyenne bien typée", "A well-typed average"),
                goal: tr(
                    "Complète `average(a: float, b: float) -> float` pour qu'elle renvoie la moyenne de `a` et `b`. `average(2, 3)` doit renvoyer `2.5`.",
                    "Complete `average(a: float, b: float) -> float` so that it returns the average of `a` and `b`. `average(2, 3)` must return `2.5`.",
                ),
                starter: "func average(a: float, b: float) -> float:\n\treturn 0.0\n",
                solution: "func average(a: float, b: float) -> float:\n\treturn (a + b) / 2\n",
                hints: &[tr(
                    "Additionne puis divise par 2, avec des parenthèses : `(a + b) / 2`.",
                    "Add then divide by 2, with parentheses: `(a + b) / 2`.",
                )],
                checks: &[
                    Check::Returns {
                        call: "average(2, 3)",
                        expected: "2.5",
                    },
                    Check::Returns {
                        call: "average(10, 20)",
                        expected: "15.0",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 15
    Lesson {
        id: "match",
        title: tr("Choisir avec match", "Choosing with match"),
        body: &[
            Block::P(tr(
                "Quand une même valeur doit être comparée à beaucoup de possibilités, une longue chaîne de `if`/`elif` devient difficile à lire. `match` compare une valeur à une liste de **motifs** et exécute le bloc du premier qui correspond.",
                "When one value must be compared with many possibilities, a long chain of `if`/`elif` gets hard to read. `match` compares a value with a list of **patterns** and runs the block of the first one that fits.",
            )),
            Block::Code(
                "func describe(key):\n\tmatch key:\n\t\t\"up\", \"w\":\n\t\t\treturn \"jump\"\n\t\t\"down\", \"s\":\n\t\t\treturn \"crouch\"\n\t\t_:\n\t\t\treturn \"nothing\"\n\nfunc _ready():\n\tprint(describe(\"w\"))\n\tprint(describe(\"down\"))\n\tprint(describe(\"x\"))",
            ),
            Block::P(tr(
                "Un motif peut contenir plusieurs valeurs séparées par des virgules. Le motif `_` correspond à tout : on le met en dernier, comme un `else`.",
                "A pattern can hold several values separated by commas. The `_` pattern matches anything: put it last, like an `else`.",
            )),
            Block::Tip(tr(
                "Contrairement à `if`, `match` ne teste que l'égalité : pour « plus grand que 10 », il faut un `if`.",
                "Unlike `if`, `match` only tests equality: for \u{201c}greater than 10\u{201d}, you need an `if`.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "weapon-damage",
                title: tr("Les dégâts des armes", "Weapon damage"),
                goal: tr(
                    "Avec `match`, écris `damage(weapon)` qui renvoie 10 pour `\"sword\"`, 6 pour `\"bow\"`, 4 pour `\"staff\"` et 1 pour toute autre arme.",
                    "With `match`, write `damage(weapon)` that returns 10 for `\"sword\"`, 6 for `\"bow\"`, 4 for `\"staff\"` and 1 for any other weapon.",
                ),
                starter: "func damage(weapon):\n\tmatch weapon:\n\t\t\"sword\":\n\t\t\treturn 10\n",
                solution: "func damage(weapon):\n\tmatch weapon:\n\t\t\"sword\":\n\t\t\treturn 10\n\t\t\"bow\":\n\t\t\treturn 6\n\t\t\"staff\":\n\t\t\treturn 4\n\t\t_:\n\t\t\treturn 1\n",
                hints: &[tr(
                    "Ajoute un motif par arme, puis `_:` pour toutes les autres.",
                    "Add one pattern per weapon, then `_:` for all the others.",
                )],
                checks: &[
                    Check::Uses(Construct::Match),
                    Check::Returns {
                        call: "damage(\"sword\")",
                        expected: "10",
                    },
                    Check::Returns {
                        call: "damage(\"bow\")",
                        expected: "6",
                    },
                    Check::Returns {
                        call: "damage(\"staff\")",
                        expected: "4",
                    },
                    Check::Returns {
                        call: "damage(\"spoon\")",
                        expected: "1",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "season",
                title: tr("Les saisons", "Seasons"),
                goal: tr(
                    "Écris `season(month)` (1 à 12) qui renvoie `\"winter\"` pour 12, 1 et 2, `\"spring\"` pour 3, 4 et 5, `\"summer\"` pour 6, 7 et 8, `\"autumn\"` pour 9, 10 et 11, et `\"?\"` pour tout autre nombre. Utilise `match` avec plusieurs valeurs par motif.",
                    "Write `season(month)` (1 to 12) that returns `\"winter\"` for 12, 1 and 2, `\"spring\"` for 3, 4 and 5, `\"summer\"` for 6, 7 and 8, `\"autumn\"` for 9, 10 and 11, and `\"?\"` for any other number. Use `match` with several values per pattern.",
                ),
                starter: "func season(month):\n\treturn \"winter\"\n",
                solution: "func season(month):\n\tmatch month:\n\t\t12, 1, 2:\n\t\t\treturn \"winter\"\n\t\t3, 4, 5:\n\t\t\treturn \"spring\"\n\t\t6, 7, 8:\n\t\t\treturn \"summer\"\n\t\t9, 10, 11:\n\t\t\treturn \"autumn\"\n\t\t_:\n\t\t\treturn \"?\"\n",
                hints: &[tr(
                    "Un motif comme `12, 1, 2:` correspond à chacune de ces trois valeurs.",
                    "A pattern like `12, 1, 2:` matches each of these three values.",
                )],
                checks: &[
                    Check::Uses(Construct::Match),
                    Check::Returns {
                        call: "season(1)",
                        expected: "\"winter\"",
                    },
                    Check::Returns {
                        call: "season(4)",
                        expected: "\"spring\"",
                    },
                    Check::Returns {
                        call: "season(8)",
                        expected: "\"summer\"",
                    },
                    Check::Returns {
                        call: "season(11)",
                        expected: "\"autumn\"",
                    },
                    Check::Returns {
                        call: "season(13)",
                        expected: "\"?\"",
                    },
                ],
                turtle: false,
            },
        ],
    },
    // ------------------------------------------------------------------ 16
    Lesson {
        id: "vectors",
        title: tr("Positions et vecteurs", "Positions and vectors"),
        body: &[
            Block::P(tr(
                "Dans un jeu 2D, une position a deux nombres : *x* (vers la droite) et *y* (vers le bas). Godot les range dans un `Vector2`. On crée un vecteur avec `Vector2(x, y)` et on lit ses parties avec `.x` et `.y`.",
                "In a 2D game, a position has two numbers: *x* (to the right) and *y* (downward). Godot stores them in a `Vector2`. Create a vector with `Vector2(x, y)` and read its parts with `.x` and `.y`.",
            )),
            Block::Code(
                "func _ready():\n\tvar position = Vector2(100, 50)\n\tvar velocity = Vector2(3, -1)\n\tposition += velocity\n\tprint(position)\n\tprint(position.x)\n\tprint(velocity * 2)",
            ),
            Block::P(tr(
                "On additionne deux vecteurs partie par partie : c'est ainsi qu'on déplace un personnage de sa vitesse à chaque image. Multiplier un vecteur par un nombre l'allonge. `length()` donne sa longueur et `a.distance_to(b)` la distance entre deux positions.",
                "Two vectors are added part by part: that is how a character moves by its velocity every frame. Multiplying a vector by a number stretches it. `length()` gives its length and `a.distance_to(b)` the distance between two positions.",
            )),
            Block::Code(
                "func _ready():\n\tvar player = Vector2(0, 0)\n\tvar coin = Vector2(3, 4)\n\tprint(player.distance_to(coin))\n\tprint(coin.length())",
            ),
            Block::Tip(tr(
                "Dans Godot, chaque nœud 2D a une propriété `position` de type `Vector2` : tout ce que tu apprends ici sert directement dans tes jeux.",
                "In Godot, every 2D node has a `position` property of type `Vector2`: everything you learn here is used directly in your games.",
            )),
        ],
        exercises: &[
            Exercise {
                id: "position-after",
                title: tr("Où sera le vaisseau ?", "Where will the ship be?"),
                goal: tr(
                    "Écris `position_after(start, velocity, steps)` qui renvoie la position d'un vaisseau parti de `start`, qui avance de `velocity` à chaque pas, après `steps` pas.",
                    "Write `position_after(start, velocity, steps)` that returns the position of a ship that left `start` and moves by `velocity` at each step, after `steps` steps.",
                ),
                starter: "func position_after(start, velocity, steps):\n\treturn start\n",
                solution: "func position_after(start, velocity, steps):\n\treturn start + velocity * steps\n",
                hints: &[
                    tr(
                        "Après un pas : `start + velocity`. Après deux pas : `start + velocity + velocity`…",
                        "After one step: `start + velocity`. After two steps: `start + velocity + velocity`…",
                    ),
                    tr(
                        "Multiplie la vitesse par le nombre de pas.",
                        "Multiply the velocity by the number of steps.",
                    ),
                ],
                checks: &[
                    Check::Returns {
                        call: "position_after(Vector2(0, 0), Vector2(2, 1), 3)",
                        expected: "Vector2(6, 3)",
                    },
                    Check::Returns {
                        call: "position_after(Vector2(10, 10), Vector2(-1, 5), 4)",
                        expected: "Vector2(6, 30)",
                    },
                    Check::Returns {
                        call: "position_after(Vector2(7, 8), Vector2(1, 1), 0)",
                        expected: "Vector2(7, 8)",
                    },
                ],
                turtle: false,
            },
            Exercise {
                id: "in-range",
                title: tr("À portée ?", "In range?"),
                goal: tr(
                    "Écris `can_hit(player, enemy, reach)` qui renvoie `true` si l'ennemi est à une distance inférieure ou égale à `reach` du joueur, sinon `false`.",
                    "Write `can_hit(player, enemy, reach)` that returns `true` if the enemy is at a distance less than or equal to `reach` from the player, otherwise `false`.",
                ),
                starter: "func can_hit(player, enemy, reach):\n\treturn player.x - enemy.x <= reach\n",
                solution: "func can_hit(player, enemy, reach):\n\treturn player.distance_to(enemy) <= reach\n",
                hints: &[tr(
                    "Comparer seulement les *x* ne suffit pas : utilise `player.distance_to(enemy)`.",
                    "Comparing only the *x* values is not enough: use `player.distance_to(enemy)`.",
                )],
                checks: &[
                    Check::Uses(Construct::Method("distance_to")),
                    Check::Returns {
                        call: "can_hit(Vector2(0, 0), Vector2(3, 4), 5)",
                        expected: "true",
                    },
                    Check::Returns {
                        call: "can_hit(Vector2(0, 0), Vector2(3, 4), 4.9)",
                        expected: "false",
                    },
                    Check::Returns {
                        call: "can_hit(Vector2(10, 0), Vector2(0, 0), 3)",
                        expected: "false",
                    },
                ],
                turtle: false,
            },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{check_exercise, run_program};
    use std::collections::HashSet;

    #[test]
    fn ids_are_unique() {
        let mut lessons = HashSet::new();
        let mut exercises = HashSet::new();
        for l in LESSONS {
            assert!(lessons.insert(l.id), "duplicate lesson {}", l.id);
            for e in l.exercises {
                assert!(exercises.insert(e.id), "duplicate exercise {}", e.id);
            }
        }
        assert_eq!(exercises.len(), exercise_count());
        assert!(exercise("hexagon").is_some_and(|(i, _)| LESSONS[i].id == "for-loops"));
    }

    #[test]
    fn every_solution_passes_and_every_starter_fails() {
        for l in LESSONS {
            for e in l.exercises {
                let r = check_exercise(e, e.solution);
                assert!(r.passed, "solution of {} fails: {r:?}", e.id);
                let r = check_exercise(e, e.starter);
                assert!(!r.passed, "starter of {} already passes", e.id);
            }
        }
    }

    #[test]
    fn every_example_runs_without_error() {
        for l in LESSONS {
            for b in l.body {
                if let Block::Code(code) = b {
                    let r = run_program(code);
                    assert!(
                        r.error.is_none(),
                        "example of {} fails: {:?}",
                        l.id,
                        r.error
                    );
                }
            }
        }
    }

    #[test]
    fn every_text_is_translated() {
        for l in LESSONS {
            assert!(!l.title.fr.is_empty() && !l.title.en.is_empty());
            for e in l.exercises {
                for t in [e.title, e.goal].iter().chain(e.hints) {
                    assert!(!t.fr.is_empty() && !t.en.is_empty(), "{}", e.id);
                }
            }
        }
    }
}
