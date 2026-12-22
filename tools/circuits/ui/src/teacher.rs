//! The teacher's page for one class: settings, every student's progress, the levels where
//! students are stuck, each student's designs and the reference solutions.

use crate::api::{
    ClassData, StudentRow, StudentWork, class_overview, load_student_work, save_circuit_settings,
};
use crate::board::{Board, Labels};
use crate::editor::{Editor, Mode};
use crate::progress::StudentProgress;
use crate::settings::CircuitSettings;
use crate::texts::{Texts, texts};
use jt_circuits_engine::{Circuit, LEVELS, Level};
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ErrorBox, ProgressBar};
use jt_tool_api::{AppError, ClassId, Lang, UserId, use_lang};
use leptos::prelude::*;

/// Settings and statistics of the simulator for a class.
#[component]
pub fn ClassPage(
    /// The class (the server checks that the teacher owns it).
    class: ClassId,
) -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(move || class, class_overview);
    view! {
        <div class="tool tool-circuits">
            <h1>{t.stats_title}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { page(class, data.await, t, lang) })}
            </Transition>
            <Solutions t/>
            <Card title=t.about_title>
                <p class="small">{t.about_text}</p>
            </Card>
        </div>
    }
}

fn page(
    class: ClassId,
    data: Result<ClassData, AppError>,
    t: &'static Texts,
    lang: Lang,
) -> AnyView {
    let data = match data {
        Ok(d) => d,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let settings = RwSignal::new(data.settings);
    view! {
        <SettingsForm class settings t lang/>
        <Results class students=data.students t lang/>
    }
    .into_any()
}

/// The class settings form.
#[component]
fn SettingsForm(
    class: ClassId,
    settings: RwSignal<CircuitSettings>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let save = Action::new(move |s: &CircuitSettings| {
        let s = *s;
        async move {
            match save_circuit_settings(class, s).await {
                Ok(s) => {
                    settings.set(s);
                    saved.set(true);
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let checkbox = move |label: &'static str,
                         get: fn(&CircuitSettings) -> bool,
                         set: fn(&mut CircuitSettings, bool)| {
        view! {
            <label class="checkbox">
                <input type="checkbox" prop:checked=move || settings.with(get)
                    on:change=move |ev| {
                        settings.update(|s| set(s, event_target_checked(&ev)));
                        saved.set(false);
                    }/>
                " " {label}
            </label>
        }
    };
    // Up to the last level would be the same as all of them.
    let options = LEVELS
        .iter()
        .enumerate()
        .take(LEVELS.len().saturating_sub(1))
        .map(|(i, l)| {
            let n = i + 1;
            view! {
                <option value=n.to_string() selected=move || settings.with(|s| s.open_levels.map(usize::from) == Some(n))>
                    {format!("{} {n} · {}", t.settings_up_to, l.title.get(t.fr))}
                </option>
            }
        })
        .collect_view();

    view! {
        <Card title=t.settings_title>
            <form class="circuit-settings" on:submit=move |ev| {
                ev.prevent_default();
                save.dispatch(settings.get_untracked());
            }>
                <label>
                    {t.settings_levels}
                    <select on:change=move |ev| {
                        let n = event_target_value(&ev).parse::<u8>().ok();
                        settings.update(|s| s.open_levels = n);
                        saved.set(false);
                    }>
                        <option value="all" selected=move || settings.with(|s| s.open_levels.is_none())>{t.settings_all}</option>
                        {options}
                    </select>
                </label>
                {checkbox(t.settings_free, |s| s.free_order, |s, on| s.free_order = on)}
                {checkbox(t.settings_hints, |s| s.show_hints, |s, on| s.show_hints = on)}
                {checkbox(t.settings_sandbox, |s| s.sandbox, |s, on| s.sandbox = on)}
                <div class="actions">
                    <button class="button" type="submit" disabled=move || save.pending().get()>{t.save}</button>
                    {move || saved.get().then(|| view! { <span class="muted" role="status">{t.settings_saved}</span> })}
                </div>
                <ErrorBox message=error/>
            </form>
        </Card>
    }
}

/// The students × levels table, the difficult levels and the selected student's designs.
#[component]
fn Results(
    class: ClassId,
    students: Vec<StudentRow>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    if students.is_empty() {
        return view! { <Card title=t.results_title><p class="muted">{t.no_students}</p></Card> }
            .into_any();
    }
    let selected = RwSignal::new(None::<UserId>);
    // The selected student's name and designs, once loaded.
    let work = RwSignal::new(None::<(String, StudentWork)>);
    let error = RwSignal::new(None::<String>);
    let load = Action::new(move |(id, name): &(UserId, String)| {
        let (id, name) = (*id, name.clone());
        async move {
            let result = load_student_work(class, id).await;
            // Another student may have been clicked meanwhile.
            if selected.get_untracked() != Some(id) {
                return;
            }
            match result {
                Ok(w) => work.set(Some((name, w))),
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });

    let head = LEVELS
        .iter()
        .enumerate()
        .map(|(i, l)| view! { <th title=l.title.get(t.fr)>{i + 1}</th> })
        .collect_view();
    let stuck = stuck_card(&students, t);
    let rows = students
        .into_iter()
        .map(|r| {
            let id = r.id;
            let name = r.name.clone();
            let cells = LEVELS.iter().map(|l| cell(&r.progress, l)).collect_view();
            let open = move || {
                selected.set(Some(id));
                work.set(None);
                error.set(None);
                load.dispatch((id, name.clone()));
            };
            view! {
                <tr class="clickable" class:selected=move || selected.get() == Some(id) class:inactive=!r.active
                    on:click=move |_| open()>
                    <td><button class="link-button">{r.name}</button> <span class="muted small">{format!(" {}", r.username)}</span></td>
                    {cells}
                    <td>{format!("{}/{}", r.progress.solved_count(), LEVELS.len())}</td>
                    <td>{r.progress.star_count()}</td>
                    <td>{r.progress.attempts()}</td>
                    <td>{r.last_at.map_or_else(|| t.never.to_string(), format_date)}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <Card title=t.results_title>
            <div class="table-scroll">
                <table class="table circuit-stats">
                    <thead><tr><th>{t.col_student}</th>{head}<th>{t.col_total}</th><th title=t.star_title>"★"</th><th>{t.col_attempts}</th><th>{t.col_last}</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            <p class="muted small">{t.results_hint}</p>
            <ErrorBox message=error/>
        </Card>
        {move || load.pending().get().then(|| view! { <p class="muted">{t.loading}</p> })}
        {move || work.get().map(|(name, w)| view! { <StudentDetail name work=w t/> })}
        {stuck}
    }
    .into_any()
}

/// A student's result for one level.
fn cell(p: &StudentProgress, l: &Level) -> impl IntoView + use<> {
    let failures = p.get(l.id).map_or(0, |s| s.failures);
    let (text, class) = if p.starred(l) {
        ("★".to_string(), "star")
    } else if p.solved(l.id) {
        ("✓".to_string(), "complete")
    } else if failures > 0 {
        (failures.to_string(), "started")
    } else {
        ("·".to_string(), "")
    };
    view! { <td class=format!("circuit-cell {class}")>{text}</td> }
}

/// One level where students are stuck.
#[derive(Debug, Clone, PartialEq)]
pub struct Stuck {
    /// Position of the level.
    pub level: usize,
    /// Students who tried without solving it.
    pub students: usize,
    /// Their failed checks, together.
    pub failures: u32,
}

/// The levels where most students are stuck (tried, not solved), worst first, at most 5.
pub fn stuck_levels(progress: &[&StudentProgress]) -> Vec<Stuck> {
    let mut out: Vec<Stuck> = LEVELS
        .iter()
        .enumerate()
        .filter_map(|(level, l)| {
            let failures: Vec<u32> = progress
                .iter()
                .filter_map(|p| p.get(l.id))
                .filter(|s| s.best.is_none())
                .map(|s| s.failures)
                .collect();
            (!failures.is_empty()).then(|| Stuck {
                level,
                students: failures.len(),
                failures: failures.iter().sum(),
            })
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse((s.students, s.failures)));
    out.truncate(5);
    out
}

fn stuck_card(students: &[StudentRow], t: &'static Texts) -> impl IntoView + use<> {
    let progress: Vec<&StudentProgress> = students
        .iter()
        .filter(|s| s.active)
        .map(|s| &s.progress)
        .collect();
    let stuck = stuck_levels(&progress);
    let body = if stuck.is_empty() {
        view! { <p class="muted">{t.stuck_none}</p> }.into_any()
    } else {
        let items = stuck
            .into_iter()
            .map(|s| {
                let title = LEVELS[s.level].title.get(t.fr);
                view! {
                    <li>
                        <strong>{format!("{}. {title}", s.level + 1)}</strong>
                        {format!(" — {} {} {} {}", s.students, t.stuck_students, s.failures, t.stuck_failures)}
                    </li>
                }
            })
            .collect_view();
        view! { <ul>{items}</ul> }.into_any()
    };
    view! { <Card title=t.stuck_title>{body}</Card> }
}

/// The levels a student tried and their sandbox designs, each shown on demand.
#[component]
fn StudentDetail(name: String, work: StudentWork, t: &'static Texts) -> impl IntoView {
    let empty = work.progress.levels.is_empty() && work.designs.is_empty();
    let completion = work.progress.completion();
    let levels = LEVELS
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let s = work.progress.get(l.id)?;
            let status = match s.best {
                Some(b) => {
                    let star = if work.progress.starred(l) { " ★" } else { "" };
                    format!("✓ {b} NAND{star} · {} {}", s.attempts, t.attempts)
                }
                None => format!("✗ {} · {} {}", t.not_solved, s.attempts, t.attempts),
            };
            let labels = Labels::Fixed(l.inputs, l.outputs);
            let title = format!("{}. {}", i + 1, l.title.get(t.fr));
            Some(view! { <DesignItem title status circuit=s.circuit.clone() labels t/> })
        })
        .collect_view();
    let designs = (!work.designs.is_empty()).then(|| {
        let items = work
            .designs
            .into_iter()
            .map(|(title, c)| {
                let status = format!("{} NAND", c.nands());
                view! { <DesignItem title status circuit=Some(c) labels=Labels::Numbered t/> }
            })
            .collect_view();
        view! { <h3>{t.sandbox}</h3> <ul class="circuit-work">{items}</ul> }
    });
    view! {
        <Card title=format!("{} {name}", t.detail_title)>
            <ProgressBar value=completion/>
            {empty.then(|| view! { <p class="muted">{t.detail_none}</p> })}
            <ul class="circuit-work">{levels}</ul>
            {designs}
        </Card>
    }
}

/// A line with a design that can be unfolded.
#[component]
fn DesignItem(
    title: String,
    status: String,
    circuit: Option<Circuit>,
    labels: Labels,
    t: &'static Texts,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let circuit = StoredValue::new(circuit);
    view! {
        <li>
            <strong>{title}</strong> " " <span class="muted">{status}</span> " "
            <button class="link-button" on:click=move |_| open.update(|o| *o = !*o)>
                {move || if open.get() { t.hide_design } else { t.show_design }}
            </button>
            {move || open.get().then(|| circuit.get_value()).flatten().map(|c| view! {
                <Board editor=Editor::new(c, Mode::ReadOnly) palette=Vec::new() labels t/>
            })}
        </li>
    }
}

/// The reference solution of a chosen level. Students never see this page; the solutions
/// are in the program they download, like the course of every tool, but not shown.
#[component]
fn Solutions(t: &'static Texts) -> impl IntoView {
    let chosen = RwSignal::new(None::<usize>);
    let options = LEVELS
        .iter()
        .enumerate()
        .map(|(i, l)| {
            view! { <option value=i.to_string()>{format!("{}. {}", i + 1, l.title.get(t.fr))}</option> }
        })
        .collect_view();
    view! {
        <Card title=t.solutions_title>
            <p class="small">{t.solutions_help}</p>
            <select aria-label=t.solutions_choose
                on:change=move |ev| chosen.set(event_target_value(&ev).parse().ok())>
                <option value="">{t.solutions_choose}</option>
                {options}
            </select>
            {move || chosen.get().and_then(|i| LEVELS.get(i)).map(|l| view! {
                <p>{l.goal.get(t.fr)} " " <strong>{format!("{} NAND", l.target())}</strong></p>
                <Board editor=Editor::new(l.reference(), Mode::ReadOnly) palette=Vec::new()
                    labels=Labels::Fixed(l.inputs, l.outputs) t/>
            })}
        </Card>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::Attempt;

    #[test]
    fn stuck_levels_rank_by_students_then_failures() {
        let progress = |tries: &[(&str, bool)]| {
            let attempts: Vec<Attempt> = tries
                .iter()
                .map(|(level, solved)| Attempt {
                    level: (*level).into(),
                    solved: *solved,
                    nands: 4,
                    circuit: Circuit::default(),
                    at: 1,
                })
                .collect();
            StudentProgress::from_attempts(&attempts)
        };
        let a = progress(&[("xor", false), ("nand", false), ("nand", false)]);
        let b = progress(&[("xor", false), ("nand", true)]);
        let stuck = stuck_levels(&[&a, &b]);
        assert_eq!(stuck.len(), 2);
        assert_eq!((stuck[0].level, stuck[0].students), (6, 2));
        assert_eq!((stuck[1].level, stuck[1].failures), (1, 2));
    }
}
