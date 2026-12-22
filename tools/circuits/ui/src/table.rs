//! The table of a level's tests: what is wanted, and what the last check obtained.

use crate::editor::Editor;
use crate::texts::Texts;
use jt_circuits_engine::check::{FULL_TABLE, Row, press, replay, rows};
use jt_circuits_engine::levels::Tests;
use jt_circuits_engine::{Level, PartKind, Pin, Report};
use leptos::prelude::*;

fn bit(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

/// The tests of a level. Clicking a row puts the circuit in that situation.
#[component]
pub fn TestTable(
    /// The level.
    level: &'static Level,
    /// The design.
    editor: Editor,
    /// The last check, if the wires have not changed since.
    #[prop(into)]
    report: Signal<Option<Report>>,
    /// The element around the board, brought into view when a row is clicked.
    board: NodeRef<leptos::html::Div>,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let all = rows(level);
    let total = all.len();
    let sequence = matches!(level.tests, Tests::Steps(_));
    let short = total <= FULL_TABLE;
    let all = StoredValue::new(all);

    // Whether the switches are in the position of a row (truth tables only: in a sequence,
    // the same position comes back several times).
    let current = move |inputs: &[bool]| {
        !sequence
            && editor.circuit.with(|c| {
                editor.sim.with(|s| {
                    c.of_kind(PartKind::Switch)
                        .map(|p| s.output(Pin { part: p.id, pin: 0 }))
                        .eq(inputs.iter().copied())
                })
            })
    };

    let row = move |r: Row| {
        let index = r.index;
        let ran = r.got.is_some();
        let ok = r.ok();
        let inputs = StoredValue::new(r.inputs.clone());
        let show = move |_| {
            if let Some(el) = board.get_untracked() {
                el.scroll_into_view();
            }
            editor.circuit.with_untracked(|c| {
                if sequence {
                    editor.sim.set(replay(level, c, index));
                } else {
                    inputs.with_value(|i| {
                        editor.sim.update(|s| {
                            press(s, c, i);
                        });
                    });
                }
            });
        };
        let ins = r
            .inputs
            .iter()
            .map(|b| view! { <td class:one=*b>{bit(*b)}</td> })
            .collect_view();
        let outs = r
            .expected
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let got = r.got.as_ref().and_then(|g| g.get(i).copied());
                let wrong = matches!((e, got), (Some(e), Some(g)) if *e != g);
                let text = e.map_or("–", bit);
                let obtained = wrong
                    .then(|| got.map(|g| view! { <span class="got">{format!(" {} {}", t.got, bit(g))}</span> }));
                view! { <td class="out" class:one=*e == Some(true) class:wrong=wrong>{text}{obtained}</td> }
            })
            .collect_view();
        let mark = match (ran, ok) {
            (false, _) => "",
            (_, true) => "✓",
            (_, false) => "✗",
        };
        view! {
            <tr class:ok=ran && ok class:ko=ran && !ok class:current=move || inputs.with_value(|i| current(i))>
                <td class="step">
                    <button class="link-button" on:click=show title=t.show_row>
                        {if sequence { (index + 1).to_string() } else { "▸".to_string() }}
                    </button>
                </td>
                {ins} {outs}
                <td class="mark">{mark}</td>
            </tr>
        }
    };

    let table = move |list: Vec<Row>| {
        let ins = level
            .inputs
            .iter()
            .map(|n| view! { <th>{*n}</th> })
            .collect_view();
        let outs = level
            .outputs
            .iter()
            .map(|n| view! { <th class="out">{*n}</th> })
            .collect_view();
        view! {
            <div class="table-scroll">
                <table class="circuit-table">
                    <thead><tr><th></th>{ins}{outs}<th></th></tr></thead>
                    <tbody>{list.into_iter().map(row).collect_view()}</tbody>
                </table>
            </div>
        }
    };

    view! {
        <p class="muted small">
            {if sequence { t.steps_help } else if short { t.table_help } else { t.long_help }}
        </p>
        {move || {
            let r = report.get();
            if short {
                let list = r.map_or_else(|| all.get_value(), |r| r.rows);
                return table(list).into_any();
            }
            match r {
                None => view! { <p><strong>{total}</strong> " " {t.long_total}</p> }.into_any(),
                Some(r) => view! {
                    <p><strong>{format!("{}/{}", r.right, r.total)}</strong> " " {t.long_right}</p>
                    {(!r.rows.is_empty()).then(|| view! { <p class="small">{t.long_failing}</p> {table(r.rows)} })}
                }.into_any(),
            }
        }}
    }
}
