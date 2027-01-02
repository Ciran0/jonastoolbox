//! The course: lessons (explanations and examples to play with) and exercises with
//! automatic checks.
//!
//! Three parts: the basics of HTML, the basics of CSS, then what is most useful in the
//! battles (positions, shapes, transformations, shadows, gradients…). All texts and
//! exercises are original to this project.
//!
//! In texts, `backticks` mark code and `**` marks important words. Lesson and exercise ids
//! are stored in activity records: never change them (add new ones instead).

use crate::check::Check;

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

const fn p(fr: &'static str, en: &'static str) -> Block {
    Block::P(tr(fr, en))
}

const fn tip(fr: &'static str, en: &'static str) -> Block {
    Block::Tip(tr(fr, en))
}

/// A piece of a lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// A paragraph.
    P(Tr),
    /// An example, editable in the page.
    Code(&'static str),
    /// A highlighted tip.
    Tip(Tr),
}

/// An exercise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Exercise {
    /// Stable id, unique in the course.
    pub id: &'static str,
    /// Title.
    pub title: Tr,
    /// What to do.
    pub goal: Tr,
    /// The code the editor starts with.
    pub starter: &'static str,
    /// A correct solution (checked by the tests); also the model to copy for a drawing.
    pub solution: &'static str,
    /// Hints, revealed one at a time.
    pub hints: &'static [Tr],
    /// The checks.
    pub checks: &'static [Check],
}

impl Exercise {
    /// Whether the exercise is to copy a drawing.
    pub fn has_drawing(&self) -> bool {
        self.checks.iter().any(|c| matches!(c, Check::Draw(_)))
    }
}

/// The parts of the course.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The basics of HTML.
    Html,
    /// The basics of CSS.
    Css,
    /// Drawing with CSS, for the battles.
    Shapes,
}

impl Part {
    /// Its name.
    pub fn title(self) -> Tr {
        match self {
            Part::Html => tr("Les bases du HTML", "HTML basics"),
            Part::Css => tr("Les bases du CSS", "CSS basics"),
            Part::Shapes => tr("Dessiner en CSS", "Drawing with CSS"),
        }
    }
}

/// A lesson.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lesson {
    /// Stable id.
    pub id: &'static str,
    /// The part it belongs to.
    pub part: Part,
    /// Title.
    pub title: Tr,
    /// Explanations and examples.
    pub body: &'static [Block],
    /// Exercises, in order.
    pub exercises: &'static [Exercise],
}

/// The lesson with this id, and its index.
pub fn lesson(id: &str) -> Option<(usize, &'static Lesson)> {
    LESSONS.iter().enumerate().find(|(_, l)| l.id == id)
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

/// What a copied drawing needs: nearly perfect, a few pixels on the edges aside.
const SAME: Check = Check::Draw(crate::check::PERFECT);

/// The course.
pub static LESSONS: &[Lesson] = &[
    // ------------------------------------------------------------------ 1
    Lesson {
        id: "tags",
        part: Part::Html,
        title: tr("Les balises", "Tags"),
        body: &[
            p(
                "Une page web est un texte écrit en **HTML**. Le HTML dit à quoi sert chaque morceau de texte : ceci est un titre, cela est un paragraphe. Pour le dire, on entoure le texte de **balises**.",
                "A web page is a text written in **HTML**. HTML says what each piece of text is for: this is a heading, that is a paragraph. To say so, you wrap the text in **tags**.",
            ),
            Block::Code("<h1>Pizza</h1>\n<p>Une pizza avec du fromage.</p>"),
            p(
                "`<h1>` ouvre le titre et `</h1>` le ferme : la balise fermante a une barre `/` en plus. `h1` est le titre le plus important, puis viennent `h2`, `h3`… jusqu'à `h6`. `p` est un paragraphe.",
                "`<h1>` opens the heading and `</h1>` closes it: the closing tag has an extra slash `/`. `h1` is the most important heading, then come `h2`, `h3`… down to `h6`. `p` is a paragraph.",
            ),
            p(
                "À l'intérieur d'un paragraphe, `strong` marque un mot important et `em` un mot sur lequel on insiste.",
                "Inside a paragraph, `strong` marks an important word and `em` a word you stress.",
            ),
            Block::Code("<p>Attention, le four est <strong>très</strong> chaud !</p>"),
            tip(
                "Tous les exemples se modifient : change le code, le résultat suit aussitôt. Tu ne peux rien casser.",
                "You can change every example: edit the code and the result follows at once. You cannot break anything.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "first-page",
                title: tr("Ma première page", "My first page"),
                goal: tr(
                    "Écris un titre `h1` et, en dessous, un paragraphe `p`. Le texte est libre : présente ton jeu, ton film ou ton plat préféré.",
                    "Write an `h1` heading and, below it, a `p` paragraph. The text is up to you: present your favourite game, film or dish.",
                ),
                starter: "<h1>Mon titre</h1>\n",
                solution: "<h1>Mon titre</h1>\n<p>Un paragraphe.</p>\n",
                hints: &[tr(
                    "Ajoute une ligne : `<p>`, ton texte, puis `</p>`.",
                    "Add a line: `<p>`, your text, then `</p>`.",
                )],
                checks: &[Check::Text("h1"), Check::Text("p"), Check::Clean],
            },
            Exercise {
                id: "close-tags",
                title: tr("Chasse aux erreurs", "Bug hunt"),
                goal: tr(
                    "Cette page contient deux erreurs de balises. Corrige-les. Le mot « froid » doit rester dans une balise `strong`.",
                    "This page has two mistakes in its tags. Fix them. The word “froid” must stay in a `strong` tag.",
                ),
                starter: "<h1>Glace au citron<h1>\n<p>Un dessert bien <strong>froid.</p>\n",
                solution: "<h1>Glace au citron</h1>\n<p>Un dessert bien <strong>froid</strong>.</p>\n",
                hints: &[
                    tr(
                        "Regarde la fin du titre : la balise fermante a une barre `/`.",
                        "Look at the end of the heading: a closing tag has a slash `/`.",
                    ),
                    tr(
                        "Dans le paragraphe, `<strong>` n'est jamais fermé.",
                        "In the paragraph, `<strong>` is never closed.",
                    ),
                ],
                checks: &[Check::Text("h1"), Check::Text("p > strong"), Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 2
    Lesson {
        id: "nesting",
        part: Part::Html,
        title: tr("Des boîtes dans des boîtes", "Boxes inside boxes"),
        body: &[
            p(
                "Une balise et son contenu forment un **élément**. Un élément peut en contenir d'autres, comme une boîte qui contient des boîtes. Les listes en sont un bon exemple : `ul` est la liste, et chaque `li` est une ligne de la liste.",
                "A tag and its content make an **element**. An element can contain others, like a box containing boxes. Lists are a good example: `ul` is the list, and each `li` is a line of the list.",
            ),
            Block::Code("<ul>\n  <li>Tomates</li>\n  <li>Fromage</li>\n  <li>Olives</li>\n</ul>"),
            p(
                "Avec `ol` au lieu de `ul`, les lignes sont numérotées. L'élément qui contient s'appelle le **parent**, ceux qui sont dedans sont ses **enfants**.",
                "With `ol` instead of `ul`, the lines are numbered. The element outside is called the **parent**, those inside are its **children**.",
            ),
            p(
                "Il existe aussi une boîte qui ne veut rien dire de spécial : `div`. Elle sert à regrouper des éléments, et plus tard à dessiner.",
                "There is also a box with no special meaning: `div`. It is used to group elements, and later on to draw.",
            ),
            tip(
                "Décale vers la droite ce qui est à l'intérieur (touche Tab). L'ordinateur s'en moque, mais toi, tu vois tout de suite ce qui est dans quoi.",
                "Shift to the right what is inside (Tab key). The computer does not care, but you see at once what is inside what.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "shopping-list",
                title: tr("La liste de courses", "The shopping list"),
                goal: tr(
                    "Ajoute sous le titre une liste `ul` d'au moins trois lignes `li`.",
                    "Below the heading, add a `ul` list of at least three `li` lines.",
                ),
                starter: "<h2>Courses</h2>\n",
                solution: "<h2>Courses</h2>\n<ul>\n  <li>Lait</li>\n  <li>Pain</li>\n  <li>Pommes</li>\n</ul>\n",
                hints: &[tr(
                    "Ouvre `<ul>`, écris trois lignes `<li>…</li>`, puis ferme avec `</ul>`.",
                    "Open `<ul>`, write three `<li>…</li>` lines, then close with `</ul>`.",
                )],
                checks: &[Check::Has("ul > li", 3), Check::Text("li"), Check::Clean],
            },
            Exercise {
                id: "recipe",
                title: tr("La recette", "The recipe"),
                goal: tr(
                    "Range la recette dans une seule `div` : un titre `h2`, puis une liste numérotée `ol` d'au moins deux étapes.",
                    "Put the recipe in a single `div`: an `h2` heading, then a numbered list `ol` of at least two steps.",
                ),
                starter: "<h2>Gaufres</h2>\n<p>Mélanger</p>\n<p>Cuire</p>\n",
                solution: "<div>\n  <h2>Gaufres</h2>\n  <ol>\n    <li>Mélanger</li>\n    <li>Cuire</li>\n  </ol>\n</div>\n",
                hints: &[
                    tr(
                        "Dans la liste, chaque étape est un `li`, plus un `p`.",
                        "In the list, each step is a `li`, no longer a `p`.",
                    ),
                    tr(
                        "`<div>` va tout au début et `</div>` tout à la fin.",
                        "`<div>` goes at the very start and `</div>` at the very end.",
                    ),
                ],
                checks: &[
                    Check::Text("div > h2"),
                    Check::Has("div > ol > li", 2),
                    Check::Clean,
                ],
            },
        ],
    },
    // ------------------------------------------------------------------ 3
    Lesson {
        id: "attributes",
        part: Part::Html,
        title: tr("Les attributs et les liens", "Attributes and links"),
        body: &[
            p(
                "Une balise ouvrante peut contenir des informations en plus : les **attributs**. Un attribut a un nom, le signe `=` et une valeur entre guillemets. Un lien `a` a besoin de l'attribut `href` : l'adresse où il mène.",
                "An opening tag can hold extra information: **attributes**. An attribute has a name, the sign `=` and a value between quotes. A link `a` needs the `href` attribute: the address it leads to.",
            ),
            Block::Code(
                "<p>\n  Lis l'article sur les\n  <a href=\"https://fr.wikipedia.org/wiki/Gaufre\">gaufres</a>.\n</p>",
            ),
            p(
                "Deux attributs vont partout : `class` donne un nom à un groupe d'éléments, `id` donne un nom à un seul élément. Ils ne changent rien à l'écran, mais ils serviront à choisir ce qu'on décore.",
                "Two attributes go everywhere: `class` names a group of elements, `id` names a single element. They change nothing on the screen, but they will let us choose what to decorate.",
            ),
            Block::Code(
                "<p class=\"sale\">Chips</p>\n<p class=\"sucre\">Chocolat</p>\n<p class=\"sucre\" id=\"prefere\">Spéculoos</p>",
            ),
            tip(
                "Une image s'écrit `<img src=\"chat.jpg\" alt=\"Un chat roux\">`. `alt` décrit l'image à ceux qui ne la voient pas. `img` n'a pas de contenu, donc pas de balise fermante. Ici, sans fichiers, on dessinera nos images nous-mêmes !",
                "An image is written `<img src=\"cat.jpg\" alt=\"A ginger cat\">`. `alt` describes the image to those who cannot see it. `img` has no content, so no closing tag. Here, without files, we will draw our own pictures!",
            ),
        ],
        exercises: &[
            Exercise {
                id: "link",
                title: tr("Un lien", "A link"),
                goal: tr(
                    "Transforme le mot « Wikipédia » en lien vers `https://fr.wikipedia.org`.",
                    "Turn the word “Wikipédia” into a link to `https://fr.wikipedia.org`.",
                ),
                starter: "<p>Je cherche sur Wikipédia.</p>\n",
                solution: "<p>Je cherche sur <a href=\"https://fr.wikipedia.org\">Wikipédia</a>.</p>\n",
                hints: &[tr(
                    "Entoure seulement le mot : `<a href=\"…\">Wikipédia</a>`.",
                    "Wrap only the word: `<a href=\"…\">Wikipédia</a>`.",
                )],
                checks: &[Check::Text("p > a"), Check::Attr("a", "href"), Check::Clean],
            },
            Exercise {
                id: "classes",
                title: tr("Par équipes", "In teams"),
                goal: tr(
                    "Donne la classe `rouge` aux deux premiers joueurs, la classe `bleu` aux deux derniers, et l'id `capitaine` à un seul joueur.",
                    "Give the class `rouge` to the first two players, the class `bleu` to the last two, and the id `capitaine` to a single player.",
                ),
                starter: "<p class=\"rouge\">Ana</p>\n<p>Brahim</p>\n<p>Chloé</p>\n<p>David</p>\n",
                solution: "<p class=\"rouge\" id=\"capitaine\">Ana</p>\n<p class=\"rouge\">Brahim</p>\n<p class=\"bleu\">Chloé</p>\n<p class=\"bleu\">David</p>\n",
                hints: &[
                    tr(
                        "Les attributs vont dans la balise ouvrante : `<p class=\"bleu\">`.",
                        "Attributes go in the opening tag: `<p class=\"bleu\">`.",
                    ),
                    tr(
                        "Une balise peut avoir les deux : `<p class=\"rouge\" id=\"capitaine\">`.",
                        "A tag can have both: `<p class=\"rouge\" id=\"capitaine\">`.",
                    ),
                ],
                checks: &[
                    Check::Has("p.rouge", 2),
                    Check::Has("p.bleu", 2),
                    Check::Has("p#capitaine", 1),
                    Check::Clean,
                ],
            },
        ],
    },
    // ------------------------------------------------------------------ 4
    Lesson {
        id: "rules",
        part: Part::Css,
        title: tr("Décorer avec le CSS", "Decorating with CSS"),
        body: &[
            p(
                "Le HTML dit ce que sont les choses, le **CSS** dit à quoi elles ressemblent. On l'écrit dans un élément `style`, sous forme de **règles**.",
                "HTML says what things are, **CSS** says what they look like. You write it in a `style` element, as **rules**.",
            ),
            Block::Code(
                "<h1>Halloween</h1>\n<p>Le 31 octobre</p>\n\n<style>\n  h1 {\n    color: orange;\n    font-size: 50px;\n  }\n</style>",
            ),
            p(
                "`h1` est le **sélecteur** : à qui s'applique la règle. Entre les accolades, chaque ligne est une **déclaration** : une propriété, deux-points, une valeur, et un point-virgule à la fin.",
                "`h1` is the **selector**: whom the rule is for. Between the braces, each line is a **declaration**: a property, a colon, a value, and a semicolon at the end.",
            ),
            p(
                "`color` est la couleur du texte, `background` celle du fond, `font-size` la taille du texte et `text-align` sa place (`left`, `center`, `right`). Le fond de toute la page se change sur `body`.",
                "`color` is the colour of the text, `background` that of the background, `font-size` the size of the text and `text-align` its place (`left`, `center`, `right`). The background of the whole page is set on `body`.",
            ),
            Block::Code(
                "<h1>Halloween</h1>\n<p>Le 31 octobre</p>\n\n<style>\n  body {\n    background: black;\n    color: white;\n    text-align: center;\n  }\n  h1 {\n    color: orange;\n  }\n</style>",
            ),
            tip(
                "Presque toutes les tailles ont besoin d'une unité : `50px` et pas `50`. `px` veut dire pixel, un point de l'écran.",
                "Nearly all sizes need a unit: `50px`, not `50`. `px` means pixel, a dot on the screen.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "first-rule",
                title: tr("Un titre en couleur", "A coloured heading"),
                goal: tr(
                    "Mets le titre en rouge (`red`) et donne-lui une taille de `60px`.",
                    "Make the heading red (`red`) and give it a size of `60px`.",
                ),
                starter: "<h1>Attention !</h1>\n\n<style>\n  h1 {\n    color: blue;\n  }\n</style>\n",
                solution: "<h1>Attention !</h1>\n\n<style>\n  h1 {\n    color: red;\n    font-size: 60px;\n  }\n</style>\n",
                hints: &[tr(
                    "Change `blue`, puis ajoute une ligne `font-size: …;` dans les accolades.",
                    "Change `blue`, then add a line `font-size: …;` between the braces.",
                )],
                checks: &[
                    Check::Style("h1", "color: red"),
                    Check::Style("h1", "font-size: 60px"),
                    Check::Clean,
                ],
            },
            Exercise {
                id: "night",
                title: tr("Mode nuit", "Night mode"),
                goal: tr(
                    "Écris une règle pour `body` : fond `navy`, texte `white`, texte centré.",
                    "Write a rule for `body`: background `navy`, text `white`, text centred.",
                ),
                starter: "<h1>Bonne nuit</h1>\n<p>Il est tard.</p>\n\n<style>\n\n</style>\n",
                solution: "<h1>Bonne nuit</h1>\n<p>Il est tard.</p>\n\n<style>\n  body {\n    background: navy;\n    color: white;\n    text-align: center;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Commence par `body { }`, puis écris trois déclarations entre les accolades.",
                        "Start with `body { }`, then write three declarations between the braces.",
                    ),
                    tr(
                        "Les propriétés sont `background`, `color` et `text-align`.",
                        "The properties are `background`, `color` and `text-align`.",
                    ),
                ],
                checks: &[
                    Check::Style("body", "background: navy"),
                    Check::Style("body", "color: white"),
                    Check::Style("body", "text-align: center"),
                    Check::Clean,
                ],
            },
        ],
    },
    // ------------------------------------------------------------------ 5
    Lesson {
        id: "selectors",
        part: Part::Css,
        title: tr("Choisir avec les sélecteurs", "Choosing with selectors"),
        body: &[
            p(
                "Le sélecteur `p` choisit tous les paragraphes. Pour être plus précis, on se sert des classes et des id : `.nom` avec un point pour une classe, `#nom` avec un dièse pour un id.",
                "The selector `p` chooses every paragraph. To be more precise, use classes and ids: `.name` with a dot for a class, `#name` with a hash for an id.",
            ),
            Block::Code(
                "<p class=\"chaud\">Soleil</p>\n<p class=\"froid\">Neige</p>\n<p class=\"froid\" id=\"record\">Tempête</p>\n\n<style>\n  .chaud { color: red; }\n  .froid { color: blue; }\n  #record { font-size: 40px; }\n</style>",
            ),
            p(
                "Une espace veut dire « à l'intérieur de » : `ul strong` choisit les `strong` qui sont dans une `ul`. Une virgule veut dire « et aussi » : `h1, h2` choisit les deux.",
                "A space means “inside”: `ul strong` chooses the `strong`s that are in a `ul`. A comma means “and also”: `h1, h2` chooses both.",
            ),
            Block::Code(
                "<h2>Menu</h2>\n<p>Le <strong>plat</strong> du jour</p>\n<ul>\n  <li>Frites <strong>maison</strong></li>\n</ul>\n\n<style>\n  ul strong { color: green; }\n  h2, p { text-align: center; }\n</style>",
            ),
            tip(
                "Si deux règles se contredisent, la plus précise gagne : un id bat une classe, une classe bat une balise. À égalité, c'est la dernière écrite.",
                "If two rules disagree, the more precise one wins: an id beats a class, a class beats a tag. In a tie, the last one written wins.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "team-colors",
                title: tr("Les couleurs des équipes", "Team colours"),
                goal: tr(
                    "Écris les joueurs de la classe `rouge` en `red` et ceux de la classe `bleu` en `blue`, sans toucher au HTML.",
                    "Show the players of the class `rouge` in `red` and those of the class `bleu` in `blue`, without touching the HTML.",
                ),
                starter: "<p class=\"rouge\">Ana</p>\n<p class=\"bleu\">Chloé</p>\n<p class=\"rouge\">Brahim</p>\n<p>L'arbitre</p>\n\n<style>\n  p { color: gray; }\n</style>\n",
                solution: "<p class=\"rouge\">Ana</p>\n<p class=\"bleu\">Chloé</p>\n<p class=\"rouge\">Brahim</p>\n<p>L'arbitre</p>\n\n<style>\n  p { color: gray; }\n  .rouge { color: red; }\n  .bleu { color: blue; }\n</style>\n",
                hints: &[tr(
                    "N'oublie pas le point devant le nom de la classe : `.rouge { … }`.",
                    "Do not forget the dot before the name of the class: `.rouge { … }`.",
                )],
                checks: &[
                    Check::Style(".rouge", "color: red"),
                    Check::Style(".bleu", "color: blue"),
                    Check::Style("p:last-of-type", "color: gray"),
                    Check::Clean,
                ],
            },
            Exercise {
                id: "inside",
                title: tr("Seulement dans la liste", "Only in the list"),
                goal: tr(
                    "Mets en `green` les mots `strong` de la liste, mais pas celui du paragraphe. Ne change pas le HTML.",
                    "Make the `strong` words of the list `green`, but not the one in the paragraph. Do not change the HTML.",
                ),
                starter: "<p>Un menu <strong>simple</strong></p>\n<ul>\n  <li>Soupe <strong>bio</strong></li>\n  <li>Tarte <strong>locale</strong></li>\n</ul>\n\n<style>\n  strong { color: green; }\n</style>\n",
                solution: "<p>Un menu <strong>simple</strong></p>\n<ul>\n  <li>Soupe <strong>bio</strong></li>\n  <li>Tarte <strong>locale</strong></li>\n</ul>\n\n<style>\n  li strong { color: green; }\n</style>\n",
                hints: &[tr(
                    "Deux noms séparés par une espace : d'abord la boîte, puis ce qu'on cherche dedans.",
                    "Two names separated by a space: first the box, then what you look for inside.",
                )],
                checks: &[
                    Check::Style("ul strong", "color: green"),
                    Check::Style("p strong", "color: black"),
                    Check::Clean,
                ],
            },
        ],
    },
    // ------------------------------------------------------------------ 6
    Lesson {
        id: "colors",
        part: Part::Css,
        title: tr("Toutes les couleurs", "All the colours"),
        body: &[
            p(
                "Il y a environ 140 couleurs qui ont un nom : `tomato`, `gold`, `skyblue`, `hotpink`… Pour les autres, on mélange du rouge, du vert et du bleu, comme les petites lampes de l'écran.",
                "About 140 colours have a name: `tomato`, `gold`, `skyblue`, `hotpink`… For the others, you mix red, green and blue, like the tiny lamps of the screen.",
            ),
            p(
                "`rgb(255, 0, 0)` est du rouge pur : chaque nombre va de 0 (éteint) à 255 (au maximum). `#ff0000` dit la même chose en hexadécimal, avec deux signes par couleur, de `00` à `ff`. C'est l'écriture la plus courante.",
                "`rgb(255, 0, 0)` is pure red: each number goes from 0 (off) to 255 (full). `#ff0000` says the same in hexadecimal, with two signs per colour, from `00` to `ff`. It is the most common way.",
            ),
            Block::Code(
                "<div class=\"a\"></div>\n<div class=\"b\"></div>\n<div class=\"c\"></div>\n\n<style>\n  div { height: 80px; }\n  .a { background: tomato; }\n  .b { background: rgb(255, 200, 0); }\n  .c { background: #3366cc; }\n</style>",
            ),
            p(
                "Quand les deux signes sont pareils, on peut raccourcir : `#ff8800` devient `#f80`. Un quatrième nombre donne l'opacité : `rgb(0, 0, 0, 0.5)` est un noir à moitié transparent.",
                "When both signs are the same, you can shorten: `#ff8800` becomes `#f80`. A fourth number gives the opacity: `rgb(0, 0, 0, 0.5)` is a half-transparent black.",
            ),
            tip(
                "Dans les battles, les couleurs exactes sont données : il suffit de les copier.",
                "In the battles, the exact colours are given: just copy them.",
            ),
        ],
        exercises: &[Exercise {
            id: "mix",
            title: tr("Le mélange", "The mix"),
            goal: tr(
                "Le rouge et le vert au maximum, sans bleu, donnent du jaune. Écris ce jaune avec `rgb(…)` ou en hexadécimal comme fond de la `div`.",
                "Red and green at full, without blue, make yellow. Write this yellow with `rgb(…)` or in hexadecimal as the background of the `div`.",
            ),
            starter: "<div></div>\n\n<style>\n  div {\n    height: 200px;\n    background: rgb(255, 0, 0);\n  }\n</style>\n",
            solution: "<div></div>\n\n<style>\n  div {\n    height: 200px;\n    background: rgb(255, 255, 0);\n  }\n</style>\n",
            hints: &[tr(
                "L'ordre est rouge, vert, bleu. Il manque le vert.",
                "The order is red, green, blue. Green is missing.",
            )],
            checks: &[Check::Style("div", "background: #ffff00"), Check::Clean],
        }],
    },
    // ------------------------------------------------------------------ 7
    Lesson {
        id: "box",
        part: Part::Css,
        title: tr("Le modèle de boîte", "The box model"),
        body: &[
            p(
                "En CSS, tout est une boîte. `width` est sa largeur et `height` sa hauteur. Autour du contenu viennent trois couches : `padding`, l'espace à l'intérieur ; `border`, la bordure ; `margin`, l'espace à l'extérieur.",
                "In CSS, everything is a box. `width` is its width and `height` its height. Around the content come three layers: `padding`, the space inside; `border`, the border; `margin`, the space outside.",
            ),
            Block::Code(
                "<div>Salut</div>\n\n<style>\n  div {\n    width: 150px;\n    height: 60px;\n    padding: 20px;\n    border: 10px solid navy;\n    margin: 30px;\n    background: gold;\n  }\n</style>",
            ),
            p(
                "Attention : `padding` et `border` s'ajoutent à la taille. La boîte de l'exemple mesure 150 + 2 × 20 + 2 × 10 = 210 pixels de large. Avec `box-sizing: border-box`, ils sont compris dans `width`.",
                "Careful: `padding` and `border` add to the size. The box of the example is 150 + 2 × 20 + 2 × 10 = 210 pixels wide. With `box-sizing: border-box`, they are included in `width`.",
            ),
            p(
                "On peut viser un seul côté : `margin-left: 20px`. Ou donner quatre valeurs, dans le sens des aiguilles d'une montre : haut, droite, bas, gauche. Avec deux valeurs, la première est pour haut et bas, la deuxième pour gauche et droite.",
                "You can aim at one side: `margin-left: 20px`. Or give four values, clockwise: top, right, bottom, left. With two values, the first is for top and bottom, the second for left and right.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 100px;\n    height: 100px;\n    margin: 20px 0 0 80px;\n    background: teal;\n  }\n</style>",
            ),
            tip(
                "Le navigateur ajoute de lui-même 8 pixels de marge autour de la page. Pour dessiner au pixel près, commence par `body { margin: 0; }`.",
                "The browser adds 8 pixels of margin around the page by itself. To draw to the pixel, start with `body { margin: 0; }`.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "box-size",
                title: tr("Un rectangle", "A rectangle"),
                goal: tr(
                    "Copie le modèle : un rectangle `teal` de 200 pixels sur 100, collé au coin en haut à gauche.",
                    "Copy the model: a `teal` rectangle of 200 by 100 pixels, right in the top left corner.",
                ),
                starter: "<div></div>\n\n<style>\n  div {\n    width: 100px;\n    height: 100px;\n    background: teal;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n  }\n  div {\n    width: 200px;\n    height: 100px;\n    background: teal;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Il reste une petite bande blanche autour ? C'est la marge de `body`.",
                        "Is there a small white strip around it? That is the margin of `body`.",
                    ),
                    tr(
                        "Ajoute la règle `body { margin: 0; }`.",
                        "Add the rule `body { margin: 0; }`.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "box-border",
                title: tr("Encadré", "Framed"),
                goal: tr(
                    "Copie le modèle : un carré `gold` de 100 pixels, entouré d'une bordure `navy` de 20 pixels, à 50 pixels des bords de la page.",
                    "Copy the model: a `gold` square of 100 pixels, with a `navy` border of 20 pixels, 50 pixels away from the edges of the page.",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n  }\n  div {\n    width: 100px;\n    height: 100px;\n    background: gold;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 50px;\n  }\n  div {\n    width: 100px;\n    height: 100px;\n    background: gold;\n    border: 20px solid navy;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Une bordure s'écrit `border: épaisseur solid couleur;`.",
                        "A border is written `border: thickness solid colour;`.",
                    ),
                    tr(
                        "Pour l'écarter des bords, donne une marge de 50 pixels à `body`.",
                        "To move it away from the edges, give `body` a margin of 50 pixels.",
                    ),
                ],
                checks: &[SAME, Check::Uses("border"), Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 8
    Lesson {
        id: "flex",
        part: Part::Css,
        title: tr("Ranger avec flex", "Arranging with flex"),
        body: &[
            p(
                "Par défaut, les `div` s'empilent de haut en bas. Avec `display: flex` sur le **parent**, ses enfants se mettent côte à côte.",
                "By default, `div`s stack from top to bottom. With `display: flex` on the **parent**, its children go side by side.",
            ),
            Block::Code(
                "<div class=\"ligne\">\n  <div></div>\n  <div></div>\n  <div></div>\n</div>\n\n<style>\n  .ligne {\n    display: flex;\n    gap: 20px;\n  }\n  .ligne div {\n    width: 80px;\n    height: 80px;\n    background: tomato;\n  }\n</style>",
            ),
            p(
                "`gap` met de l'espace entre les enfants. `justify-content` les place dans le sens de la ligne : `center`, `flex-end`, `space-between`… `align-items` les place dans l'autre sens, de haut en bas.",
                "`gap` puts space between the children. `justify-content` places them along the line: `center`, `flex-end`, `space-between`… `align-items` places them the other way, from top to bottom.",
            ),
            p(
                "C'est la façon la plus simple de **centrer** quelque chose. La page mesure 300 pixels de haut ici : on le dit à `body`, sinon il est juste assez haut pour son contenu.",
                "It is the simplest way to **centre** something. The page is 300 pixels high here: we tell `body`, otherwise it is only as high as its content.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  body {\n    margin: 0;\n    height: 300px;\n    display: flex;\n    justify-content: center;\n    align-items: center;\n  }\n  div {\n    width: 100px;\n    height: 100px;\n    background: purple;\n  }\n</style>",
            ),
            tip(
                "`flex-direction: column` remet les enfants de haut en bas. Alors `justify-content` agit de haut en bas, et `align-items` de gauche à droite.",
                "`flex-direction: column` puts the children back from top to bottom. Then `justify-content` works from top to bottom, and `align-items` from left to right.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "flag",
                title: tr("Le drapeau", "The flag"),
                goal: tr(
                    "Trois bandes verticales qui remplissent la page (400 × 300 pixels) : `black`, `gold` et `red`. Celle du milieu fait 200 pixels de large, les autres 100.",
                    "Three vertical bands that fill the page (400 × 300 pixels): `black`, `gold` and `red`. The middle one is 200 pixels wide, the others 100.",
                ),
                starter: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n<div class=\"c\"></div>\n\n<style>\n  body {\n    margin: 0;\n  }\n  div {\n    width: 100px;\n    height: 300px;\n  }\n  .a { background: black; }\n  .b { background: gold; }\n  .c { background: red; }\n</style>\n",
                solution: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n<div class=\"c\"></div>\n\n<style>\n  body {\n    margin: 0;\n    display: flex;\n  }\n  div {\n    width: 100px;\n    height: 300px;\n  }\n  .a { background: black; }\n  .b { background: gold; width: 200px; }\n  .c { background: red; }\n</style>\n",
                hints: &[
                    tr(
                        "Le parent des trois `div` est `body` : c'est lui qui reçoit `display: flex`.",
                        "The parent of the three `div`s is `body`: that is where `display: flex` goes.",
                    ),
                    tr(
                        "Dans `.b`, ajoute une autre largeur : elle remplace celle de `div`.",
                        "In `.b`, add another width: it replaces that of `div`.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "center",
                title: tr("En plein milieu", "Right in the middle"),
                goal: tr(
                    "Place le carré `orange` de 120 pixels exactement au centre de la page.",
                    "Place the `orange` square of 120 pixels exactly in the centre of the page.",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n    height: 300px;\n  }\n  div {\n    width: 120px;\n    height: 120px;\n    background: orange;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n    height: 300px;\n    display: flex;\n    justify-content: center;\n    align-items: center;\n  }\n  div {\n    width: 120px;\n    height: 120px;\n    background: orange;\n  }\n</style>\n",
                hints: &[tr(
                    "Il faut trois déclarations de plus dans `body` : `display`, `justify-content` et `align-items`.",
                    "You need three more declarations in `body`: `display`, `justify-content` and `align-items`.",
                )],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 9
    Lesson {
        id: "radius",
        part: Part::Shapes,
        title: tr("Coins ronds et cercles", "Round corners and circles"),
        body: &[
            p(
                "Maintenant, on dessine ! Dans les battles, il faut copier une image avec le moins de code possible. Première astuce : `border-radius` arrondit les coins.",
                "Now we draw! In the battles, you have to copy a picture with as little code as possible. First trick: `border-radius` rounds the corners.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 200px;\n    height: 120px;\n    background: crimson;\n    border-radius: 30px;\n  }\n</style>",
            ),
            p(
                "Avec `border-radius: 50%`, un carré devient un **cercle** et un rectangle une ellipse.",
                "With `border-radius: 50%`, a square becomes a **circle** and a rectangle an ellipse.",
            ),
            p(
                "Avec quatre valeurs, on règle chaque coin : en haut à gauche, en haut à droite, en bas à droite, en bas à gauche.",
                "With four values, you set each corner: top left, top right, bottom right, bottom left.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 200px;\n    height: 100px;\n    background: seagreen;\n    border-radius: 100px 100px 0 0;\n  }\n</style>",
            ),
            tip(
                "Change les valeurs de l'exemple une par une : comment obtenir un quart de cercle ? Une feuille d'arbre ?",
                "Change the values of the example one by one: how do you get a quarter of a circle? A leaf?",
            ),
        ],
        exercises: &[
            Exercise {
                id: "disc",
                title: tr("La balle", "The ball"),
                goal: tr(
                    "Transforme le carré en un cercle `hotpink` de 200 pixels, à 50 pixels du haut et 100 pixels de la gauche.",
                    "Turn the square into a `hotpink` circle of 200 pixels, 50 pixels from the top and 100 pixels from the left.",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n  }\n  div {\n    width: 100px;\n    height: 100px;\n    background: hotpink;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n  }\n  div {\n    width: 200px;\n    height: 200px;\n    background: hotpink;\n    border-radius: 50%;\n  }\n</style>\n",
                hints: &[tr(
                    "Change les deux tailles, puis ajoute `border-radius: 50%;`.",
                    "Change both sizes, then add `border-radius: 50%;`.",
                )],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "leaf",
                title: tr("La feuille", "The leaf"),
                goal: tr(
                    "Dessine une feuille : un carré `limegreen` de 200 pixels dont deux coins opposés sont arrondis de 100 pixels (en haut à droite et en bas à gauche).",
                    "Draw a leaf: a `limegreen` square of 200 pixels with two opposite corners rounded by 100 pixels (top right and bottom left).",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n  }\n  div {\n    width: 200px;\n    height: 200px;\n    background: limegreen;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n  }\n  div {\n    width: 200px;\n    height: 200px;\n    background: limegreen;\n    border-radius: 0 100px;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Quatre valeurs, dans l'ordre : haut gauche, haut droite, bas droite, bas gauche.",
                        "Four values, in order: top left, top right, bottom right, bottom left.",
                    ),
                    tr(
                        "Deux valeurs sont à `0` et deux à `100px`.",
                        "Two values are `0` and two are `100px`.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 10
    Lesson {
        id: "position",
        part: Part::Shapes,
        title: tr("Placer au pixel près", "Placing to the pixel"),
        body: &[
            p(
                "`position: absolute` sort un élément de la pile : il ne pousse plus les autres. On le place avec `left` et `top`, la distance depuis le bord gauche et le haut. `right` et `bottom` existent aussi.",
                "`position: absolute` takes an element out of the stack: it no longer pushes the others. You place it with `left` and `top`, the distance from the left edge and the top. `right` and `bottom` exist too.",
            ),
            Block::Code(
                "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    position: absolute;\n    width: 120px;\n    height: 120px;\n  }\n  .a {\n    left: 50px;\n    top: 50px;\n    background: royalblue;\n  }\n  .b {\n    left: 110px;\n    top: 110px;\n    background: gold;\n  }\n</style>",
            ),
            p(
                "Quand deux éléments se recouvrent, le dernier écrit est au-dessus. `z-index` change cet ordre : le plus grand nombre passe devant.",
                "When two elements overlap, the last one written is on top. `z-index` changes this order: the largest number goes in front.",
            ),
            p(
                "Les distances se comptent depuis la page, ou depuis le premier parent qui a lui-même une `position`. Un dessin placé dans un autre se déplace donc avec lui.",
                "Distances are counted from the page, or from the first parent that has a `position` itself. So a drawing placed inside another moves with it.",
            ),
            Block::Code(
                "<div>\n  <i></i>\n</div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 50px;\n    width: 200px;\n    height: 200px;\n    background: navy;\n    overflow: hidden;\n  }\n  i {\n    position: absolute;\n    left: 100px;\n    top: 100px;\n    width: 150px;\n    height: 150px;\n    border-radius: 50%;\n    background: gold;\n  }\n</style>",
            ),
            tip(
                "`overflow: hidden` coupe ce qui dépasse. Enlève cette ligne de l'exemple pour voir la différence.",
                "`overflow: hidden` cuts what sticks out. Remove this line from the example to see the difference.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "four-corners",
                title: tr("Aux deux bouts", "At both ends"),
                goal: tr(
                    "Deux carrés de 100 pixels : le `red` en haut à gauche, le `blue` en bas à droite de la page, collés aux bords.",
                    "Two squares of 100 pixels: the `red` one in the top left, the `blue` one in the bottom right of the page, touching the edges.",
                ),
                starter: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    position: absolute;\n    width: 100px;\n    height: 100px;\n  }\n  .a {\n    background: red;\n  }\n  .b {\n    background: blue;\n  }\n</style>\n",
                solution: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    position: absolute;\n    width: 100px;\n    height: 100px;\n  }\n  .a {\n    background: red;\n    left: 0;\n    top: 0;\n  }\n  .b {\n    background: blue;\n    right: 0;\n    bottom: 0;\n  }\n</style>\n",
                hints: &[tr(
                    "`left: 0; top: 0;` pour l'un, `right: 0; bottom: 0;` pour l'autre.",
                    "`left: 0; top: 0;` for one, `right: 0; bottom: 0;` for the other.",
                )],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "eye",
                title: tr("L'œil", "The eye"),
                goal: tr(
                    "Sur un fond `skyblue`, un cercle `white` de 200 pixels au milieu de la page. Dedans, un cercle `black` de 80 pixels, à 100 pixels de la gauche et 60 pixels du haut du cercle blanc.",
                    "On a `skyblue` background, a `white` circle of 200 pixels in the middle of the page. Inside it, a `black` circle of 80 pixels, 100 pixels from the left and 60 pixels from the top of the white circle.",
                ),
                starter: "<div>\n  <i></i>\n</div>\n\n<style>\n  body {\n    background: skyblue;\n  }\n  div {\n    position: absolute;\n    left: 100px;\n    top: 50px;\n    width: 200px;\n    height: 200px;\n    border-radius: 50%;\n    background: white;\n  }\n</style>\n",
                solution: "<div>\n  <i></i>\n</div>\n\n<style>\n  body {\n    background: skyblue;\n  }\n  div {\n    position: absolute;\n    left: 100px;\n    top: 50px;\n    width: 200px;\n    height: 200px;\n    border-radius: 50%;\n    background: white;\n  }\n  i {\n    position: absolute;\n    left: 100px;\n    top: 60px;\n    width: 80px;\n    height: 80px;\n    border-radius: 50%;\n    background: black;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Écris une règle pour `i`, avec les mêmes propriétés que pour `div`.",
                        "Write a rule for `i`, with the same properties as for `div`.",
                    ),
                    tr(
                        "`i` est dans la `div` : `left` et `top` se comptent depuis la `div`.",
                        "`i` is inside the `div`: `left` and `top` are counted from the `div`.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 11
    Lesson {
        id: "transform",
        part: Part::Shapes,
        title: tr("Tourner et agrandir", "Turning and scaling"),
        body: &[
            p(
                "`transform` déforme un élément sans déranger les autres. `rotate(45deg)` le tourne de 45 degrés, `scale(2)` double sa taille, `translate(20px, 50px)` le déplace, `skew(20deg)` le penche.",
                "`transform` distorts an element without disturbing the others. `rotate(45deg)` turns it by 45 degrees, `scale(2)` doubles its size, `translate(20px, 50px)` moves it, `skew(20deg)` slants it.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 120px;\n    height: 120px;\n    margin: 80px 130px;\n    background: darkorange;\n    transform: rotate(45deg);\n  }\n</style>",
            ),
            p(
                "Par défaut, l'élément tourne autour de son centre. `transform-origin` change ce point : `transform-origin: top left` le fait tourner autour de son coin.",
                "By default, the element turns around its centre. `transform-origin` changes this point: `transform-origin: top left` makes it turn around its corner.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 200px;\n    top: 150px;\n    width: 120px;\n    height: 20px;\n    background: black;\n    transform-origin: left;\n    transform: rotate(-60deg);\n  }\n</style>",
            ),
            tip(
                "Une astuce célèbre pour centrer : `left: 50%; top: 50%; transform: translate(-50%, -50%);`. Dans `translate`, `50%` est la moitié de l'élément lui-même.",
                "A famous trick to centre: `left: 50%; top: 50%; transform: translate(-50%, -50%);`. In `translate`, `50%` is half of the element itself.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "rhombus",
                title: tr("Le losange", "The rhombus"),
                goal: tr(
                    "Copie le modèle : le carré `tomato` a tourné de 45 degrés.",
                    "Copy the model: the `tomato` square has turned by 45 degrees.",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n  }\n  div {\n    position: absolute;\n    left: 130px;\n    top: 80px;\n    width: 140px;\n    height: 140px;\n    background: tomato;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 0;\n  }\n  div {\n    position: absolute;\n    left: 130px;\n    top: 80px;\n    width: 140px;\n    height: 140px;\n    background: tomato;\n    transform: rotate(45deg);\n  }\n</style>\n",
                hints: &[tr(
                    "Une seule ligne suffit : `transform: rotate(…);`. L'unité des angles est `deg`.",
                    "One line is enough: `transform: rotate(…);`. The unit for angles is `deg`.",
                )],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "cross",
                title: tr("La croix", "The cross"),
                goal: tr(
                    "Dessine une grande croix `crimson` : deux barres de 200 pixels sur 40, au même endroit, l'une tournée de 45 degrés, l'autre de -45 degrés.",
                    "Draw a large `crimson` cross: two bars of 200 by 40 pixels, in the same place, one turned by 45 degrees, the other by -45 degrees.",
                ),
                starter: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 130px;\n    width: 200px;\n    height: 40px;\n    background: crimson;\n  }\n</style>\n",
                solution: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 130px;\n    width: 200px;\n    height: 40px;\n    background: crimson;\n  }\n  .a { transform: rotate(45deg); }\n  .b { transform: rotate(-45deg); }\n</style>\n",
                hints: &[tr(
                    "Ajoute une règle pour `.a` et une autre pour `.b`.",
                    "Add a rule for `.a` and another for `.b`.",
                )],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 12
    Lesson {
        id: "shadows",
        part: Part::Shapes,
        title: tr("Les ombres qui copient", "Shadows that copy"),
        body: &[
            p(
                "`box-shadow` dessine une ombre : décalage vers la droite, décalage vers le bas, flou, couleur.",
                "`box-shadow` draws a shadow: shift to the right, shift to the bottom, blur, colour.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 120px;\n    height: 120px;\n    margin: 50px;\n    background: gold;\n    box-shadow: 15px 15px 20px gray;\n  }\n</style>",
            ),
            p(
                "Sans flou, l'ombre est une **copie** exacte de la forme. Et on peut en mettre plusieurs, séparées par des virgules : un seul élément dessine alors toute une rangée !",
                "Without blur, the shadow is an exact **copy** of the shape. And you can have several, separated by commas: a single element then draws a whole row!",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 80px;\n    height: 80px;\n    margin: 30px;\n    border-radius: 50%;\n    background: red;\n    box-shadow:\n      100px 0 orange,\n      200px 0 green;\n  }\n</style>",
            ),
            p(
                "Un quatrième nombre agrandit l'ombre de tous les côtés. `0 0 0 20px` dessine donc un anneau de 20 pixels autour de la forme.",
                "A fourth number grows the shadow on all sides. So `0 0 0 20px` draws a ring of 20 pixels around the shape.",
            ),
            tip(
                "La première ombre de la liste est au-dessus des autres. Pour des anneaux, commence par le plus petit.",
                "The first shadow of the list is on top of the others. For rings, start with the smallest.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "dots",
                title: tr("Trois points", "Three dots"),
                goal: tr(
                    "Avec une seule `div`, dessine trois cercles de 60 pixels : `tomato`, `gold` et `teal`. Ils sont décalés de 100 pixels l'un par rapport à l'autre.",
                    "With a single `div`, draw three circles of 60 pixels: `tomato`, `gold` and `teal`. Each is shifted by 100 pixels from the one before.",
                ),
                starter: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 70px;\n    top: 120px;\n    width: 60px;\n    height: 60px;\n    border-radius: 50%;\n    background: tomato;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 70px;\n    top: 120px;\n    width: 60px;\n    height: 60px;\n    border-radius: 50%;\n    background: tomato;\n    box-shadow: 100px 0 gold, 200px 0 teal;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "La première ombre est `100px 0 gold`.",
                        "The first shadow is `100px 0 gold`.",
                    ),
                    tr(
                        "Ajoute une virgule, puis la deuxième ombre, décalée de 200 pixels.",
                        "Add a comma, then the second shadow, shifted by 200 pixels.",
                    ),
                ],
                checks: &[SAME, Check::Uses("box-shadow"), Check::Clean],
            },
            Exercise {
                id: "rings",
                title: tr("Les anneaux", "The rings"),
                goal: tr(
                    "Autour du disque `navy` de 80 pixels, ajoute un anneau `skyblue` de 30 pixels, puis un anneau `navy` de 30 pixels.",
                    "Around the `navy` disc of 80 pixels, add a `skyblue` ring of 30 pixels, then a `navy` ring of 30 pixels.",
                ),
                starter: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 160px;\n    top: 110px;\n    width: 80px;\n    height: 80px;\n    border-radius: 50%;\n    background: navy;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 160px;\n    top: 110px;\n    width: 80px;\n    height: 80px;\n    border-radius: 50%;\n    background: navy;\n    box-shadow: 0 0 0 30px skyblue, 0 0 0 60px navy;\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Le premier anneau : `0 0 0 30px skyblue`.",
                        "The first ring: `0 0 0 30px skyblue`.",
                    ),
                    tr(
                        "Le deuxième anneau part aussi du disque : 30 + 30 = 60 pixels.",
                        "The second ring also starts from the disc: 30 + 30 = 60 pixels.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 13
    Lesson {
        id: "gradients",
        part: Part::Shapes,
        title: tr("Les dégradés", "Gradients"),
        body: &[
            p(
                "`linear-gradient` passe doucement d'une couleur à l'autre. On le met dans `background`, et on peut donner un angle en premier.",
                "`linear-gradient` goes smoothly from one colour to another. It goes in `background`, and you can give an angle first.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    height: 200px;\n    background: linear-gradient(90deg, tomato, gold);\n  }\n</style>",
            ),
            p(
                "Le secret des battles : si une couleur s'arrête là où l'autre commence, le passage est **net**. Ici le rouge s'arrête à 50 % et le bleu commence à 50 % : deux bandes avec un seul élément.",
                "The secret of the battles: if one colour stops where the next one starts, the change is **sharp**. Here red stops at 50% and blue starts at 50%: two bands with a single element.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    height: 200px;\n    background: linear-gradient(90deg, red 50%, blue 50%);\n  }\n</style>",
            ),
            p(
                "`radial-gradient` part du centre et dessine des cercles. `conic-gradient` tourne comme l'aiguille d'une montre et dessine des parts de tarte.",
                "`radial-gradient` starts from the centre and draws circles. `conic-gradient` turns like the hand of a clock and draws slices of pie.",
            ),
            Block::Code(
                "<div class=\"a\"></div>\n<div class=\"b\"></div>\n\n<style>\n  div {\n    width: 130px;\n    height: 130px;\n    margin-bottom: 15px;\n  }\n  .a {\n    background: radial-gradient(circle, gold 40px, navy 40px);\n  }\n  .b {\n    border-radius: 50%;\n    background: conic-gradient(tomato 25%, seagreen 25%);\n  }\n</style>",
            ),
            tip(
                "`0` est un raccourci : une position plus petite que la précédente est ramenée à celle-ci. `red 50%, blue 0` donne donc la même chose que `red 50%, blue 50%`.",
                "`0` is a shortcut: a position smaller than the one before is moved up to it. So `red 50%, blue 0` gives the same as `red 50%, blue 50%`.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "horizon",
                title: tr("L'horizon", "The horizon"),
                goal: tr(
                    "Sans ajouter d'élément, peins la page : `skyblue` sur les 200 premiers pixels, `seagreen` en dessous, avec une limite nette.",
                    "Without adding an element, paint the page: `skyblue` for the first 200 pixels, `seagreen` below, with a sharp edge.",
                ),
                starter: "<style>\n  body {\n    margin: 0;\n    height: 300px;\n    background: linear-gradient(skyblue, seagreen);\n  }\n</style>\n",
                solution: "<style>\n  body {\n    margin: 0;\n    height: 300px;\n    background: linear-gradient(skyblue 200px, seagreen 200px);\n  }\n</style>\n",
                hints: &[tr(
                    "Écris la position après chaque couleur, comme dans l'exemple, mais en pixels.",
                    "Write the position after each colour, as in the example, but in pixels.",
                )],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "pie",
                title: tr("La tarte", "The pie"),
                goal: tr(
                    "Un disque de 200 pixels dont le premier quart (en haut à droite) est `white` et le reste `chocolate`. Le fond de la page est `wheat`.",
                    "A disc of 200 pixels whose first quarter (top right) is `white` and the rest `chocolate`. The background of the page is `wheat`.",
                ),
                starter: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n    background: wheat;\n  }\n  div {\n    width: 200px;\n    height: 200px;\n    background: chocolate;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  body {\n    margin: 50px 100px;\n    background: wheat;\n  }\n  div {\n    width: 200px;\n    height: 200px;\n    border-radius: 50%;\n    background: conic-gradient(white 25%, chocolate 25%);\n  }\n</style>\n",
                hints: &[
                    tr(
                        "`conic-gradient` commence en haut et tourne vers la droite. Un quart, c'est 25 %.",
                        "`conic-gradient` starts at the top and turns to the right. A quarter is 25%.",
                    ),
                    tr(
                        "N'oublie pas d'arrondir la `div`.",
                        "Do not forget to round the `div`.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 14
    Lesson {
        id: "triangles",
        part: Part::Shapes,
        title: tr("Triangles et découpages", "Triangles and cut-outs"),
        body: &[
            p(
                "`clip-path` découpe un élément comme avec des ciseaux. `polygon(…)` reçoit la liste des coins : pour chacun, la position depuis la gauche puis depuis le haut.",
                "`clip-path` cuts an element as if with scissors. `polygon(…)` takes the list of corners: for each, the position from the left and then from the top.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 200px;\n    height: 200px;\n    background: purple;\n    clip-path: polygon(50% 0, 100% 100%, 0 100%);\n  }\n</style>",
            ),
            p(
                "Lis les trois coins : en haut au milieu, en bas à droite, en bas à gauche. Ajoute des coins pour une flèche ou une étoile. `circle(80px)` découpe un cercle.",
                "Read the three corners: top middle, bottom right, bottom left. Add corners for an arrow or a star. `circle(80px)` cuts out a circle.",
            ),
            p(
                "L'ancienne méthode marche encore : une boîte vide n'a que ses bordures, et elles se rejoignent en biais. Rends-en trois transparentes, il reste un triangle.",
                "The old way still works: an empty box has only its borders, and they meet at a slant. Make three of them transparent, and a triangle is left.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    width: 0;\n    height: 0;\n    border: 80px solid;\n    border-color: tomato gold teal navy;\n  }\n</style>",
            ),
            tip(
                "Dans l'exemple, remplace des couleurs par `transparent`, une par une.",
                "In the example, replace colours with `transparent`, one by one.",
            ),
        ],
        exercises: &[
            Exercise {
                id: "mountain",
                title: tr("La montagne", "The mountain"),
                goal: tr(
                    "Une montagne `slategray` : un triangle de 300 pixels de large et 200 de haut, posé sur le bas de la page, pointe au milieu.",
                    "A `slategray` mountain: a triangle 300 pixels wide and 200 high, standing on the bottom of the page, with its tip in the middle.",
                ),
                starter: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 50px;\n    bottom: 0;\n    width: 300px;\n    height: 200px;\n    background: slategray;\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 50px;\n    bottom: 0;\n    width: 300px;\n    height: 200px;\n    background: slategray;\n    clip-path: polygon(50% 0, 100% 100%, 0 100%);\n  }\n</style>\n",
                hints: &[tr(
                    "C'est le triangle du premier exemple.",
                    "It is the triangle of the first example.",
                )],
                checks: &[SAME, Check::Clean],
            },
            Exercise {
                id: "arrow",
                title: tr("La flèche", "The arrow"),
                goal: tr(
                    "Une flèche `tomato` pointée vers la droite, avec cinq coins : un rectangle de 200 pixels sur 100 dont le côté droit est une pointe qui commence à 70 % de la largeur.",
                    "A `tomato` arrow pointing right, with five corners: a rectangle of 200 by 100 pixels whose right side is a tip that starts at 70% of the width.",
                ),
                starter: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 100px;\n    width: 200px;\n    height: 100px;\n    background: tomato;\n    clip-path: polygon(0 0, 100% 50%, 0 100%);\n  }\n</style>\n",
                solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 100px;\n    width: 200px;\n    height: 100px;\n    background: tomato;\n    clip-path: polygon(0 0, 70% 0, 100% 50%, 70% 100%, 0 100%);\n  }\n</style>\n",
                hints: &[
                    tr(
                        "Il manque deux coins : `70% 0` et `70% 100%`.",
                        "Two corners are missing: `70% 0` and `70% 100%`.",
                    ),
                    tr(
                        "Fais le tour dans l'ordre : haut gauche, `70% 0`, la pointe, `70% 100%`, bas gauche.",
                        "Go around in order: top left, `70% 0`, the tip, `70% 100%`, bottom left.",
                    ),
                ],
                checks: &[SAME, Check::Clean],
            },
        ],
    },
    // ------------------------------------------------------------------ 15
    Lesson {
        id: "pseudo",
        part: Part::Shapes,
        title: tr("Deux éléments gratuits", "Two free elements"),
        body: &[
            p(
                "Chaque élément peut en créer deux autres, sans toucher au HTML : `::before` (avant son contenu) et `::after` (après). Ils n'existent que s'ils ont la propriété `content`, même vide.",
                "Each element can create two more, without touching the HTML: `::before` (before its content) and `::after` (after it). They exist only if they have the `content` property, even empty.",
            ),
            Block::Code(
                "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 80px;\n    width: 200px;\n    height: 150px;\n    background: sienna;\n  }\n  div::before {\n    content: \"\";\n    position: absolute;\n    left: 75px;\n    top: 50px;\n    width: 50px;\n    height: 100px;\n    background: black;\n  }\n</style>",
            ),
            p(
                "Une `div` et ses deux pseudo-éléments : trois formes. Un visage, une maison, un cœur… Comme ils sont **dans** l'élément, ils bougent et tournent avec lui.",
                "A `div` and its two pseudo-elements: three shapes. A face, a house, a heart… Since they are **inside** the element, they move and turn with it.",
            ),
            tip(
                "Rien ne s'affiche ? Neuf fois sur dix, il manque `content: \"\";`.",
                "Nothing shows up? Nine times out of ten, `content: \"\";` is missing.",
            ),
        ],
        exercises: &[Exercise {
            id: "eyes",
            title: tr("Le robot", "The robot"),
            goal: tr(
                "Ajoute au robot ses deux yeux `gold`, avec `::before` et `::after` : des carrés de 40 pixels, à 40 pixels du haut de la tête, l'un à 30 pixels du bord gauche et l'autre à 30 pixels du bord droit.",
                "Give the robot its two `gold` eyes, with `::before` and `::after`: squares of 40 pixels, 40 pixels from the top of the head, one 30 pixels from the left edge and the other 30 pixels from the right edge.",
            ),
            starter: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 50px;\n    width: 200px;\n    height: 200px;\n    background: slategray;\n  }\n</style>\n",
            solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 100px;\n    top: 50px;\n    width: 200px;\n    height: 200px;\n    background: slategray;\n  }\n  div::before,\n  div::after {\n    content: \"\";\n    position: absolute;\n    top: 40px;\n    width: 40px;\n    height: 40px;\n    background: gold;\n  }\n  div::before { left: 30px; }\n  div::after { right: 30px; }\n</style>\n",
            hints: &[
                tr(
                    "Écris d'abord ce que les deux yeux ont en commun : `div::before, div::after { … }`.",
                    "First write what both eyes have in common: `div::before, div::after { … }`.",
                ),
                tr(
                    "N'oublie pas `content: \"\";` et `position: absolute;`.",
                    "Do not forget `content: \"\";` and `position: absolute;`.",
                ),
                tr(
                    "Puis `div::before { left: 30px; }` et `div::after { right: 30px; }`.",
                    "Then `div::before { left: 30px; }` and `div::after { right: 30px; }`.",
                ),
            ],
            checks: &[SAME, Check::Uses("content"), Check::Clean],
        }],
    },
    // ------------------------------------------------------------------ 16
    Lesson {
        id: "short",
        part: Part::Shapes,
        title: tr("Faire court", "Keeping it short"),
        body: &[
            p(
                "Dans une battle, la troisième étoile récompense un code court. Les espaces et les retours à la ligne ne comptent pas : garde un code bien rangé !",
                "In a battle, the third star rewards short code. Spaces and line breaks do not count: keep your code tidy!",
            ),
            p(
                "D'abord, réussis le dessin. Ensuite seulement, cherche ce qui peut disparaître. Moins d'éléments : une bordure, une ombre ou un dégradé remplace souvent une `div`.",
                "First, get the drawing right. Only then, look for what can go. Fewer elements: a border, a shadow or a gradient often replaces a `div`.",
            ),
            Block::Code(
                "<p></p>\n\n<style>\n  body { background: #222; }\n  p {\n    width: 80px;\n    height: 80px;\n    margin: 110px 82px;\n    background: tomato;\n    box-shadow: 140px 0 gold;\n  }\n</style>",
            ),
            p(
                "Des noms courts : `<p>` ou `<i>` au lieu de `<div>`, `red` au lieu de `#ff0000`, `#fc0` au lieu de `#ffcc00`. Et des raccourcis : `margin: 110px 82px` remplace quatre lignes.",
                "Short names: `<p>` or `<i>` instead of `<div>`, `red` instead of `#ff0000`, `#fc0` instead of `#ffcc00`. And shorthands: `margin: 110px 82px` replaces four lines.",
            ),
            p(
                "Une règle commune : si deux formes ont la même taille, écris `.a, .b { … }` ou `* { … }` une seule fois.",
                "One rule for all: if two shapes have the same size, write `.a, .b { … }` or `* { … }` only once.",
            ),
            tip(
                "Un code très court est amusant à écrire, mais difficile à relire. Pour un vrai site, on préfère un code clair.",
                "Very short code is fun to write, but hard to read. For a real site, clear code is better.",
            ),
        ],
        exercises: &[Exercise {
            id: "one-element",
            title: tr("Un seul élément", "A single element"),
            goal: tr(
                "Ce dessin utilise trois `div`. Refais exactement le même avec une seule `div` et `box-shadow`.",
                "This drawing uses three `div`s. Make exactly the same one with a single `div` and `box-shadow`.",
            ),
            starter: "<div class=\"a\"></div>\n<div class=\"b\"></div>\n<div class=\"c\"></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 150px;\n    width: 100px;\n    height: 60px;\n  }\n  .a { top: 30px; background: tomato; }\n  .b { top: 120px; background: gold; }\n  .c { top: 210px; background: teal; }\n</style>\n",
            solution: "<div></div>\n\n<style>\n  div {\n    position: absolute;\n    left: 150px;\n    top: 30px;\n    width: 100px;\n    height: 60px;\n    background: tomato;\n    box-shadow: 0 90px gold, 0 180px teal;\n  }\n</style>\n",
            hints: &[
                tr(
                    "Garde la première `div`. Les deux autres sont ses ombres.",
                    "Keep the first `div`. The two others are its shadows.",
                ),
                tr(
                    "De 30 à 120 pixels, le décalage vers le bas est de 90 pixels.",
                    "From 30 to 120 pixels, the shift to the bottom is 90 pixels.",
                ),
            ],
            checks: &[
                SAME,
                Check::Uses("box-shadow"),
                Check::Has("body > div:only-child", 1),
                Check::Clean,
            ],
        }],
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check, render};

    #[test]
    fn ids_are_unique_and_found() {
        let mut ids: Vec<&str> = LESSONS
            .iter()
            .flat_map(|l| l.exercises)
            .map(|e| e.id)
            .collect();
        assert_eq!(ids.len(), exercise_count());
        assert!(
            ids.iter()
                .all(|i| exercise(i).is_some_and(|(_, e)| e.id == *i))
        );
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), exercise_count());
        for (i, l) in LESSONS.iter().enumerate() {
            assert_eq!(lesson(l.id).map(|(i, _)| i), Some(i));
        }
    }

    #[test]
    fn every_solution_passes_and_every_starter_fails() {
        for e in LESSONS.iter().flat_map(|l| l.exercises) {
            let r = check::exercise(e, e.solution);
            assert!(r.passed, "{}: {r:?}", e.id);
            assert!(!check::exercise(e, e.starter).passed, "{}", e.id);
            let left = render::read(e.solution).problems(e.solution, e.has_drawing());
            assert!(left.is_empty(), "{}: {left:?}", e.id);
        }
    }

    #[test]
    fn examples_have_no_mistake() {
        for l in LESSONS {
            for b in l.body {
                if let Block::Code(c) = b {
                    let found = render::read(c).problems(c, false);
                    assert!(found.is_empty(), "{}: {found:?}\n{c}", l.id);
                }
            }
        }
    }

    #[test]
    fn every_text_is_translated() {
        let texts = LESSONS.iter().flat_map(|l| {
            let body = l.body.iter().filter_map(|b| match b {
                Block::P(t) | Block::Tip(t) => Some(*t),
                Block::Code(_) => None,
            });
            let ex = l
                .exercises
                .iter()
                .flat_map(|e| [e.title, e.goal].into_iter().chain(e.hints.iter().copied()));
            body.chain(ex).chain([l.title])
        });
        for t in texts {
            assert!(
                !t.fr.is_empty() && !t.en.is_empty() && t.fr != t.en,
                "{t:?}"
            );
            for s in [t.fr, t.en] {
                assert_eq!(s.matches('`').count() % 2, 0, "{s}");
                assert_eq!(s.matches("**").count() % 2, 0, "{s}");
            }
        }
    }
}
