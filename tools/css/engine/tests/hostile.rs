//! Code written to block or crash the server. Every page must be dealt with quickly, drawn
//! or refused: on the server, this work is done for anyone who has an account.

use jt_css_engine::battles::BATTLES;
use jt_css_engine::check;
use jt_css_engine::render::MAX_CODE;
use std::time::{Duration, Instant};

/// Far more than needed, for slow test machines.
const LIMIT: Duration = Duration::from_secs(5);

/// Repeats `piece` up to the largest size accepted, between `start` and `end`.
fn fill(start: &str, piece: &str, end: &str) -> String {
    let room = MAX_CODE - start.len() - end.len();
    format!("{start}{}{end}", piece.repeat(room / piece.len()))
}

#[test]
fn nasty_pages_are_dealt_with_quickly() {
    let many = "<p>".repeat(400);
    let rules = |start: &str, piece: &str, end: &str| {
        fill(
            &format!("{many}<style>{start}"),
            piece,
            &format!("{end}</style>"),
        )
    };
    let long_variable = format!("*{{--a:{};", "1px ".repeat(390));
    let pages = [
        ("parentheses", rules("p{width:", "(", "}")),
        ("calc", rules("p{width:", "calc(", "}")),
        ("functions", rules("p{background:", "a(", "}")),
        ("not", rules("", ":not(", "{top:0}")),
        ("brackets", rules("", "[", "{top:0}")),
        ("braces", rules("", "{", "")),
        ("media", rules("", "@media x{", "")),
        ("descendants", rules("", "p ", "{top:0}")),
        ("siblings", rules("p", "~p", "{top:0}")),
        ("next siblings", rules("p", "+p", "{top:0}")),
        ("selector list", rules("p", ",p~p", "{top:0}")),
        ("only children", rules("p", ",p:only-child", "{top:0}")),
        ("nth children", rules("p", ",p:nth-child(3)", "{top:0}")),
        ("small rules", rules("", "*{top:0}", "")),
        ("nth-child", rules("", "p:nth-child(2n+1)", "{top:0}")),
        ("declarations", rules("*{", "top:0;", "}")),
        ("variables", rules(&long_variable, "top:var(--a);", "}")),
        ("variable names", rules("*{", "--a:0;--b:var(--a);", "}")),
        ("shadows", rules("*{height:9px;box-shadow:0 0 99px red", ",0 0 99px 99px red", "}")),
        ("gradient", rules("*{height:99px;background:linear-gradient(red", ",red", ")}")),
        ("gradients", rules("*{height:99px;background:red", ",linear-gradient(red,red)", "}")),
        ("polygon", rules("*{height:99px;clip-path:polygon(0 0", ",9px 9px", ")}")),
        ("transforms", rules("*{height:99px;opacity:.9;transform:", "scale(9)", "}")),
        ("grid", rules("*{display:grid;grid-template-columns:", "repeat(99,1px)", "}")),
        ("nested flex", fill("<style>*{display:flex;flex-wrap:wrap;flex:1;padding:1%}</style>", "<div>", "")),
        ("nested grid", fill("<style>*{display:grid;grid-template-columns:auto 1fr}</style>", "<div><p>", "")),
        ("opacity", fill("<style>*{opacity:.9;height:300px;position:absolute;width:400px;background:red}</style>", "<p>", "")),
        ("clips", fill("<style>*{overflow:hidden;border-radius:9px;height:300px;background:red;box-shadow:0 0 99px}</style>", "<p>", "")),
        ("huge", "<p style='width:1e30px;height:1e30px;margin:-1e30px;border:1e30px solid red;transform:scale(1e30)'>".into()),
        ("not a number", "<p style='width:calc(1px/0);height:calc(1e38px*1e38);transform:matrix(1e38,1e38,1e38,1e38,0,0);aspect-ratio:0/0'>".into()),
        ("attributes", fill("<p ", "a=b ", ">")),
        ("classes", rules("", ".a", "{top:0}")),
        ("comments", fill("", "<!--", "")),
        ("quotes", rules("*{content:", "'\"", "}")),
        ("accents", fill("<style>", "é", "")),
    ];
    let slow: Vec<_> = pages
        .iter()
        .filter_map(|(name, page)| {
            assert!(page.len() <= MAX_CODE, "{name}");
            let start = Instant::now();
            check::battle(&BATTLES[0], page);
            jt_css_engine::render::read(page).problems(page, true);
            let time = start.elapsed();
            println!("{name}: {} ms", time.as_millis());
            (time > LIMIT).then_some((name, time))
        })
        .collect();
    assert!(slow.is_empty(), "{slow:?}");
}
