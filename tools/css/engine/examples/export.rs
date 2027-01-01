//! Writes the drawings of the engine next to a page showing the same code in a real
//! browser, to compare the two: see "Checking the drawings" in docs/src/tools/css.md.
//!
//! `cargo run -p jt-css-engine --example export -- <folder>`

use jt_css_engine::battles::BATTLES;
use jt_css_engine::course::LESSONS;
use jt_css_engine::render;
use std::fmt::Write as _;
use std::path::PathBuf;

/// Code that uses many features, besides the battles and the exercises.
const EXTRA: &[&str] = &[
    "<div><p></p><p></p><p></p></div><style>div{display:flex;gap:10px;justify-content:space-between;padding:20px;background:#ccc}p{width:50px;height:50px;background:navy}p:nth-child(2){flex:1;align-self:center}</style>",
    "<div><p></p><p></p><p></p><p></p></div><style>div{display:grid;grid-template-columns:1fr 2fr;gap:8px;background:#ddd}p{margin:0;height:40px;background:teal}p:last-child{grid-column:1/3;background:red}</style>",
    "<div><p></p></div><style>div{width:200px;height:200px;border:10px solid;border-color:red green blue gold;border-radius:40px/80px}p{margin:30px;height:50%;background:plum;transform:skew(20deg) scale(.8)}</style>",
    "<div></div><style>div{width:150px;height:150px;margin:50px;background:tomato;border-radius:30px;box-shadow:20px 20px 30px 5px #0008,inset 0 0 40px #000}</style>",
    "<div></div><style>div{width:300px;height:200px;background:radial-gradient(ellipse closest-side at 30% 40%,gold,tomato 60%,navy)}</style>",
    "<div></div><style>div{width:300px;height:200px;background:linear-gradient(to top right,red,yellow 30%,blue)}</style>",
    "<div></div><style>div{width:200px;height:200px;border-radius:50%;background:conic-gradient(from 45deg at 40% 60%,red,lime,blue,red)}</style>",
    "<div></div><style>div{width:300px;height:200px;background:repeating-linear-gradient(45deg,#000 0 10px,#fc0 0 20px)}</style>",
    "<div><i></i></div><style>div{width:200px;height:100px;overflow:hidden;border-radius:50px;border:5px solid #333;background:#eee}i{display:block;width:120px;height:200px;background:crimson;transform:rotate(30deg)}</style>",
    "<div></div><style>div{width:200px;height:100px;background:teal;outline:8px solid orange;outline-offset:6px;margin:30px;opacity:.6}</style>",
    "<a></a><b></b><style>a,b{display:inline-block;width:80px;height:80px;background:navy}b{background:red}body{display:flex;flex-direction:column;align-items:flex-end}</style>",
    "<div><p></p></div><style>div{margin:20px;background:#eee;border:1px solid #000}p{margin:20px 10%;height:30px;background:navy}</style>",
    "<div></div><div></div><style>div{height:50px;margin:30px 0;background:navy}div+div{margin-top:10px;background:red;width:calc(50% + 30px)}</style>",
    "<div><p></p></div><style>div{width:200px;height:150px;background:#ccc;padding:10px 20px}p{position:absolute;right:20px;bottom:10%;width:25%;height:25%;background:purple}</style>",
    "<div></div><style>body{background:linear-gradient(90deg,red,blue)}div{height:100px}</style>",
    "<div></div><style>div{width:200px;height:200px;background:orange;clip-path:ellipse(40% 25% at 60% 50%)}</style>",
    "<div></div><style>div{width:200px;height:200px;background:orange;clip-path:inset(10px 20% 30px round 25px)}</style>",
    "<div></div><style>div{width:201px;height:101px;margin:auto;background:#123;translate:10.5px 5px;rotate:10deg}</style>",
];

fn main() -> std::io::Result<()> {
    let folder = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "export".into()));
    std::fs::create_dir_all(&folder)?;
    let drawn = LESSONS
        .iter()
        .flat_map(|l| l.exercises)
        .filter(|e| e.has_drawing())
        .map(|e| (e.id, e.solution));
    let all: Vec<(&str, &str)> = BATTLES
        .iter()
        .map(|b| (b.id, b.model))
        .chain(drawn)
        .chain(EXTRA.iter().map(|s| ("extra", *s)))
        .collect();
    let columns = 6;
    let rows = all.len().div_ceil(columns);
    let (width, height) = (columns * 400, rows * 300);
    let mut sheet = vec![0u8; width * height * 3];
    let mut html = String::from(
        "<!doctype html><style>*{margin:0}body{line-height:0;width:2400px}iframe{width:400px;height:300px;border:0;background:#fff}</style>",
    );
    let mut names = String::new();
    for (i, (name, code)) in all.iter().enumerate() {
        let picture = render::read(code).draw().unwrap_or_default();
        for (p, c) in picture.iter().enumerate() {
            let x = (i % columns) * 400 + p % 400;
            let y = (i / columns) * 300 + p / 400;
            sheet[(y * width + x) * 3..][..3].copy_from_slice(c);
        }
        let code = code.replace('&', "&amp;").replace('"', "&quot;");
        // Writing to a string cannot fail.
        let _ = write!(html, "<iframe srcdoc=\"<!doctype html>{code}\"></iframe>");
        let _ = writeln!(names, "{name}");
    }
    let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
    ppm.extend(sheet);
    std::fs::write(folder.join("engine.ppm"), ppm)?;
    std::fs::write(folder.join("browser.html"), html)?;
    std::fs::write(folder.join("names.txt"), names)?;
    println!("{} drawings, {width} x {height}", all.len());
    Ok(())
}
