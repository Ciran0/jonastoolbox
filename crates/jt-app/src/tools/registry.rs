//! Every tool of JonasToolbox, in menu order.
//!
//! To add a tool, run `cargo xtask new-tool <name>` (it edits this file), or add a line
//! below by hand and add the crate to `crates/jt-app/Cargo.toml`.

use jt_tool_api::Tool;

static TOOLS: &[&dyn Tool] = &[
    &jt_example::ExampleTool,
    &jt_typing::TypingTool,
    &jt_memory::MemoryTool,
    &jt_gdscript::GdscriptTool,
    &jt_circuits::CircuitsTool,
    &jt_computer::ComputerTool,
    &jt_css::CssTool,
    // @new-tool-registry (keep this marker: `cargo xtask new-tool` inserts above it)
];

/// All registered tools.
pub fn all_tools() -> &'static [&'static dyn Tool] {
    TOOLS
}

/// Finds a tool by id.
pub fn find(id: &str) -> Option<&'static dyn Tool> {
    TOOLS.iter().copied().find(|t| t.manifest().id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jt_tool_api::{Lang, ToolId};
    use std::collections::HashSet;

    #[test]
    fn tool_ids_are_valid_and_unique() {
        let mut seen = HashSet::new();
        for tool in all_tools() {
            let id = tool.manifest().id;
            assert!(ToolId::new(id).is_ok(), "invalid tool id {id:?}");
            assert!(seen.insert(id), "duplicate tool id {id:?}");
        }
    }

    #[test]
    fn manifests_are_translated() {
        for tool in all_tools() {
            let m = tool.manifest();
            for lang in Lang::ALL {
                assert!(
                    !m.name.get(lang).is_empty(),
                    "{} has no name in {lang:?}",
                    m.id
                );
                assert!(
                    !m.description.get(lang).is_empty(),
                    "{} has no description in {lang:?}",
                    m.id
                );
            }
        }
    }

    #[test]
    fn find_returns_registered_tools_only() {
        assert!(find("example").is_some());
        assert!(find("nope").is_none());
    }
}
