//! The teacher's page for one class: the class settings (open lessons, hints, when the
//! solution appears, battles), every student's progress in the lessons and the battles, the
//! exercises where students are stuck, and each student's code with its result.

use crate::api::{ClassData, StudentRow, class_overview, save_settings};
use crate::editor::code_lines;
use crate::preview::Preview;
use crate::progress::StudentProgress;
use crate::settings::CssSettings;
use crate::texts::{Texts, texts};
use crate::widgets::{percent, stars};
use jt_css_engine::battles::BATTLES;
use jt_css_engine::course::{LESSONS, exercise_count};
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ErrorBox, ProgressBar};
use jt_tool_api::{AppError, ClassId, Lang, use_lang};
use leptos::prelude::*;

/// Settings and statistics of the tool for a class.
#[component]
pub fn ClassPage(
    /// The class (the server checks that the teacher owns it).
    class: ClassId,
) -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(move || class, class_overview);
    view! {
        <div class="tool tool-css">
            <h1>{t.stats_title}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { page(class, data.await, t, lang) })}
            </Transition>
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
        {results(data.students, t)}
    }
    .into_any()
}

/// The class settings form.
#[component]
fn SettingsForm(
    class: ClassId,
    settings: RwSignal<CssSettings>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let save = Action::new(move |s: &CssSettings| {
        let s = *s;
        async move {
            match save_settings(class, s).await {
                Ok(s) => {
                    settings.set(s);
                    saved.set(true);
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let edit = move |f: &dyn Fn(&mut CssSettings)| {
        settings.update(|s| f(s));
        saved.set(false);
    };
    let lesson_options = LESSONS
        .iter()
        .enumerate()
        .take(LESSONS.len().saturating_sub(1))
        .map(|(i, l)| {
            let n = i + 1;
            view! {
                <option value=n.to_string() selected=move || settings.with(|s| s.open_lessons.map(usize::from) == Some(n))>
                    {format!("{} {n} · {}", t.settings_up_to, l.title.get(t.fr))}
                </option>
            }
        })
        .collect_view();

    view! {
        <Card title=t.settings_title>
            <form class="web-settings" on:submit=move |ev| {
                ev.prevent_default();
                save.dispatch(settings.get_untracked());
            }>
                <label>
                    {t.settings_lessons}
                    <select on:change=move |ev| {
                        let n = event_target_value(&ev).parse::<u8>().ok();
                        edit(&|s| s.open_lessons = n);
                    }>
                        <option value="all" selected=move || settings.with(|s| s.open_lessons.is_none())>{t.settings_all_lessons}</option>
                        {lesson_options}
                    </select>
                </label>
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.show_hints)
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            edit(&|s| s.show_hints = on);
                        }/>
                    " " {t.settings_hints}
                </label>
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.battles)
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            edit(&|s| s.battles = on);
                        }/>
                    " " {t.settings_battles}
                </label>
                <label>
                    {t.settings_solution}
                    <input type="number" min="0" max=CssSettings::MAX_SOLUTION_AFTER
                        prop:value=move || settings.with(|s| s.solution_after)
                        on:change=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<u8>() { edit(&|s| s.solution_after = n); }
                        }/>
                    <span class="muted small">{t.settings_solution_help}</span>
                </label>
                <div class="actions">
                    <button class="button" type="submit" disabled=move || save.pending().get()>{t.settings_save}</button>
                    {move || saved.get().then(|| view! { <span class="muted">{t.settings_saved}</span> })}
                </div>
                <ErrorBox message=error/>
            </form>
        </Card>
    }
}

/// The students × lessons table, the hard exercises and the selected student's detail.
fn results(students: Vec<StudentRow>, t: &'static Texts) -> AnyView {
    if students.is_empty() {
        return view! { <Card title=t.results_title><p class="muted">{t.no_students}</p></Card> }
            .into_any();
    }
    let selected = RwSignal::new(None::<usize>);
    let struggling = struggling(&students, t);
    let battles = battle_table(&students, t);
    let students = StoredValue::new(students);
    let head = (1..=LESSONS.len())
        .map(|n| view! { <th title=LESSONS[n - 1].title.get(t.fr)>{n}</th> })
        .collect_view();
    let rows = students.with_value(|st| {
        st.iter()
            .enumerate()
            .map(|(i, r)| {
                let cells = LESSONS
                    .iter()
                    .map(|l| {
                        let (done, total) = r.progress.lesson_score(l);
                        let tried = l.exercises.iter().any(|e| r.progress.get(e.id).is_some());
                        view! {
                            <td class="web-cell" class:complete=done == total class:started=tried && done < total>
                                {if tried { format!("{done}/{total}") } else { "·".into() }}
                            </td>
                        }
                    })
                    .collect_view();
                view! {
                    <tr class="clickable" class:selected=move || selected.get() == Some(i)
                        class:inactive=!r.active on:click=move |_| selected.set(Some(i))>
                        <td>{r.name.clone()} <span class="muted small">{format!(" {}", r.username)}</span></td>
                        {cells}
                        <td>{format!("{}/{}", r.progress.passed_count(), exercise_count())}</td>
                        <td>{r.progress.attempts()}</td>
                        <td>{r.progress.last_at().map_or_else(|| t.never.to_string(), format_date)}</td>
                    </tr>
                }
            })
            .collect_view()
    });
    let detail = move || {
        let i = selected.get()?;
        let r = students.with_value(|st| st.get(i).cloned())?;
        Some(view! { <StudentDetail row=r t/> })
    };
    view! {
        <Card title=t.results_title>
            <div class="table-scroll">
                <table class="table web-stats">
                    <thead><tr><th>{t.col_student}</th>{head}<th>{t.col_total}</th><th>{t.col_attempts}</th><th>{t.col_last}</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            <p class="muted small">{t.results_hint}</p>
        </Card>
        {detail}
        {battles}
        {struggling}
    }
    .into_any()
}

/// The students × battles table: the stars won.
fn battle_table(students: &[StudentRow], t: &'static Texts) -> impl IntoView + use<> {
    let head = BATTLES
        .iter()
        .enumerate()
        .map(|(i, b)| view! { <th title=b.title.get(t.fr)>{i + 1}</th> })
        .collect_view();
    let rows = students
        .iter()
        .map(|r| {
            let cells = BATTLES
                .iter()
                .map(|b| {
                    let won = r.progress.battles.get(b.id).map(|s| s.best.stars);
                    view! {
                        <td class="web-cell" class:complete=won == Some(3)
                            class:started=won.is_some_and(|w| w < 3)>
                            {won.map_or_else(|| "·".to_string(), |w| w.to_string())}
                        </td>
                    }
                })
                .collect_view();
            view! {
                <tr class:inactive=!r.active>
                    <td>{r.name.clone()}</td>
                    {cells}
                    <td>{format!("{} ★", r.progress.stars())}</td>
                </tr>
            }
        })
        .collect_view();
    view! {
        <Card title=t.battles_title>
            <div class="table-scroll">
                <table class="table web-stats">
                    <thead><tr><th>{t.col_student}</th>{head}<th>{t.col_total}</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
        </Card>
    }
}

/// One exercise where students are stuck.
#[derive(Debug, Clone, PartialEq)]
pub struct Stuck {
    /// Index of the lesson.
    pub lesson: usize,
    /// The exercise id.
    pub exercise: &'static str,
    /// Students who tried without passing.
    pub students: usize,
    /// Their failed checks, together.
    pub failures: u32,
}

/// The exercises where most students are stuck (tried, not passed), worst first, at most 5.
pub fn stuck_exercises(progress: &[&StudentProgress]) -> Vec<Stuck> {
    let mut out: Vec<Stuck> = LESSONS
        .iter()
        .enumerate()
        .flat_map(|(li, l)| l.exercises.iter().map(move |e| (li, e)))
        .filter_map(|(lesson, e)| {
            let stuck: Vec<u32> = progress
                .iter()
                .filter_map(|p| p.get(e.id))
                .filter(|s| !s.passed)
                .map(|s| s.failures)
                .collect();
            (!stuck.is_empty()).then(|| Stuck {
                lesson,
                exercise: e.id,
                students: stuck.len(),
                failures: stuck.iter().sum(),
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.students
            .cmp(&a.students)
            .then(b.failures.cmp(&a.failures))
    });
    out.truncate(5);
    out
}

fn struggling(students: &[StudentRow], t: &'static Texts) -> impl IntoView + use<> {
    let progress: Vec<&StudentProgress> = students
        .iter()
        .filter(|s| s.active)
        .map(|s| &s.progress)
        .collect();
    let stuck = stuck_exercises(&progress);
    let body = if stuck.is_empty() {
        view! { <p class="muted">{t.struggling_none}</p> }.into_any()
    } else {
        let items = stuck
            .into_iter()
            .filter_map(|s| {
                let (_, ex) = jt_css_engine::course::exercise(s.exercise)?;
                Some(view! {
                    <li>
                        <strong>{format!("{} {} · {}", t.lesson, s.lesson + 1, ex.title.get(t.fr))}</strong>
                        {format!(" — {} {}, {} {}", s.students, t.struggling_stuck, s.failures, t.struggling_failures)}
                    </li>
                })
            })
            .collect_view();
        view! { <ul>{items}</ul> }.into_any()
    };
    view! { <Card title=t.struggling_title>{body}</Card> }
}

/// Every exercise of one student, with their latest code on demand.
#[component]
fn StudentDetail(row: StudentRow, t: &'static Texts) -> impl IntoView {
    let progress = StoredValue::new(row.progress);
    let lessons = LESSONS
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let exercises = l
                .exercises
                .iter()
                .map(|e| {
                    let stats = progress.with_value(|p| p.get(e.id).cloned());
                    let status = match &stats {
                        None => view! { <span class="muted">{format!("○ {}", t.not_tried)}</span> }.into_any(),
                        Some(s) if s.passed => {
                            view! { <span class="web-ok">{format!("✓ {} · {} {}", t.done, s.attempts, t.attempts)}</span> }.into_any()
                        }
                        Some(s) => view! { <span class="web-ko">{format!("✗ {} {}", s.attempts, t.attempts)}</span> }.into_any(),
                    };
                    let code = stats.map(|s| view! { <StudentCode code=s.last_code drawing=e.has_drawing() t/> });
                    view! { <li>{e.title.get(t.fr)} " " {status} " " {code}</li> }
                })
                .collect_view();
            view! {
                <section class="web-detail-lesson">
                    <h3>{format!("{}. {}", i + 1, l.title.get(t.fr))}</h3>
                    <ul>{exercises}</ul>
                </section>
            }
        })
        .collect_view();
    let battles = BATTLES
        .iter()
        .filter_map(|b| {
            let s = progress.with_value(|p| p.battles.get(b.id).cloned())?;
            let score = format!(
                "{} · {} {} · {} {}",
                percent(s.best.similarity, t.fr),
                s.best.chars,
                t.chars,
                s.attempts,
                t.attempts
            );
            Some(view! {
                <li>
                    {b.title.get(t.fr)} " " {stars(s.best.stars)} " " <span class="muted">{score}</span> " "
                    <StudentCode code=s.best_code drawing=true t/>
                </li>
            })
        })
        .collect::<Vec<_>>();
    let battles = (!battles.is_empty()).then(|| {
        view! {
            <section class="web-detail-lesson">
                <h3>{t.tab_battles}</h3>
                <ul>{battles}</ul>
            </section>
        }
    });
    view! {
        <Card title=format!("{} {}", t.detail_title, row.name)>
            <ProgressBar value=progress.with_value(StudentProgress::completion)/>
            {lessons}
            {battles}
        </Card>
    }
}

/// A student's code and its result, on demand. The result is as harmless as in the
/// student's page: see [`crate::preview`].
#[component]
fn StudentCode(code: String, drawing: bool, t: &'static Texts) -> impl IntoView {
    let open = RwSignal::new(false);
    let code = StoredValue::new(code);
    view! {
        <button class="link-button" on:click=move |_| open.update(|o| *o = !*o)>
            {move || if open.get() { t.hide_code } else { t.show_code }}
        </button>
        {move || open.get().then(|| view! {
            <div class="web-work">
                <pre class="web-highlight web-static">{code.with_value(|c| code_lines(c, &[]))}</pre>
                <div class="web-stage">
                    <Preview code=Signal::derive(move || code.get_value()) drawing title=t.result_title/>
                </div>
            </div>
        })}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stuck_exercises_rank_by_students_then_failures() {
        let student = |work: &[(&str, bool)]| {
            let mut p = StudentProgress::default();
            for (exercise, passed) in work {
                p.add_exercise(exercise, *passed, String::new(), 1);
            }
            p
        };
        let a = student(&[("link", false), ("night", false), ("night", false)]);
        let b = student(&[("link", false), ("night", true)]);
        let stuck = stuck_exercises(&[&a, &b]);
        assert_eq!(stuck[0].exercise, "link");
        assert_eq!((stuck[0].students, stuck[0].failures), (2, 2));
        assert_eq!(stuck[1].exercise, "night");
        assert_eq!(stuck[1].students, 1);
        assert_eq!(stuck.len(), 2);
    }
}
