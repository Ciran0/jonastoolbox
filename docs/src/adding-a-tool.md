# Adding a tool

Adding a tool should take minutes of plumbing and leave all the time for the tool itself.

## 1. Scaffold

```sh
cargo xtask new-tool flashcards
```

This copies the working `example` tool (a mental-arithmetic quiz) and renames it:

```text
tools/flashcards/
├── engine/            # crate jt-flashcards-engine
│   ├── Cargo.toml
│   └── src/lib.rs     # pure logic + tests (quiz generator, scoring)
└── ui/                # crate jt-flashcards
    ├── Cargo.toml     # features: ssr, hydrate (forwarded to Leptos)
    └── src/
        ├── lib.rs     # FlashcardsTool: impl Tool (manifest, student_view, summarize)
        ├── pages.rs   # Leptos components
        ├── api.rs     # #[server] functions (guarded with require_tool_access)
        └── records.rs # typed activity payloads
docs/src/tools/flashcards.md
```

It then edits the files at their `@new-tool-…` markers: workspace dependencies in
`Cargo.toml` (the crates are members through the `tools/*/engine` and `tools/*/ui` globs),
the dependency and `ssr`/`hydrate` feature forwarding in `crates/jt-app/Cargo.toml`, the
registry in `crates/jt-app/src/tools/registry.rs`, and `docs/src/SUMMARY.md`. The result
builds and runs immediately: replace the quiz with the real tool.

## 2. Write the engine

Put all the logic that can be tested without a browser in the engine crate: rules, scoring,
generation of exercises, validation of answers. It must not depend on Leptos, SQLx or any
`jt-*` platform crate. Aim for high test coverage here: this is where bugs hide.

## 3. Write the UI

- Pages in `pages.rs`, using shared components from `jt-tool-api::ui` (cards, error
  boxes, progress bars) for a consistent look.
- Server functions in `api.rs`. **Each one starts with the guard**:

  ```rust
  #[server(input = Json)]
  pub async fn save_result(result: CardResult) -> Result<u32, AppError> {
      jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?; // refused if not allowed
      let score = engine::check(&result)?;            // recompute: never trust the browser
      jt_tool_api::server::record_activity(crate::TOOL_ID, NewActivity { /* … */ }).await?;
      Ok(score)
  }
  ```

  See `tools/example/ui/src/api.rs` for the complete version.
- **Follow the resource rule** ([Architecture › The resource rule](architecture.md#the-resource-rule-hydration)):
  create `Resource`s at the top of the page component, never inside `Suspense` children or
  closures; prefer `Action`s for things the student starts (a new exercise, a submission).
- Randomness that the server must reproduce (to re-check answers) must give the same result
  in the browser (32-bit WASM) and on the server: use a fixed algorithm such as the
  engine's `SplitMix64`, not `rand::SmallRng`, whose output differs between platforms.
- <a id="per-class-settings"></a>**Per-class settings**: define a settings struct with
  `#[serde(default)]` and a `Default` impl (preferably in the engine, with a `validated()`
  method that clamps values). The platform stores it as JSON in `class_tools.settings`:

  ```rust
  // Teacher view (teacher who owns the class only):
  let s: MySettings = jt_tool_api::server::class_settings(TOOL_ID, class).await?;
  jt_tool_api::server::set_class_settings(TOOL_ID, class, &s.validated()).await?;
  // Student view: the settings of the student's class (defaults for teachers).
  let s: MySettings = jt_tool_api::server::my_settings(TOOL_ID).await?;
  ```

  Unreadable or missing settings give `Default::default()`, so a tool can add fields
  without a migration. Saving settings never enables the tool for the class. A student in
  several classes with the tool gets the settings of the oldest one. Example:
  `tools/memory/ui/src/teacher.rs`.

## 4. Progress

Implement `summarize` to turn the student's activity records into a `ProgressSummary`
(last activity, completion %, headline metric). Optionally implement `has_teacher_view` and
`teacher_view` for a detailed statistics page per class; its server function starts with
`jt_tool_api::server::class_records(TOOL_ID, class)`, which checks that the teacher owns the
class. See `tools/typing/ui/src/teacher.rs`.

## 5. Database (only if needed)

Most tools only need activity records. If the tool needs its own tables:

1. Add `migrations/<date><number>_flashcards_create_decks.sql` (like the existing ones; the
   name starts with the tool id).
2. Add a module `crates/jt-db/src/tools/flashcards.rs` with the queries.
3. Expose it to the tool through `jt-tool-api`'s context.

## 6. Done checklist

- [ ] Engine has unit tests (and property tests where there are invariants).
- [ ] Every server function calls `require_tool_access` first.
- [ ] Input from the browser has a maximum size and a bounded cost on the server; work that can
      take more than a few milliseconds goes through `jt_tool_api::server::run_heavy`.
- [ ] Colours come from the theme ([Look and theme](architecture.md#look-and-theme)).
- [ ] Public items have doc comments; the tool's book page describes scope and statistics.
- [ ] Strings go through i18n.
- [ ] `cargo xtask ci` passes locally.
- [ ] The tool appears in the teacher's access settings and is disabled by default for every
      class.
