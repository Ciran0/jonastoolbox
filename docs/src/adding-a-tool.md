# Adding a tool

Adding a tool should take minutes of plumbing and leave all the time for the tool itself.

## 1. Scaffold

```sh
cargo xtask new-tool flashcards
```

This creates, from a template:

```text
tools/flashcards/
├── engine/            # crate jt-flashcards-engine
│   ├── Cargo.toml
│   └── src/lib.rs     # documented skeleton + an example test
└── ui/                # crate jt-flashcards
    ├── Cargo.toml     # features: ssr, hydrate (forwarded to Leptos)
    └── src/
        ├── lib.rs     # FlashcardsTool: impl Tool (manifest, student_view, summarize)
        ├── pages.rs   # Leptos components
        ├── api.rs     # #[server] functions (guarded with require_tool_access)
        └── records.rs # typed activity payloads
content/flashcards/    # data files, if the tool has content
docs/src/tools/flashcards.md
```

and adds both crates to the workspace members, the tool to the registry in
`crates/jt-app/src/tools/registry.rs`, and the page to `docs/src/SUMMARY.md`.
(Until the xtask exists, copy `tools/typing` and follow the same steps by hand.)

## 2. Write the engine

Put all the logic that can be tested without a browser in the engine crate: rules, scoring,
generation of exercises, validation of answers. It must not depend on Leptos, SQLx or any
`jt-*` platform crate. Aim for high test coverage here: this is where bugs hide.

## 3. Write the UI

- Pages in `pages.rs`, using shared components from `jt-tool-api::ui` (buttons, cards,
  progress bars, keyboard-friendly layouts) for a consistent look.
- Server functions in `api.rs`. **Each one starts with the guard**:

  ```rust
  #[server]
  pub async fn save_result(result: CardResult) -> Result<(), ServerFnError> {
      let ctx = jt_tool_api::require_tool_access(TOOL_ID).await?; // 403 if not allowed
      result.validate()?;                                            // never trust the client
      ctx.record(Kind::SessionFinished, &result.into_record()).await?;
      Ok(())
  }
  ```

- Per-class options: declare a settings struct with defaults; the teacher's tool-access page
  renders a form for it automatically.

## 4. Progress

Implement `summarize` to turn the student's activity records into a `ProgressSummary`
(last activity, completion %, headline metric). Optionally implement `teacher_view` for a
detailed statistics page.

## 5. Database (only if needed)

Most tools only need activity records. If the tool needs its own tables:

1. `sqlx migrate add flashcards_create_decks` (name starts with the tool id).
2. Add a module `crates/jt-db/src/tools/flashcards.rs` with the queries.
3. Expose it to the tool through `jt-tool-api`'s context.

## 6. Done checklist

- [ ] Engine has unit tests (and property tests where there are invariants).
- [ ] Every server function calls `require_tool_access` (a CI test enumerates them).
- [ ] Public items have doc comments; the tool's book page describes scope and statistics.
- [ ] Strings go through i18n.
- [ ] `cargo xtask ci` passes locally.
- [ ] The tool appears in the teacher's access settings and is disabled by default for every
      class.
