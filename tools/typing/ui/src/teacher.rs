//! The teacher's statistics for one class: a table of every student (current lesson,
//! lessons passed, speed, accuracy, practice time) and, for the selected student, results per
//! lesson, a heat map of the keys they miss most, and every speed test.

use crate::api::{StudentRow, class_stats, student_tests};
use crate::keyboard::Keyboard;
use crate::progress::StudentProgress;
use crate::speed::TestList;
use crate::texts::{Texts, format_duration, lesson_title, star_string, texts, unit_name};
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ProgressBar};
use jt_tool_api::{AppError, ClassId, Lang, UserId, use_lang};
use jt_typing_engine::{BELGIAN_AZERTY, LESSONS, UNITS};
use leptos::prelude::*;
use std::collections::BTreeMap;

/// Dactylo statistics of a class.
#[component]
pub fn ClassStats(
    /// The class to show (the server checks that the teacher owns it).
    class: ClassId,
) -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let rows = Resource::new(move || class, class_stats);
    let selected = RwSignal::new(None::<UserId>);
    // Loaded for the selected student only: a class may have thousands of tests.
    let tests = Resource::new(
        move || selected.get(),
        move |student| async move {
            match student {
                Some(s) => student_tests(class, s).await.map(Some),
                None => Ok(None),
            }
        },
    );
    view! {
        <div class="tool tool-typing">
            <h1>{t.stats_title}</h1>
            <Transition fallback=move || view! { <p class="muted">{t.loading}</p> }>
                {move || Suspend::new(async move { stats_view(rows.await, selected, t, lang) })}
            </Transition>
            <Transition>
                {move || Suspend::new(async move {
                    match tests.await {
                        Ok(Some(list)) => view! {
                            <Card title=t.tests_title><TestList tests=list t/></Card>
                        }.into_any(),
                        Ok(None) => ().into_any(),
                        Err(e) => view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

fn stats_view(
    rows: Result<Vec<StudentRow>, AppError>,
    selected: RwSignal<Option<UserId>>,
    t: &'static Texts,
    lang: Lang,
) -> AnyView {
    let rows = match rows {
        Ok(r) if r.is_empty() => return view! { <p class="muted">{t.no_students}</p> }.into_any(),
        Ok(r) => r,
        Err(e) => return view! { <p class="error-box">{e.message(lang)}</p> }.into_any(),
    };
    let total = LESSONS.len();
    let table_rows = rows
        .iter()
        .map(|r| {
            let id = r.id;
            let p = &r.progress;
            let current = match &p.current {
                Some(id) => jt_typing_engine::lesson_index(id)
                    .map(|n| lesson_title(&LESSONS[n], n + 1, lang))
                    .unwrap_or_default(),
                None => t.finished.to_string(),
            };
            let pct = |v: Option<f64>| v.map_or("—".to_string(), |a| format!("{:.0} %", a * 100.0));
            let num = |v: Option<f64>| v.map_or("—".to_string(), |w| format!("{w:.0}"));
            view! {
                <tr class="clickable" class:selected=move || selected.get() == Some(id)
                    class:inactive=!r.active on:click=move |_| selected.set(Some(id))>
                    <td>{r.name.clone()} <span class="muted small">{format!(" {}", r.username)}</span></td>
                    <td>{current}</td>
                    <td>{format!("{}/{total}", p.passed)} <ProgressBar value=p.passed as f32 / total as f32/></td>
                    <td>{num(p.recent_wpm)}</td>
                    <td>{pct(p.recent_accuracy)}</td>
                    <td>{num(p.best_wpm)}</td>
                    <td>{p.tests.map_or(0, |s| s.count)}</td>
                    <td>{num(p.tests.map(|s| s.best_wpm))}</td>
                    <td>{format_duration(p.practice_ms)}</td>
                    <td>{p.last_at.map_or_else(|| t.never.to_string(), format_date)}</td>
                </tr>
            }
        })
        .collect_view();

    let detail = move || {
        selected
            .get()
            .and_then(|id| rows.iter().find(|r| r.id == id).cloned())
            .map(|r| student_detail(r, t, lang))
    };

    view! {
        <Card>
            <div class="table-scroll"><table class="table typing-stats">
                <thead><tr>
                    <th>{t.col_student}</th><th>{t.col_current}</th><th>{t.col_passed}</th>
                    <th>{t.col_wpm}</th><th>{t.col_accuracy}</th><th>{t.col_best}</th>
                    <th>{t.col_tests}</th><th>{t.col_test_best}</th>
                    <th>{t.col_time}</th><th>{t.col_last}</th>
                </tr></thead>
                <tbody>{table_rows}</tbody>
            </table></div>
            <p class="muted small">{t.recent_note} " " {t.click_hint}</p>
        </Card>
        {detail}
    }
    .into_any()
}

/// Results per lesson and missed keys of one student.
fn student_detail(r: StudentRow, t: &'static Texts, lang: Lang) -> impl IntoView {
    let p = r.progress;
    let lessons = UNITS
        .iter()
        .map(|u| {
            let rows = LESSONS
                .iter()
                .enumerate()
                .filter(|(_, l)| l.unit == u.id)
                .filter_map(|(i, l)| {
                    let best = p.lessons.get(l.id)?;
                    Some(view! {
                        <tr>
                            <td>{lesson_title(l, i + 1, lang)}</td>
                            <td class="stars">{star_string(best.stars)}</td>
                            <td>{format!("{:.0}", best.wpm)}</td>
                            <td>{format!("{:.0} %", best.accuracy * 100.0)}</td>
                            <td>{best.attempts}</td>
                        </tr>
                    })
                })
                .collect::<Vec<_>>();
            (!rows.is_empty()).then(|| {
                view! {
                    <tr class="unit-row"><th colspan="5">{unit_name(u.id, lang)}</th></tr>
                    {rows}
                }
            })
        })
        .collect_view();
    view! {
        <Card title=format!("{} {}", t.detail_title, r.name)>
            <div class="typing-detail">
                <table class="table">
                    <thead><tr>
                        <th>{t.col_lesson}</th><th>{t.col_stars}</th><th>{t.col_best}</th>
                        <th>{t.col_accuracy}</th><th>{t.col_attempts}</th>
                    </tr></thead>
                    <tbody>{lessons}</tbody>
                </table>
                <div>
                    <h3>{t.missed_title}</h3>
                    {missed_view(&p, t)}
                </div>
            </div>
        </Card>
    }
}

fn missed_view(p: &StudentProgress, t: &'static Texts) -> AnyView {
    let top = p.most_missed(8);
    if top.is_empty() {
        return view! { <p class="muted">{t.missed_none}</p> }.into_any();
    }
    // Heat per physical key (an accented letter counts on its final key).
    let mut heat: BTreeMap<usize, f32> = BTreeMap::new();
    for (ch, n) in &p.missed {
        if let Some(k) = BELGIAN_AZERTY.key_of(*ch) {
            *heat.entry(k).or_default() += *n as f32;
        }
    }
    let hottest = heat.values().copied().fold(1.0, f32::max);
    heat.values_mut().for_each(|v| *v /= hottest);
    let list = top
        .into_iter()
        .map(|(ch, n)| {
            let label = if ch == ' ' {
                t.space.to_string()
            } else {
                ch.to_string()
            };
            view! { <li><kbd>{label}</kbd> " " {n}</li> }
        })
        .collect_view();
    view! {
        <ul class="missed-list">{list}</ul>
        <Keyboard highlight=Signal::stored(Vec::new()) heat/>
    }
    .into_any()
}
