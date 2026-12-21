//! The teacher's page for one class: the class settings (games offered, speed, session
//! length, spoken letters), every student's best level per game, and the progress of the
//! selected student.

use crate::api::{ClassData, StudentRow, class_overview, save_settings};
use crate::pages::Sparkline;
use crate::texts::{
    Texts, colon, format_duration, game_icon, game_name, level_label, speed_name, texts,
};
use jt_memory_engine::{GameId, MemorySettings, Speed};
use jt_tool_api::i18n::format_date;
use jt_tool_api::ui::{Card, ErrorBox};
use jt_tool_api::{AppError, ClassId, Lang, use_lang};
use leptos::prelude::*;

/// Settings and statistics of the trainer for a class.
#[component]
pub fn ClassPage(
    /// The class (the server checks that the teacher owns it).
    class: ClassId,
) -> impl IntoView {
    let lang = use_lang();
    let t = texts(lang);
    let data = Resource::new(move || class, class_overview);
    view! {
        <div class="tool tool-memory">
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
        {results(data.students, settings, t, lang)}
    }
    .into_any()
}

/// The class settings form.
#[component]
fn SettingsForm(
    class: ClassId,
    settings: RwSignal<MemorySettings>,
    t: &'static Texts,
    lang: Lang,
) -> impl IntoView {
    let saved = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let save = Action::new(move |s: &MemorySettings| {
        let s = s.clone();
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
    let edit = move |f: &dyn Fn(&mut MemorySettings)| {
        settings.update(|s| f(s));
        saved.set(false);
    };

    let games = GameId::ALL
        .into_iter()
        .map(|game| {
            view! {
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.allows(game))
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            edit(&|s| {
                                s.games.retain(|g| *g != game);
                                if on { s.games.push(game); }
                            });
                        }/>
                    " " {game_icon(game)} " " {game_name(game, lang)}
                </label>
            }
        })
        .collect_view();
    let speeds = [Speed::Slow, Speed::Normal, Speed::Fast]
        .into_iter()
        .map(|sp| {
            let value = match sp {
                Speed::Slow => "slow",
                Speed::Normal => "normal",
                Speed::Fast => "fast",
            };
            view! {
                <option value=value selected=move || settings.with(|s| s.speed == sp)>{speed_name(sp, lang)}</option>
            }
        })
        .collect_view();

    view! {
        <Card title=t.settings_title>
            <form class="memory-settings" on:submit=move |ev| {
                ev.prevent_default();
                save.dispatch(settings.get_untracked());
            }>
                <fieldset>
                    <legend>{t.settings_games}</legend>
                    <div class="memory-settings-games">{games}</div>
                </fieldset>
                <label>
                    {t.settings_speed}
                    <select on:change=move |ev| {
                        let sp = match event_target_value(&ev).as_str() {
                            "slow" => Speed::Slow,
                            "fast" => Speed::Fast,
                            _ => Speed::Normal,
                        };
                        edit(&|s| s.speed = sp);
                    }>{speeds}</select>
                </label>
                <label>
                    {t.settings_trials}
                    <input type="number" min=*MemorySettings::TRIALS.start() max=*MemorySettings::TRIALS.end()
                        prop:value=move || settings.with(|s| s.trials)
                        on:change=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<u8>() { edit(&|s| s.trials = n); }
                        }/>
                </label>
                <label>
                    {t.settings_blocks}
                    <input type="number" min=*MemorySettings::BLOCKS.start() max=*MemorySettings::BLOCKS.end()
                        prop:value=move || settings.with(|s| s.nback_blocks)
                        on:change=move |ev| {
                            if let Ok(n) = event_target_value(&ev).parse::<u8>() { edit(&|s| s.nback_blocks = n); }
                        }/>
                </label>
                <label class="checkbox">
                    <input type="checkbox" prop:checked=move || settings.with(|s| s.speak_letters)
                        on:change=move |ev| {
                            let on = event_target_checked(&ev);
                            edit(&|s| s.speak_letters = on);
                        }/>
                    " " {t.settings_speak}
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

/// The students × games table and the selected student's detail.
fn results(
    students: Vec<StudentRow>,
    settings: RwSignal<MemorySettings>,
    t: &'static Texts,
    lang: Lang,
) -> AnyView {
    if students.is_empty() {
        return view! { <Card title=t.results_title><p class="muted">{t.no_students}</p></Card> }
            .into_any();
    }
    let selected = RwSignal::new(None::<usize>);
    let students = StoredValue::new(students);

    let table = move || {
        // Columns: the games the class plays, plus any game a student played before.
        let games: Vec<GameId> = GameId::ALL
            .into_iter()
            .filter(|g| {
                settings.with(|s| s.allows(*g))
                    || students.with_value(|st| st.iter().any(|r| r.progress.games.contains_key(g)))
            })
            .collect();
        let head = games
            .iter()
            .map(|g| view! { <th title=game_name(*g, lang)>{game_icon(*g)}</th> })
            .collect_view();
        let rows = students.with_value(|st| {
            st.iter()
                .enumerate()
                .map(|(i, r)| {
                    let cells = games
                        .iter()
                        .map(|g| match r.progress.games.get(g) {
                            Some(s) => view! {
                                <td>{s.best_level} <span class="muted small">{format!(" ({})", s.sessions)}</span></td>
                            }
                            .into_any(),
                            None => view! { <td class="muted">"—"</td> }.into_any(),
                        })
                        .collect_view();
                    view! {
                        <tr class="clickable" class:selected=move || selected.get() == Some(i)
                            class:inactive=!r.active on:click=move |_| selected.set(Some(i))>
                            <td>{r.name.clone()} <span class="muted small">{format!(" {}", r.username)}</span></td>
                            {cells}
                            <td>{format_duration(r.progress.practice_ms())}</td>
                            <td>{r.progress.last_at().map_or_else(|| t.never.to_string(), format_date)}</td>
                        </tr>
                    }
                })
                .collect_view()
        });
        view! {
            <table class="table memory-stats">
                <thead><tr><th>{t.col_student}</th>{head}<th>{t.col_time}</th><th>{t.col_last}</th></tr></thead>
                <tbody>{rows}</tbody>
            </table>
        }
    };

    let detail = move || {
        let i = selected.get()?;
        let r = students.with_value(|st| st.get(i).cloned())?;
        Some(student_detail(r, t, lang))
    };

    view! {
        <Card title=t.results_title>
            {table}
            <p class="muted small">{t.results_hint}</p>
        </Card>
        {detail}
    }
    .into_any()
}

fn student_detail(r: StudentRow, t: &'static Texts, lang: Lang) -> impl IntoView {
    let games = r
        .progress
        .games
        .iter()
        .map(|(game, s)| {
            view! {
                <section class="memory-detail-game">
                    <h3>{game_icon(*game)} " " {game_name(*game, lang)}</h3>
                    <p class="small">
                        {format!("{}{} {}", t.best, colon(lang), level_label(*game, s.best_level, lang))}
                        {format!(" · {}{} {}", t.detail_first, colon(lang), level_label(*game, s.first_best, lang))}
                        {format!(" · {} {}", s.sessions, t.sessions)}
                        {format!(" · {}", format_duration(s.practice_ms))}
                    </p>
                    <Sparkline values=s.history.iter().map(|(_, v)| *v).collect() label=t.history/>
                </section>
            }
        })
        .collect_view();
    view! {
        <Card title=format!("{} {}", t.detail_title, r.name)>
            <div class="memory-detail">{games}</div>
        </Card>
    }
}
