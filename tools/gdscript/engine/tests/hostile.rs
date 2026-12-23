//! Hostile programs: whatever a student submits, the engine must answer quickly, without
//! exhausting memory or the stack, because submitted code also runs on the server.
#![allow(missing_docs, clippy::unwrap_used)]

use jt_gdscript_engine::error::ErrorKind;
use jt_gdscript_engine::run_program;
use std::time::{Duration, Instant};

/// Runs a program as the server does (64 MB stack) and returns its error.
fn run(source: String) -> Option<ErrorKind> {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let start = Instant::now();
            let report = run_program(&source);
            let shown: usize = report.output.iter().map(String::len).sum();
            assert!(shown < 20_000_000, "output too large: {shown}");
            // Generous for slow debug builds on a busy CI machine; a release build is far faster.
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "too slow ({:?}): {}",
                start.elapsed(),
                &source[..source.len().min(200)]
            );
            report.error.map(|d| d.kind)
        })
        .unwrap()
        .join()
        .unwrap()
}

/// A program whose `_ready` has these lines.
fn ready(lines: &[&str]) -> String {
    format!("func _ready():\n\t{}\n", lines.join("\n\t"))
}

#[test]
fn values_cannot_grow_without_limit() {
    for lines in [
        &["var s = \"ab\"", "while true:", "\ts += s"][..],
        &["var s = \"ab\"", "while true:", "\ts = s.repeat(10000)"],
        &["var s = \"aa\"", "while true:", "\ts = s.replace(\"a\", s)"],
        &["var s = \"aa\"", "while true:", "\ts = \"%s%s\" % [s, s]"],
        &["var s = \"aa\"", "while true:", "\ts = str(s, s, s)"],
        &["var a = [1]", "while true:", "\ta = a + a"],
        &["var a = [1]", "while true:", "\ta.append_array(a)"],
        &["var a = []", "while true:", "\ta.append(range(1000000))"],
        &[
            "var a = []",
            "var s = \"x\".repeat(10000)",
            "while true:",
            "\ta.append(s)",
        ],
        &["var a = range(500000)", "while true:", "\ta.push_front(1)"],
        &["var a = range(500000)", "while true:", "\ta.has(-1)"],
        &[
            "var d = {}",
            "var i = 0",
            "while true:",
            "\td[i] = i",
            "\ti += 1",
        ],
        &["var a = [1]", "while true:", "\ta = [a, a]", "\tstr(a)"],
        &[
            "var a = [1]",
            "var b = [1]",
            "while true:",
            "\ta = [a, a]",
            "\tb = [b, b]",
            "\tvar c = a == b",
        ],
        &[
            "var a = [1]",
            "while true:",
            "\ta = [a, a]",
            "\ta.duplicate(true)",
        ],
    ] {
        assert_eq!(
            run(ready(lines)),
            Some(ErrorKind::TooMuchMemory),
            "{lines:?}"
        );
    }
}

#[test]
fn huge_loops_and_ranges_are_refused() {
    for lines in [
        &["for i in 1000000000000000000.0:", "\tpass"][..],
        &["for i in 1000000000000000000:", "\tpass"],
        &["range(-9223372036854775807, 9223372036854775807)"],
        &["while true:", "\tpass"],
    ] {
        assert_eq!(
            run(ready(lines)),
            Some(ErrorKind::TooManySteps),
            "{lines:?}"
        );
    }
}

#[test]
fn arrays_may_contain_themselves_or_nest_deeply() {
    // Printing an array that contains itself stops the program instead of never ending.
    assert_eq!(
        run(ready(&["var a = []", "a.append(a)", "print(a)"])),
        Some(ErrorKind::TooMuchMemory)
    );
    for lines in [
        &["var a = []", "a.append(a)", "a.erase(1)"][..],
        &["var d = {}", "d[1] = d", "d[2] = 1", "d.erase(3)"],
        // Freeing a chain of 50,000 arrays must not recurse.
        &["var a = []", "for i in 50000:", "\ta = [a]"],
        &[
            "var a = []",
            "var last = a",
            "for i in 50000:",
            "\tvar n = []",
            "\tlast.append(n)",
            "\tlast = n",
        ],
    ] {
        assert_eq!(run(ready(lines)), None, "{lines:?}");
    }
}

#[test]
fn deep_or_long_expressions_are_refused() {
    let long = 9_000;
    for expression in [
        format!("{}1{}", "(".repeat(long / 2), ")".repeat(long / 2)),
        format!("{}1", "-".repeat(long)),
        format!("{}true", "not ".repeat(long / 4)),
        format!("{}[]{}", "[".repeat(long / 2), "]".repeat(long / 2)),
        format!("1{}", "+1".repeat(long / 2)),
        format!("1{}", "**1".repeat(long / 3)),
        format!("[1]{}", "[0]".repeat(long / 3)),
        format!("1{}", " if 1 else 1".repeat(long / 12)),
    ] {
        assert_eq!(
            run(ready(&[&format!("var x = {expression}")])),
            Some(ErrorKind::ExpressionTooComplex),
            "{}",
            &expression[..20]
        );
    }
}

#[test]
fn recursion_through_long_expressions_stays_within_the_stack() {
    let sum = "1+".repeat(400);
    let source = format!("func f():\n\treturn {sum}f()\nfunc _ready():\n\tf()\n");
    assert_eq!(run(source), Some(ErrorKind::StackOverflow));
}

#[test]
fn ordinary_heavy_programs_still_run() {
    for lines in [
        // Primes below 3000, by trial division.
        &[
            "var primes = []",
            "for n in range(2, 3000):",
            "\tvar ok = true",
            "\tfor p in primes:",
            "\t\tif p * p > n:",
            "\t\t\tbreak",
            "\t\tif n % p == 0:",
            "\t\t\tok = false",
            "\t\t\tbreak",
            "\tif ok:",
            "\t\tprimes.append(n)",
            "print(primes.size())",
        ][..],
        &[
            "var s = \"\"",
            "for i in 2000:",
            "\ts += str(i) + \",\"",
            "print(s.length())",
        ],
        &[
            "var grid = []",
            "for y in 50:",
            "\tvar row = []",
            "\tfor x in 50:",
            "\t\trow.append(x * y)",
            "\tgrid.append(row)",
            "print(grid)",
        ],
    ] {
        assert_eq!(run(ready(lines)), None, "{lines:?}");
    }
}
