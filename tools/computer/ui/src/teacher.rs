//! The teacher's page for one class: settings, every student's stars, what the class finds
//! difficult, and the details of a student.

use crate::api::{ClassData, StudentRow, class_overview, save_computer_settings};
use crate::progress::StudentProgress;
use crate::result::stars;
use crate::settings::ComputerSettings;
use crate::texts as t;
use jt_computer_engine::{ACTIVITIES, Chapter, subject_name};
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ErrorBox, ProgressBar};
use jt_tool_api::{AppError, ClassId, Lang, UserId, use_lang};
use leptos::prelude::*;
use std::collections::BTreeMap;

/// Notions listed as difficult.
const HARDEST: usize = 12;

/// Settings and statistics of the tool for a class.
#[component]
pub fn ClassPage(
    /// The class (the server checks that the teacher owns it).
    class: ClassId,
) -> impl IntoView {
    let lang = use_lang();
    let fr = lang == Lang::Fr;
    let data = Resource::new(move || class, class_overview);
    view! {
        <div class="tool tool-computer">
            <h1>{t::STATS_TITLE.get(fr)}</h1>
            <Transition fallback=move || view! { <p class="muted">{t::LOADING.get(fr)}</p> }>
                {move || Suspend::new(async move { page(class, data.await, lang) })}
            </Transition>
            <Card title=t::ABOUT.get(fr)><p class="small">{t::ABOUT_TEXT.get(fr)}</p></Card>
        </div>
    }
}

fn page(class: ClassId, data: Result<ClassData, AppError>, lang: Lang) -> AnyView {
    match data {
        Ok(d) => view! {
            <SettingsForm class initial=d.settings lang/>
            <Results students=d.students fr=lang == Lang::Fr/>
        }
        .into_any(),
        Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    }
}

#[component]
fn SettingsForm(class: ClassId, initial: ComputerSettings, lang: Lang) -> impl IntoView {
    let fr = lang == Lang::Fr;
    let settings = RwSignal::new(initial);
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let save = Action::new(move |s: &ComputerSettings| {
        let s = s.clone();
        async move {
            match save_computer_settings(class, s).await {
                Ok(s) => {
                    settings.set(s);
                    saved.set(true);
                    error.set(None);
                }
                Err(e) => error.set(Some(e.message(lang))),
            }
        }
    });
    let change = move |f: &dyn Fn(&mut ComputerSettings)| {
        settings.update(|s| f(s));
        saved.set(false);
    };
    let chapters = Chapter::ALL
        .into_iter()
        .map(|c| {
            view! {
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.chapter_open(c))
                        on:change=move |ev| {
                            let open = event_target_checked(&ev);
                            change(&|s| {
                                s.closed.retain(|x| *x != c);
                                if !open {
                                    s.closed.push(c);
                                }
                            });
                        }/>
                    " " {c.title().get(fr)}
                </label>
            }
        })
        .collect_view();
    view! {
        <Card title=t::SETTINGS_TITLE.get(fr)>
            <form class="pc-settings" on:submit=move |ev| {
                ev.prevent_default();
                save.dispatch(settings.get_untracked());
            }>
                <fieldset><legend>{t::SETTINGS_OPEN.get(fr)}</legend>{chapters}</fieldset>
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.in_order)
                        on:change=move |ev| { let on = event_target_checked(&ev); change(&|s| s.in_order = on); }/>
                    " " {t::SETTINGS_ORDER.get(fr)}
                </label>
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.show_help)
                        on:change=move |ev| { let on = event_target_checked(&ev); change(&|s| s.show_help = on); }/>
                    " " {t::SETTINGS_HELP.get(fr)}
                </label>
                <div class="actions">
                    <button class="button" type="submit" disabled=move || save.pending().get()>{t::SAVE.get(fr)}</button>
                    {move || saved.get().then(|| view! { <span class="muted" role="status">{t::SETTINGS_SAVED.get(fr)}</span> })}
                </div>
                <ErrorBox message=error/>
            </form>
        </Card>
    }
}

fn minutes(ms: u64) -> String {
    format!("{} min", ms.div_ceil(60_000))
}

#[component]
fn Results(students: Vec<StudentRow>, fr: bool) -> impl IntoView {
    if students.is_empty() {
        return view! { <Card title=t::RESULTS.get(fr)><p class="muted">{t::NO_STUDENTS.get(fr)}</p></Card> }
            .into_any();
    }
    let selected = RwSignal::new(None::<UserId>);
    let hardest = class_hardest(students.iter().filter(|s| s.active).map(|s| &s.progress));
    let head = Chapter::ALL
        .into_iter()
        .map(|c| view! { <th>{c.title().get(fr)}</th> })
        .collect_view();
    let rows = students
        .iter()
        .map(|s| {
            let id = s.id;
            let p = &s.progress;
            let cells = Chapter::ALL
                .into_iter()
                .map(|c| {
                    let (won, all) = p.chapter(c);
                    view! { <td class:complete=won == all class:muted=won == 0>{format!("{won}/{all}")}</td> }
                })
                .collect_view();
            view! {
                <tr class="clickable" class:selected=move || selected.get() == Some(id) class:inactive=!s.active
                    on:click=move |_| selected.set(Some(id))>
                    <td><button class="link-button">{s.name.clone()}</button> <span class="muted small">{format!(" {}", s.username)}</span></td>
                    {cells}
                    <td>{format!("{}/{}", p.done(), ACTIVITIES.len())}</td>
                    <td>{minutes(p.time_ms)}</td>
                    <td>{p.last_at.map_or_else(|| t::NEVER.get(fr).to_string(), format_date)}</td>
                </tr>
            }
        })
        .collect_view();
    let students = StoredValue::new(students);
    let detail = move || {
        let id = selected.get()?;
        students.with_value(|all| {
            all.iter()
                .find(|s| s.id == id)
                .map(|s| view! { <Detail name=s.name.clone() progress=s.progress.clone() fr/> })
        })
    };
    let hard = if hardest.is_empty() {
        view! { <p class="muted">{t::HARDEST_NONE.get(fr)}</p> }.into_any()
    } else {
        let items = hardest
            .into_iter()
            .filter_map(|(id, students, mistakes)| {
                let name = subject_name(&id)?;
                Some(view! {
                    <li><strong>{name.get(fr)}</strong>
                        <span class="muted">{format!(" — {mistakes} {} · {students} {}", t::MISTAKES.get(fr), t::STUDENTS.get(fr))}</span></li>
                })
            })
            .collect_view();
        view! { <ol>{items}</ol> }.into_any()
    };
    view! {
        <Card title=t::RESULTS.get(fr)>
            <div class="table-scroll">
                <table class="table">
                    <thead><tr><th>{t::COL_STUDENT.get(fr)}</th>{head}<th>{t::COL_DONE.get(fr)}</th><th>{t::COL_TIME.get(fr)}</th><th>{t::COL_LAST.get(fr)}</th></tr></thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            <p class="muted small">{t::RESULTS_HINT.get(fr)}</p>
        </Card>
        {detail}
        <Card title=t::HARDEST.get(fr)>{hard}</Card>
    }
    .into_any()
}

/// What the class misses: subject, number of students, number of mistakes. What troubles
/// most students comes first.
pub fn class_hardest<'a>(
    progress: impl Iterator<Item = &'a StudentProgress>,
) -> Vec<(String, usize, u32)> {
    let mut all: BTreeMap<&str, (usize, u32)> = BTreeMap::new();
    for p in progress {
        for (id, n) in &p.missed {
            let e = all.entry(id).or_default();
            e.0 += 1;
            e.1 += n;
        }
    }
    let mut out: Vec<_> = all
        .into_iter()
        .map(|(id, (students, mistakes))| (id.to_string(), students, mistakes))
        .collect();
    out.sort_by_key(|(_, students, mistakes)| std::cmp::Reverse((*students, *mistakes)));
    out.truncate(HARDEST);
    out
}

/// A student's results exercise by exercise, and what they miss.
#[component]
fn Detail(name: String, progress: StudentProgress, fr: bool) -> impl IntoView {
    let chapters = Chapter::ALL
        .into_iter()
        .map(|c| {
            let items = ACTIVITIES
                .iter()
                .filter(|a| a.chapter == c)
                .map(|a| {
                    let s = progress.exercises.get(a.id).cloned().unwrap_or_default();
                    let tries = (s.attempts > 0)
                        .then(|| format!(" {} {}", s.attempts, t::ATTEMPTS.get(fr)));
                    view! {
                        <li class:muted=s.attempts == 0><span class="pc-stars-small" class:none=s.stars == 0>{stars(s.stars)}</span>
                            " " {a.title.get(fr)} <span class="muted small">{tries}</span></li>
                    }
                })
                .collect_view();
            view! { <div><h3>{c.title().get(fr)}</h3><ul>{items}</ul></div> }
        })
        .collect_view();
    let missed: Vec<_> = progress
        .hardest(HARDEST)
        .into_iter()
        .filter_map(|(id, n)| Some(format!("{} (×{n})", subject_name(id)?.get(fr))))
        .collect();
    view! {
        <Card title=format!("{} {name}", t::DETAIL.get(fr))>
            <ProgressBar value=progress.completion()/>
            <div class="pc-detail">{chapters}</div>
            {(!missed.is_empty()).then(|| view! { <p><strong>{t::TO_REVIEW.get(fr)}</strong> " " {missed.join(", ")}</p> })}
        </Card>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_troubles_most_students_comes_first() {
        let p = |missed: &[&str]| {
            let mut p = StudentProgress::default();
            for m in missed {
                p.add("desk-locate", 1, &[(*m).to_string()]);
            }
            p
        };
        let all = [
            p(&["tower", "tower", "tower"]),
            p(&["router"]),
            p(&["router"]),
        ];
        assert_eq!(
            class_hardest(all.iter()),
            [("router".to_string(), 2, 2), ("tower".to_string(), 1, 3)]
        );
    }
}
