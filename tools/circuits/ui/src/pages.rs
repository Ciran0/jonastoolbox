//! The student's page: the list of levels, a level with its board and tests, the sandbox.
//!
//! Following the resource rule (docs/src/architecture.md), the only resource — settings,
//! progress and designs — is created at the top of [`CircuitsPage`] and never refetched:
//! after each check, the progress is updated in place from the server's answer, so the
//! board keeps its content.

use crate::MANIFEST;
use crate::api::{Overview, save_design, submit_design};
use crate::board::{Board, Labels};
use crate::editor::{Editor, Mode};
use crate::progress::StudentProgress;
use crate::records::clean_name;
use crate::settings::CircuitSettings;
use crate::table::TestTable;
use crate::texts::{Texts, part_name, texts};
use jt_circuits_engine::{Chapter, Circuit, LEVELS, PartKind, Report, Wire};
use jt_tool_api::ui::{Card, ErrorBox, ProgressBar};
use jt_tool_api::{AppError, Lang, use_lang};
use leptos::prelude::*;
use std::collections::{BTreeMap, HashMap};

/// What the page shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    List,
    Level(usize),
    Sandbox,
}

/// The state shared by the screens.
#[derive(Clone, Copy)]
struct Shared {
    screen: RwSignal<Screen>,
    settings: CircuitSettings,
    progress: RwSignal<StudentProgress>,
    designs: RwSignal<BTreeMap<String, Circuit>>,
    /// Boards left without checking or saving, kept until the page is closed. Level id →
    /// design; the sandbox is under an empty id.
    drafts: StoredValue<HashMap<&'static str, Circuit>>,
    t: &'static Texts,
}

impl Shared {
    fn go(&self, screen: Screen) {
        self.screen.set(screen);
        #[cfg(feature = "hydrate")]
        window().scroll_to_with_x_and_y(0.0, 0.0);
    }

    fn keep_draft(&self, id: &'static str, editor: Editor) {
        let c = editor.circuit.get_untracked();
        self.drafts.update_value(|d| {
            d.insert(id, c);
        });
    }
}

/// The simulator's student page.
#[component]
pub fn CircuitsPage() -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(|| (), |()| crate::api::my_overview());
    view! {
        <div class="tool tool-circuits">
            <h1>{MANIFEST.icon} " " {MANIFEST.name.get(lang)}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { screens(data.await, t, lang) })}
            </Transition>
        </div>
    }
}

fn screens(data: Result<Overview, AppError>, t: &'static Texts, lang: Lang) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let shared = Shared {
        screen: RwSignal::new(Screen::List),
        settings: data.settings,
        progress: RwSignal::new(data.progress),
        designs: RwSignal::new(data.designs),
        drafts: StoredValue::new(HashMap::new()),
        t,
    };
    view! {
        {move || match shared.screen.get() {
            Screen::List => view! { <LevelList shared/> }.into_any(),
            Screen::Level(index) => view! { <LevelView index shared/> }.into_any(),
            Screen::Sandbox => view! { <Sandbox shared/> }.into_any(),
        }}
    }
    .into_any()
}

#[component]
fn LevelList(shared: Shared) -> impl IntoView {
    let t = shared.t;
    let chapters = shared.progress.with_untracked(|p| {
        let current = p.current();
        Chapter::ALL
            .into_iter()
            .map(|chapter| {
                let items = LEVELS
                    .iter()
                    .enumerate()
                    .filter(|(_, l)| l.chapter == chapter)
                    .map(|(i, l)| {
                        let open = shared.settings.level_open(i, p);
                        let solved = p.solved(l.id);
                        let title = l.title.get(t.fr);
                        let mark = if p.starred(l) {
                            view! { <span class="circuit-star" title=t.star_title>"★"</span> }.into_any()
                        } else if solved {
                            view! { <span class="circuit-solved" title=t.solved>"✓"</span> }.into_any()
                        } else if open {
                            ().into_any()
                        } else {
                            view! { <span title=t.locked>"🔒"</span> }.into_any()
                        };
                        let here = (i == current && open)
                            .then(|| view! { <span class="circuit-here">{t.start_here}</span> });
                        view! {
                            <li>
                                <button class="circuit-level" class:solved=solved class:current=i == current && open
                                    disabled=!open on:click=move |_| shared.go(Screen::Level(i))>
                                    <span class="circuit-level-number">{i + 1}</span>
                                    <span class="circuit-level-title">{title} {here}</span>
                                    {mark}
                                </button>
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <section>
                        <h2>{chapter.title().get(t.fr)}</h2>
                        <ol class="circuit-levels">{items}</ol>
                    </section>
                }
            })
            .collect_view()
    });
    let summary = shared.progress.with_untracked(|p| {
        format!(
            "{}/{} ✓ · {} ★",
            p.solved_count(),
            LEVELS.len(),
            p.star_count()
        )
    });
    view! {
        <p>{t.intro}</p>
        <ProgressBar value=shared.progress.with_untracked(StudentProgress::completion)/>
        <p class="muted small">{summary}</p>
        {chapters}
        {shared.settings.sandbox.then(|| view! {
            <Card title=t.sandbox>
                <p>{t.sandbox_intro}</p>
                <button class="button secondary" on:click=move |_| shared.go(Screen::Sandbox)>{t.sandbox_open}</button>
            </Card>
        })}
    }
}

/// One level: goal, board, tests.
#[component]
fn LevelView(index: usize, shared: Shared) -> impl IntoView {
    let t = shared.t;
    let level = &LEVELS[index];
    let lang = if t.fr { Lang::Fr } else { Lang::En };
    let initial = shared
        .drafts
        .with_value(|d| d.get(level.id).cloned())
        .or_else(|| {
            shared
                .progress
                .with_untracked(|p| p.get(level.id).and_then(|s| s.circuit.clone()))
        })
        // A design from before a change of the level would not fit any more.
        .filter(|c| jt_circuits_engine::check::validate(level, c).is_ok())
        .unwrap_or_else(|| level.blank());
    let editor = Editor::new(initial, Mode::Level);

    // The last check with the wires it was about: its marks disappear when they change.
    let checked = RwSignal::new(None::<(Report, Vec<Wire>)>);
    let report = Memo::new(move |_| {
        checked.with(|r| {
            r.as_ref()
                .filter(|(_, wires)| editor.circuit.with(|c| c.wires == *wires))
                .map(|(r, _)| r.clone())
        })
    });
    let error = RwSignal::new(None::<String>);
    let hints = RwSignal::new(0usize);

    let check = Action::new(move |c: &Circuit| {
        let c = c.clone();
        async move {
            match submit_design(level.id.to_string(), c.clone()).await {
                Ok(r) => {
                    checked.set(Some((r.clone(), c.wires.clone())));
                    error.set(None);
                    // The time is only shown to the teacher, who gets it from the server.
                    shared.progress.update(|p| {
                        p.levels
                            .entry(level.id.to_string())
                            .or_default()
                            .record(r.solved, r.nands, c, 0);
                    });
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });

    let leave = move |screen| {
        shared.keep_draft(level.id, editor);
        shared.go(screen);
    };
    let has_next = move || {
        shared
            .progress
            .with(|p| shared.settings.level_open(index + 1, p))
    };
    let solved = move || shared.progress.with(|p| p.solved(level.id));

    let size = move || {
        let n = editor.circuit.with(Circuit::nands);
        let best = shared
            .progress
            .with(|p| p.get(level.id).and_then(|s| s.best))
            .map(|b| format!(" ({} {b})", t.best));
        view! { {t.size} " " <strong>{format!("{n} NAND")}</strong> {best} }
    };
    let loose = move || {
        let n = editor.circuit.with(Circuit::unconnected);
        (n > 0).then(|| view! { <p class="muted small">{format!("{n} {}", t.unconnected)}</p> })
    };
    let outcome = move || {
        report.get().map(|r| {
            if r.oscillates {
                return view! { <p class="warning" role="status">{t.oscillates}</p> }.into_any();
            }
            if !r.solved {
                return view! { <p class="warning" role="status">{t.failure}</p> }.into_any();
            }
            let star = if r.nands <= level.target() {
                t.star_won.to_string()
            } else {
                format!("{} {} NAND.", t.star_goal, level.target())
            };
            let unlocked = level.unlocks.map(|k| {
                view! { <p>{t.unlocked} " " <strong>{part_name(k, t.fr)}</strong></p> }
            });
            view! {
                <div class="circuit-success" role="status">
                    <p><strong>{t.success}</strong> " " {star}</p>
                    {unlocked}
                </div>
            }
            .into_any()
        })
    };
    let hint_list = move || {
        level.hints[..hints.get().min(level.hints.len())]
            .iter()
            .map(|h| view! { <li>{h.get(t.fr)}</li> })
            .collect_view()
    };
    let hint_button = move || {
        let shown = hints.get();
        (shared.settings.show_hints && shown < level.hints.len()).then(|| {
            let label = if shown == 0 { t.hint } else { t.more_hint };
            view! { <button class="link-button" on:click=move |_| hints.update(|h| *h += 1)>{format!("💡 {label}")}</button> }
        })
    };
    let parts = level.parts();
    let no_parts = parts.is_empty();
    let board = NodeRef::<leptos::html::Div>::new();

    view! {
        <nav class="circuit-nav">
            <button class="link-button" on:click=move |_| leave(Screen::List)>{format!("← {}", t.levels)}</button>
        </nav>
        <section class="card">
            <h2 class="card-title">
                {format!("{} {} · {}", t.level, index + 1, level.title.get(t.fr))}
                {move || solved().then(|| view! { " " <span class="circuit-solved">{format!("✓ {}", t.solved)}</span> })}
            </h2>
            <p class="circuit-goal"><strong>{t.goal} " : "</strong> {level.goal.get(t.fr)}</p>
            <p>{level.about.get(t.fr)}</p>
            <ul class="circuit-hints">{hint_list}</ul>
            {hint_button}
        </section>
        <section class="card">
            {no_parts.then(|| view! { <p class="muted small">{t.no_parts}</p> })}
            <div node_ref=board>
                <Board editor palette=parts labels=Labels::Fixed(level.inputs, level.outputs) t/>
            </div>
            <p class="muted small">{t.board_help}</p>
            <div class="actions">
                <button class="button" disabled=move || check.pending().get()
                    on:click=move |_| { check.dispatch(editor.circuit.get_untracked()); }>
                    {move || if check.pending().get() { t.checking } else { t.check }}
                </button>
                <button class="link-button" on:click=move |_| editor.edit(|c| *c = level.blank())>{t.reset}</button>
                <span>{size}</span>
            </div>
            {loose}
            <ErrorBox message=error/>
            {outcome}
            {move || (solved() && has_next()).then(|| view! {
                <button class="button" on:click=move |_| leave(Screen::Level(index + 1))>{t.next}</button>
            })}
        </section>
        <Card title=t.tests>
            <TestTable level editor report board t/>
        </Card>
    }
}

/// The free board with the student's saved designs.
#[component]
fn Sandbox(shared: Shared) -> impl IntoView {
    let t = shared.t;
    let lang = if t.fr { Lang::Fr } else { Lang::En };
    let initial = shared
        .drafts
        .with_value(|d| d.get("").cloned())
        .unwrap_or_default();
    let editor = Editor::new(initial, Mode::Sandbox);
    let name = RwSignal::new(String::new());
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let save = Action::new(move |(name, circuit): &(String, Option<Circuit>)| {
        let (name, circuit) = (name.clone(), circuit.clone());
        async move {
            match save_design(name, circuit.clone()).await {
                Ok(name) => {
                    error.set(None);
                    saved.set(circuit.is_some());
                    shared.designs.update(|d| match circuit {
                        Some(c) => {
                            d.insert(name, c);
                        }
                        None => {
                            d.remove(&name);
                        }
                    });
                }
                Err(AppError::Invalid(code)) if code == "bad_name" => {
                    error.set(Some(t.error_name.into()));
                }
                Err(AppError::Invalid(code)) if code == "too_many_designs" => {
                    error.set(Some(t.error_too_many.into()));
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        saved.set(false);
        match clean_name(&name.get_untracked()) {
            Some(n) => {
                save.dispatch((n, Some(editor.circuit.get_untracked())));
            }
            None => error.set(Some(t.error_name.into())),
        }
    };

    let list = move || {
        shared.designs.with(|d| {
            if d.is_empty() {
                return view! { <p class="muted">{t.no_designs}</p> }.into_any();
            }
            let items = d
                .keys()
                .cloned()
                .map(|n| {
                    let (for_open, for_remove) = (n.clone(), n.clone());
                    let open = move |_| {
                        let design = shared.designs.with_untracked(|d| d.get(&for_open).cloned());
                        let empty = editor.circuit.with_untracked(|c| c.parts.is_empty());
                        if let Some(c) = design
                            && (empty || confirm(t.replace_confirm))
                        {
                            editor.edit(|e| *e = c);
                            name.set(for_open.clone());
                            saved.set(false);
                        }
                    };
                    let remove = move |_| {
                        if confirm(t.remove_confirm) {
                            save.dispatch((for_remove.clone(), None));
                        }
                    };
                    view! {
                        <li>
                            <span>{n}</span>
                            <button class="link-button" on:click=open>{t.open}</button>
                            <button class="link-button danger" on:click=remove>{t.remove}</button>
                        </li>
                    }
                })
                .collect_view();
            view! { <ul class="circuit-designs">{items}</ul> }.into_any()
        })
    };

    let mut palette = vec![PartKind::Switch, PartKind::Lamp];
    palette.extend(
        shared
            .progress
            .with_untracked(|p| shared.settings.sandbox_parts(p)),
    );
    view! {
        <nav class="circuit-nav">
            <button class="link-button" on:click=move |_| {
                shared.keep_draft("", editor);
                shared.go(Screen::List);
            }>{format!("← {}", t.levels)}</button>
        </nav>
        <Card title=t.sandbox>
            <Board editor palette labels=Labels::Numbered t/>
            <p class="muted small">{t.board_help}</p>
            <form class="circuit-save" on:submit=submit>
                <label>
                    {t.design_name} " "
                    <input type="text" maxlength=crate::records::MAX_NAME prop:value=move || name.get()
                        on:input=move |ev| { name.set(event_target_value(&ev)); saved.set(false); }/>
                </label>
                <button class="button" type="submit" disabled=move || save.pending().get()>{t.save}</button>
                {move || saved.get().then(|| view! { <span class="muted" role="status">{t.saved}</span> })}
            </form>
            <ErrorBox message=error/>
        </Card>
        <Card title=t.my_designs>{list}</Card>
    }
}

/// Asks the student to confirm (always yes on the server, where nothing is clicked).
fn confirm(message: &str) -> bool {
    #[cfg(feature = "hydrate")]
    return window().confirm_with_message(message).unwrap_or(false);
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = message;
        true
    }
}
