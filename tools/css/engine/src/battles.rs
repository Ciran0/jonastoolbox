//! The battles: drawings to copy with as little code as possible.

use crate::check::count_chars;
use crate::course::Tr;

/// A drawing to copy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Battle {
    /// Stored with each result. Never change it.
    pub id: &'static str,
    /// Its name.
    pub title: Tr,
    /// Difficulty, from 1 to 3.
    pub level: u8,
    /// The colours used, to copy.
    pub colors: &'static [&'static str],
    /// The code that draws the model.
    pub model: &'static str,
    /// Which technique to try.
    pub hint: Tr,
}

impl Battle {
    /// Most characters for the third star: a quarter more than the model's code.
    pub fn par(&self) -> u32 {
        (count_chars(self.model) * 5 / 4).next_multiple_of(5)
    }
}

/// A battle and its position.
pub fn battle(id: &str) -> Option<(usize, &'static Battle)> {
    BATTLES.iter().enumerate().find(|(_, b)| b.id == id)
}

/// The code a battle starts with.
pub const STARTER: &str = "<div></div>\n\n<style>\n  body {\n    margin: 0;\n    background: white;\n  }\n  div {\n    width: 100px;\n    height: 100px;\n    background: tomato;\n  }\n</style>\n";

const fn tr(fr: &'static str, en: &'static str) -> Tr {
    Tr { fr, en }
}

/// All the battles, from the easiest.
pub static BATTLES: &[Battle] = &[
    Battle {
        id: "corner",
        title: tr("Dans le coin", "In the corner"),
        level: 1,
        colors: &["#2b2d42", "#ef476f"],
        model: "<div></div><style>body{margin:0;background:#2b2d42}div{width:200px;height:150px;background:#ef476f}</style>",
        hint: tr(
            "La page mesure 400 × 300 pixels. Le rectangle en occupe exactement la moitié dans chaque sens, et `margin: 0` enlève l'espace autour de la page.",
            "The page is 400 × 300 pixels. The rectangle takes exactly half of it each way, and `margin: 0` removes the space around the page.",
        ),
    },
    Battle {
        id: "belgium",
        title: tr("Noir, jaune, rouge", "Black, yellow, red"),
        level: 1,
        colors: &["#2d2926", "#ffcd00", "#c8102e"],
        model: "<div></div><style>body{margin:0;background:#2d2926}div{margin-left:100px;width:200px;height:300px;background:#ffcd00;border-right:100px solid #c8102e}</style>",
        hint: tr(
            "Trois `div` côte à côte avec `display: flex` marchent bien. Plus court : une seule `div` avec une bordure à droite. Attention, la bande jaune est plus large.",
            "Three `div`s side by side with `display: flex` work well. Shorter: a single `div` with a border on its right. Careful, the yellow band is wider.",
        ),
    },
    Battle {
        id: "sun",
        title: tr("Plein soleil", "Full sun"),
        level: 1,
        colors: &["#4cc9f0", "#ffd166"],
        model: "<div></div><style>body{background:#4cc9f0}div{width:180px;height:180px;margin:60px 102px;border-radius:50%;background:#ffd166}</style>",
        hint: tr(
            "`border-radius: 50%` transforme un carré en cercle. Le disque mesure 180 pixels et il est au centre.",
            "`border-radius: 50%` turns a square into a circle. The disc is 180 pixels wide, in the centre.",
        ),
    },
    Battle {
        id: "frame",
        title: tr("Le cadre", "The frame"),
        level: 1,
        colors: &["#f1faee", "#1d3557", "#e63946"],
        model: "<div></div><style>body{background:#f1faee}div{width:160px;height:60px;margin:80px 72px;border:40px solid #1d3557;background:#e63946}</style>",
        hint: tr(
            "Une `div` avec une grosse bordure. La bordure s'ajoute à la largeur : 160 pixels de rouge, plus 40 de chaque côté.",
            "One `div` with a thick border. The border adds to the width: 160 pixels of red, plus 40 on each side.",
        ),
    },
    Battle {
        id: "steps",
        title: tr("L'escalier", "The stairs"),
        level: 1,
        colors: &["#264653", "#2a9d8f", "#e9c46a", "#e76f51"],
        model: "<p></p><style>body{margin:0;background:#264653}p{position:absolute;margin:0;left:50px;top:0;width:100px;height:100px;background:#2a9d8f;box-shadow:100px 100px #e9c46a,200px 200px #e76f51}</style>",
        hint: tr(
            "`position: absolute` avec `top` et `left` pour chaque carré. Ou un seul carré, et `box-shadow` pour les copies.",
            "`position: absolute` with `top` and `left` for each square. Or a single square, and `box-shadow` for the copies.",
        ),
    },
    Battle {
        id: "traffic-light",
        title: tr("Au feu !", "Traffic light"),
        level: 1,
        colors: &["#a8dadc", "#22223b", "#d90429", "#ffb703", "#38b000"],
        model: "<div><i></i></div><style>body{margin:0;background:#a8dadc}div{position:absolute;left:150px;top:20px;width:100px;height:260px;border-radius:20px;background:#22223b}i{position:absolute;left:20px;top:20px;width:60px;height:60px;border-radius:50%;background:#d90429;box-shadow:0 80px #ffb703,0 160px #38b000}</style>",
        hint: tr(
            "Une boîte aux coins arrondis, et trois cercles de 60 pixels espacés de 20 pixels.",
            "A box with round corners, and three circles of 60 pixels with gaps of 20 pixels.",
        ),
    },
    Battle {
        id: "diamond",
        title: tr("Le diamant", "The diamond"),
        level: 2,
        colors: &["#3d348b", "#f7b801", "#f35b04"],
        model: "<div></div><style>body{background:#3d348b}div{width:60px;height:60px;margin:90px 132px;border:30px solid #f7b801;background:#f35b04;transform:rotate(45deg)}</style>",
        hint: tr(
            "Un carré tourné : `transform: rotate(45deg)`. Le petit carré orange est au milieu du grand.",
            "A turned square: `transform: rotate(45deg)`. The small orange square is in the middle of the large one.",
        ),
    },
    Battle {
        id: "moon",
        title: tr("Croissant de lune", "Crescent moon"),
        level: 2,
        colors: &["#0b132b", "#fdf0d5"],
        model: "<div></div><style>body{background:#0b132b}div{width:160px;height:160px;margin:70px 72px;border-radius:50%;box-shadow:50px 0 #fdf0d5}</style>",
        hint: tr(
            "Un cercle clair, recouvert en partie par un cercle de la couleur du ciel. Ou seulement l'ombre d'un cercle invisible…",
            "A light circle, partly covered by a circle in the colour of the sky. Or only the shadow of an invisible circle…",
        ),
    },
    Battle {
        id: "target",
        title: tr("Dans le mille", "Bullseye"),
        level: 2,
        colors: &["#ffe8d6", "#bc4749", "#f2e8cf", "#386641"],
        model: "<div></div><style>body{background:#ffe8d6}div{width:60px;height:60px;margin:120px 162px;border-radius:50%;background:#386641;box-shadow:0 0 0 30px #f2e8cf,0 0 0 60px #bc4749,0 0 0 90px #f2e8cf}</style>",
        hint: tr(
            "Le quatrième nombre de `box-shadow` agrandit l'ombre : `0 0 0 30px` dessine un anneau de 30 pixels.",
            "The fourth number of `box-shadow` grows the shadow: `0 0 0 30px` draws a ring of 30 pixels.",
        ),
    },
    Battle {
        id: "play",
        title: tr("Lecture", "Play"),
        level: 2,
        colors: &["#f8f9fa", "#7209b7", "#ffffff"],
        model: "<div><i></i></div><style>body{background:#f8f9fa}div{width:200px;height:200px;margin:50px 92px;border-radius:50%;background:#7209b7}i{position:absolute;left:170px;top:100px;border:50px solid transparent;border-left:80px solid #fff;border-right:0}</style>",
        hint: tr(
            "Un triangle : une `div` sans largeur ni hauteur, avec des bordures transparentes sauf une. Ou `clip-path: polygon(…)`.",
            "A triangle: a `div` without width or height, with transparent borders except one. Or `clip-path: polygon(…)`.",
        ),
    },
    Battle {
        id: "pill",
        title: tr("La gélule", "The pill"),
        level: 2,
        colors: &["#caf0f8", "#ff006e", "#ffbe0b"],
        model: "<div></div><style>body{background:#caf0f8}div{width:240px;height:100px;margin:100px 72px;border-radius:50px;background:linear-gradient(90deg,#ff006e 50%,#ffbe0b 0);transform:rotate(-30deg)}</style>",
        hint: tr(
            "Un dégradé peut changer de couleur d'un coup : `linear-gradient(90deg, rose 50%, jaune 0)`.",
            "A gradient can change colour at once: `linear-gradient(90deg, pink 50%, yellow 0)`.",
        ),
    },
    Battle {
        id: "heart",
        title: tr("Le cœur", "The heart"),
        level: 2,
        colors: &["#ffe5ec", "#e5383b"],
        model: "<div></div><style>body{background:#ffe5ec}div{width:100px;height:100px;margin:110px 142px;background:#e5383b;transform:rotate(45deg)}div::before,div::after{content:'';position:absolute;width:100px;height:100px;border-radius:50%;background:#e5383b}div::before{left:-50px}div::after{top:-50px}</style>",
        hint: tr(
            "Un carré tourné de 45 degrés et deux cercles de la même taille, décalés de la moitié.",
            "A square turned by 45 degrees and two circles of the same size, moved by half of it.",
        ),
    },
    Battle {
        id: "checkerboard",
        title: tr("Le damier", "The checkerboard"),
        level: 3,
        colors: &["#edede9", "#588157"],
        model: "<style>body{margin:0;height:300px;background:conic-gradient(#588157 25%,#edede9 0 50%,#588157 0 75%,#edede9 0) 0 0/100px 100px}</style>",
        hint: tr(
            "`conic-gradient` tourne comme une horloge : quatre quarts font un petit damier. `background-size` le répète sur toute la page.",
            "`conic-gradient` turns like a clock: four quarters make a small checkerboard. `background-size` repeats it over the page.",
        ),
    },
    Battle {
        id: "house",
        title: tr("La maison", "The house"),
        level: 3,
        colors: &["#8ecae6", "#8ac926", "#fefae0", "#bc6c25", "#283618"],
        model: "<div></div><i></i><b></b><style>body{margin:0;background:linear-gradient(#8ecae6 240px,#8ac926 0) 0 0/100% 300px}div{position:absolute;left:125px;top:130px;width:150px;height:120px;background:#fefae0}i{position:absolute;left:100px;top:50px;width:200px;height:80px;background:#bc6c25;clip-path:polygon(50% 0,100% 100%,0 100%)}b{position:absolute;left:180px;top:180px;width:40px;height:70px;border-radius:20px 20px 0 0;background:#283618}</style>",
        hint: tr(
            "Le ciel et l'herbe : un dégradé net sur `body`. Le toit : `clip-path: polygon(50% 0, 100% 100%, 0 100%)`.",
            "The sky and the grass: a sharp gradient on `body`. The roof: `clip-path: polygon(50% 0, 100% 100%, 0 100%)`.",
        ),
    },
    Battle {
        id: "clock",
        title: tr("Trois heures", "Three o'clock"),
        level: 3,
        colors: &["#ffb4a2", "#6d6875", "#fffcf2"],
        model: "<div></div><i></i><b></b><style>body{margin:0;background:#ffb4a2}div{position:absolute;left:100px;top:50px;width:160px;height:160px;border:20px solid #6d6875;border-radius:50%;background:#fffcf2}i,b{position:absolute;left:195px;top:85px;width:10px;height:70px;background:#6d6875;border-radius:5px}b{top:145px;width:55px;height:10px}</style>",
        hint: tr(
            "Le cadran est un cercle avec une bordure de 20 pixels. Les deux aiguilles, épaisses de 10 pixels, se croisent au centre.",
            "The face is a circle with a border of 20 pixels. The two hands, 10 pixels thick, cross in the centre.",
        ),
    },
    Battle {
        id: "rainbow",
        title: tr("L'arc-en-ciel", "The rainbow"),
        level: 3,
        colors: &["#e0fbfc", "#ff595e", "#ffca3a", "#8ac926", "#1982c4"],
        model: "<div></div><style>body{margin:0;height:220px;overflow:hidden;background:#e0fbfc}div{position:absolute;left:50px;top:70px;width:300px;height:150px;border-radius:150px 150px 0 0;background:radial-gradient(circle at bottom,#e0fbfc 70px,#1982c4 0 90px,#8ac926 0 110px,#ffca3a 0 130px,#ff595e 0)}</style>",
        hint: tr(
            "Un demi-cercle : `border-radius: 150px 150px 0 0`. Les bandes : `radial-gradient(circle at bottom, …)` avec des couleurs nettes tous les 20 pixels.",
            "Half a circle: `border-radius: 150px 150px 0 0`. The bands: `radial-gradient(circle at bottom, …)` with sharp colours every 20 pixels.",
        ),
    },
    Battle {
        id: "ghost",
        title: tr("Le fantôme", "The ghost"),
        level: 3,
        colors: &["#240046", "#e0aaff", "#10002b"],
        model: "<div></div><i></i><style>body{margin:0;background:#240046}div{position:absolute;left:120px;top:50px;width:160px;height:200px;border-radius:80px 80px 0 0;background:radial-gradient(circle at top,#e0aaff 20px,#0000 0) 0 100%/40px 20px,linear-gradient(#e0aaff 180px,#0000 0)}i{position:absolute;left:155px;top:110px;width:30px;height:40px;border-radius:50%;background:#10002b;box-shadow:60px 0 #10002b}</style>",
        hint: tr(
            "Le haut est un demi-cercle. Le bas : quatre demi-cercles de 40 pixels, avec un `radial-gradient` répété ou quatre petites `div`.",
            "The top is half a circle. The bottom: four half circles of 40 pixels, with a repeated `radial-gradient` or four small `div`s.",
        ),
    },
    Battle {
        id: "flower",
        title: tr("La fleur", "The flower"),
        level: 3,
        colors: &["#d8f3dc", "#ff70a6", "#ffd670"],
        model: "<div></div><style>body{margin:0;background:#d8f3dc}div{position:absolute;left:160px;top:110px;width:80px;height:80px;border-radius:50%;background:#ffd670;box-shadow:0 -60px #ff70a6,0 60px #ff70a6,-60px 0 #ff70a6,60px 0 #ff70a6}</style>",
        hint: tr(
            "Quatre pétales ronds de 80 pixels derrière un cœur de la même taille. Un seul élément suffit avec `box-shadow`.",
            "Four round petals of 80 pixels behind a centre of the same size. One element is enough with `box-shadow`.",
        ),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{check, render};

    #[test]
    fn every_model_is_clean_and_wins() {
        for (i, b) in BATTLES.iter().enumerate() {
            let d = render::read(b.model);
            let problems = d.problems(b.model, true);
            assert!(problems.is_empty(), "{}: {problems:?}", b.id);
            let s = check::battle(b, b.model);
            assert_eq!((s.similarity, s.stars), (1.0, 3), "{}", b.id);
            assert!(check::battle(b, STARTER).stars == 0, "{}", b.id);
            assert!(check::battle(b, "").similarity < 0.2, "{}", b.id);
            assert!(BATTLES[..i].iter().all(|o| o.id != b.id));
            assert!(BATTLES[..i].iter().all(|o| o.level <= b.level));
            for c in b.colors {
                let short = format!("#{}{}{}", &c[1..2], &c[3..4], &c[5..6]);
                assert!(
                    b.model.contains(c) || b.model.contains(&short),
                    "{} {c}",
                    b.id
                );
            }
        }
    }

    /// There is no single right answer: other techniques must be worth as much.
    #[test]
    fn other_techniques_are_perfect_too() {
        let others = [
            (
                "belgium",
                "<a></a><b></b><i></i><style>body{margin:0;display:flex}*{height:300px;width:100px;background:#2d2926}b{width:200px;background:#ffcd00}i{background:#c8102e}body{width:400px}</style>",
            ),
            (
                "moon",
                "<a></a><b></b><style>body{background:#0b132b}a,b{position:absolute;left:130px;top:70px;width:160px;height:160px;border-radius:50%;background:#fdf0d5}b{left:80px;background:#0b132b}</style>",
            ),
            (
                "target",
                "<a></a><b></b><i></i><u></u><style>body{background:#ffe8d6}*{position:absolute;border-radius:50%}body{position:static}a{left:80px;top:30px;width:240px;height:240px;background:#f2e8cf}b{left:110px;top:60px;width:180px;height:180px;background:#bc4749}i{left:140px;top:90px;width:120px;height:120px;background:#f2e8cf}u{left:170px;top:120px;width:60px;height:60px;background:#386641}</style>",
            ),
            (
                "play",
                "<a></a><b></b><style>body{background:#f8f9fa}a{position:absolute;left:100px;top:50px;width:200px;height:200px;border-radius:50%;background:#7209b7}b{position:absolute;left:170px;top:100px;width:80px;height:100px;background:#fff;clip-path:polygon(0 0,100% 50%,0 100%)}</style>",
            ),
            (
                "frame",
                "<a><b></b></a><style>body{background:#f1faee}a{position:absolute;left:80px;top:80px;width:240px;height:140px;background:#1d3557}b{position:absolute;inset:40px;background:#e63946}</style>",
            ),
            (
                "rainbow",
                "<a></a><b></b><i></i><u></u><s></s><style>body{background:#e0fbfc}a,b,i,u,s{position:absolute;left:50px;top:70px;width:300px;height:150px;border-radius:150px 150px 0 0;background:#ff595e}b{transform-origin:bottom;transform:scale(.866667);background:#ffca3a}i{transform-origin:bottom;transform:scale(.733333);background:#8ac926}u{transform-origin:bottom;transform:scale(.6);background:#1982c4}s{transform-origin:bottom;transform:scale(.466667);background:#e0fbfc}</style>",
            ),
            (
                "heart",
                "<a></a><b></b><i></i><style>body{background:#ffe5ec}*{background:#e5383b}html{background:#ffe5ec}body{margin:0}a,b,i{position:absolute;width:100px;height:100px}a{left:150px;top:110px;transform:rotate(45deg)}b{left:114.64px;top:74.64px;border-radius:50%}i{left:185.36px;top:74.64px;border-radius:50%}</style>",
            ),
            (
                "checkerboard",
                "<a></a><style>body{margin:0;background:#edede9}a{display:block;height:300px;background:linear-gradient(#588157,#588157) 50px 0/100px 100px,linear-gradient(#588157,#588157) 0 50px/100px 100px;background-size:100px 100px;background:repeating-conic-gradient(#588157 0 25%,#edede9 0 50%) 0 0/100px 100px}</style>",
            ),
            (
                "steps",
                "<a></a><b></b><i></i><style>body{background:#264653}a,b,i{position:absolute;left:50px;top:0;width:100px;height:100px;background:#2a9d8f}b{left:150px;top:100px;background:#e9c46a}i{left:250px;top:200px;background:#e76f51}</style>",
            ),
        ];
        let mut bad = Vec::new();
        for (id, code) in others {
            let (_, b) = battle(id).expect(id);
            let s = check::battle(b, code);
            if s.similarity < check::PERFECT {
                bad.push((id, s));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
}
