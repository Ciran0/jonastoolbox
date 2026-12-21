//! Development automation for JonasToolbox, run with `cargo xtask <command>`.
//!
//! Plain Rust instead of shell scripts, so it works the same on Windows, Linux and in CI.
//!
//! - `cargo xtask ci`: everything the CI pipeline checks (format, lints for server and
//!   browser builds, tests, strict API docs, dependency audit when cargo-deny is installed).
//! - `cargo xtask new-tool <id>`: creates a tool from the example tool and registers it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("ci") => ci(),
        Some("new-tool") => match args.get(1) {
            Some(id) => new_tool(id),
            None => Err("usage: cargo xtask new-tool <id>   (e.g. typing, memory-games)".into()),
        },
        _ => Err("usage: cargo xtask <ci | new-tool <id>>".into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Repository root (the parent of this crate's folder).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// Runs a command in the repository root and fails if it fails.
fn run(program: &str, args: &[&str]) -> Result<(), String> {
    println!("\n==> {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .current_dir(root())
        .status()
        .map_err(|e| format!("could not start {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program} {}` failed", args.join(" ")))
    }
}

fn ci() -> Result<(), String> {
    run("cargo", &["fmt", "--all", "--check"])?;
    run(
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run(
        "cargo",
        &[
            "clippy",
            "-p",
            "jt-frontend",
            "--target",
            "wasm32-unknown-unknown",
            "--target-dir",
            "target/front",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run("cargo", &["test", "--workspace"])?;
    // Same as CI: broken doc links fail the build.
    println!(
        "
==> cargo doc --workspace --no-deps (RUSTDOCFLAGS=-D warnings)"
    );
    let docs = Command::new("cargo")
        .args(["doc", "--workspace", "--no-deps"])
        .env("RUSTDOCFLAGS", "-D warnings")
        .current_dir(root())
        .status()
        .map_err(|e| format!("could not start cargo: {e}"))?;
    if !docs.success() {
        return Err("`cargo doc` failed".into());
    }
    let has_deny = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .is_ok_and(|o| o.status.success());
    if has_deny {
        run("cargo", &["deny", "check"])?;
    } else {
        println!("\n(cargo-deny not installed: skipping the dependency audit; CI runs it)");
    }
    println!("\nAll checks passed.");
    Ok(())
}

/// Converts `memory-games` to `MemoryGames`.
fn pascal_case(id: &str) -> String {
    id.split('-')
        .map(|part| {
            let mut chars = part.chars();
            chars
                .next()
                .map(|c| c.to_ascii_uppercase().to_string() + chars.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && !id.ends_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn new_tool(id: &str) -> Result<(), String> {
    if !valid_id(id) {
        return Err(format!(
            "invalid tool id {id:?}: lowercase letters, digits and '-', starting with a letter"
        ));
    }
    let root = root();
    let target = root.join("tools").join(id);
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    let snake = id.replace('-', "_");
    let pascal = pascal_case(id);
    let rename = |text: &str| {
        text.replace("jt-example-engine", &format!("jt-{id}-engine"))
            .replace("jt_example_engine", &format!("jt_{snake}_engine"))
            .replace("jt-example", &format!("jt-{id}"))
            .replace("jt_example", &format!("jt_{snake}"))
            .replace("ExampleTool", &format!("{pascal}Tool"))
            .replace(
                "TOOL_ID: &str = \"example\"",
                &format!("TOOL_ID: &str = \"{id}\""),
            )
            .replace("tool-example", &format!("tool-{id}"))
    };

    // 1. Copy tools/example → tools/<id>, renaming crate names and identifiers.
    copy_dir(&root.join("tools/example"), &target, &rename)?;

    // 2. Workspace dependencies (tools/*/engine and tools/*/ui are already members by glob).
    edit(
        &root.join("Cargo.toml"),
        "jt-example = { path = \"tools/example/ui\" }\n",
        |s| {
            format!(
                "{s}jt-{id}-engine = {{ path = \"tools/{id}/engine\" }}\njt-{id} = {{ path = \"tools/{id}/ui\" }}\n"
            )
        },
    )?;

    // 3. The app depends on the tool and forwards its features.
    let app = root.join("crates/jt-app/Cargo.toml");
    edit(&app, "# @new-tool-dependency", |s| {
        format!("jt-{id} = {{ workspace = true }}\n{s}")
    })?;
    edit(&app, "    # @new-tool-ssr", |s| {
        format!("    \"jt-{id}/ssr\",\n{s}")
    })?;
    edit(&app, "    # @new-tool-hydrate", |s| {
        format!("    \"jt-{id}/hydrate\",\n{s}")
    })?;

    // 4. Register it.
    edit(
        &root.join("crates/jt-app/src/tools/registry.rs"),
        "    // @new-tool-registry",
        |s| format!("    &jt_{snake}::{pascal}Tool,\n{s}"),
    )?;

    // 5. A documentation page — unless one already exists (a tool designed before it was
    // built keeps its design page and its book entry).
    let doc = root.join(format!("docs/src/tools/{id}.md"));
    if doc.exists() {
        println!("Kept the existing docs/src/tools/{id}.md.");
    } else {
        fs::write(&doc, format!(
            "# {pascal}\n\nTODO: what the tool is for.\n\n**Tool id:** `{id}` · **Crates:** `jt-{id}-engine`, `jt-{id}`\n\n\
             ## Scope\n\n## Engine\n\n## Recorded activity\n\n## Teacher view\n"
        )).map_err(|e| e.to_string())?;
    }
    let summary = root.join("docs/src/SUMMARY.md");
    let listed = fs::read_to_string(&summary)
        .map_err(|e| e.to_string())?
        .contains(&format!("(tools/{id}.md)"));
    if !listed {
        edit(&summary, "\n# Building and running", |s| {
            format!("- [{pascal}](tools/{id}.md)\n{s}")
        })?;
    }

    println!("Created tools/{id} (from the example tool) and registered it.\n");
    println!("Next steps:");
    println!("  1. Edit MANIFEST in tools/{id}/ui/src/lib.rs (name, description, icon).");
    println!("  2. Replace the quiz logic in tools/{id}/engine and the pages in tools/{id}/ui.");
    println!("  3. Describe the tool in docs/src/tools/{id}.md.");
    println!("  4. cargo xtask ci");
    Ok(())
}

/// Inserts text around a marker: `f(marker)` replaces the first occurrence of `marker`.
fn edit(path: &Path, marker: &str, f: impl Fn(&str) -> String) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !text.contains(marker) {
        return Err(format!("marker {marker:?} not found in {}", path.display()));
    }
    fs::write(path, text.replacen(marker, &f(marker), 1))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Copies a folder recursively, passing every text file through `rename`.
fn copy_dir(from: &Path, to: &Path, rename: &dyn Fn(&str) -> String) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(from).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let dest = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &dest, rename)?;
        } else {
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            fs::write(&dest, rename(&text)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_ids() {
        assert_eq!(pascal_case("memory-games"), "MemoryGames");
        assert_eq!(pascal_case("typing"), "Typing");
        assert!(valid_id("memory-games") && valid_id("t2"));
        assert!(!valid_id("Typing") && !valid_id("2t") && !valid_id("a-") && !valid_id(""));
    }
}
