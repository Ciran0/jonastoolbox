//! The board: an SVG drawing of the design, and the pointer and keyboard handling.
//!
//! The drawing is rebuilt whenever the design or its signals change, so event handlers are
//! only on the `<svg>` itself: a drag survives the redraw of the part being dragged. What
//! is under the pointer is computed by `jt_circuits_engine::geometry`, which also gives the
//! positions used for drawing.

use crate::editor::{Editor, Mode, Selection};
use crate::texts::{Texts, part_name};
use jt_circuits_engine::geometry::{self, BOARD_H, BOARD_W, GRID, Hit, Point};
use jt_circuits_engine::{Circuit, Component, PartKind, Pin, Sim};
use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;

/// Names of the switches and lamps, in their order in the design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Labels {
    /// The names given by a level.
    Fixed(&'static [&'static str], &'static [&'static str]),
    /// A, B, C… for switches and 1, 2, 3… for lamps (sandbox).
    Numbered,
}

impl Labels {
    fn get(self, kind: PartKind, index: usize) -> String {
        match (self, kind) {
            (Self::Fixed(i, _), PartKind::Switch) => {
                i.get(index).copied().unwrap_or_default().to_string()
            }
            (Self::Fixed(_, o), _) => o.get(index).copied().unwrap_or_default().to_string(),
            (Self::Numbered, PartKind::Switch) => {
                let letter = char::from(b'A' + (index % 26) as u8);
                match index / 26 {
                    0 => letter.to_string(),
                    n => format!("{letter}{n}"),
                }
            }
            (Self::Numbered, _) => (index + 1).to_string(),
        }
    }
}

/// The part of the board shown: top-left corner and zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
struct View {
    x: f64,
    y: f64,
    zoom: f64,
}

impl View {
    const HOME: Self = Self {
        x: 0.0,
        y: 0.0,
        zoom: 1.0,
    };

    fn size(self) -> (f64, f64) {
        (
            f64::from(BOARD_W) / self.zoom,
            f64::from(BOARD_H) / self.zoom,
        )
    }

    fn center(self) -> Point {
        let (w, h) = self.size();
        (self.x + w / 2.0, self.y + h / 2.0)
    }

    fn zoomed(self, factor: f64) -> Self {
        let (cx, cy) = self.center();
        let mut v = Self {
            zoom: (self.zoom * factor).clamp(0.3, 2.5),
            ..self
        };
        let (w, h) = v.size();
        (v.x, v.y) = (cx - w / 2.0, cy - h / 2.0);
        v
    }

    /// A view of the whole design; the home view when everything is already in it.
    fn fit(c: &Circuit) -> Self {
        let Some((x, y, w, h)) = geometry::bounds(c) else {
            return Self::HOME;
        };
        if x >= 0 && y >= 0 && x + w <= BOARD_W && y + h <= BOARD_H {
            return Self::HOME;
        }
        // Room for the names of switches and lamps.
        const MARGIN: f64 = 50.0;
        let (w, h) = (f64::from(w) + 2.0 * MARGIN, f64::from(h) + 2.0 * MARGIN);
        let zoom = (f64::from(BOARD_W) / w)
            .min(f64::from(BOARD_H) / h)
            .clamp(0.3, 1.0);
        let mut v = Self {
            x: 0.0,
            y: 0.0,
            zoom,
        };
        let (vw, vh) = v.size();
        v.x = f64::from(x) - MARGIN - (vw - w) / 2.0;
        v.y = f64::from(y) - MARGIN - (vh - h) / 2.0;
        v
    }
}

/// What the pointer is doing.
#[derive(Debug, Clone, PartialEq)]
enum Drag {
    None,
    /// Moving a part held at `grab` from its corner; `before` is the design to undo to.
    Part {
        id: u32,
        grab: Point,
        start: Point,
        moved: bool,
        before: Circuit,
    },
    /// Drawing a wire from a pin. `detach`: the input the wire was pulled from. When the
    /// pin was only clicked, `held` is false and the next click ends the wire.
    Wire {
        from: Hit,
        detach: Option<Pin>,
        start: Point,
        at: Point,
        held: bool,
    },
    /// Moving the view.
    Pan {
        start: Point,
        view: View,
    },
}

/// Movement under this many board units is a click, not a drag.
const CLICK: f64 = 5.0;

fn far(a: Point, b: Point) -> bool {
    (a.0 - b.0).hypot(a.1 - b.1) > CLICK
}

/// The wire between two pins, if one is an output and the other an input.
fn link(a: Hit, b: Hit) -> Option<(Pin, Pin)> {
    match (a, b) {
        (Hit::Output(from), Hit::Input(to)) | (Hit::Input(to), Hit::Output(from)) => {
            Some((from, to))
        }
        _ => None,
    }
}

/// The board with its palette and buttons.
#[component]
pub fn Board(
    /// The design.
    editor: Editor,
    /// The parts that can be added.
    palette: Vec<PartKind>,
    /// Names of the switches and lamps.
    labels: Labels,
    /// Interface texts.
    t: &'static Texts,
) -> impl IntoView {
    let view = RwSignal::new(editor.circuit.with_untracked(View::fit));
    let drag = RwSignal::new(Drag::None);
    let svg = NodeRef::<leptos::svg::Svg>::new();
    let editable = editor.mode != Mode::ReadOnly;

    // Pointer position → board position. In fractions of the screen for panning, since the
    // board then moves under the pointer.
    let fraction = move |ev: &PointerEvent| -> Point {
        let Some(el) = svg.get_untracked() else {
            return (0.0, 0.0);
        };
        let r = el.get_bounding_client_rect();
        (
            (f64::from(ev.client_x()) - r.left()) / r.width().max(1.0),
            (f64::from(ev.client_y()) - r.top()) / r.height().max(1.0),
        )
    };
    let position = move |ev: &PointerEvent| -> Point {
        let (fx, fy) = fraction(ev);
        let v = view.get_untracked();
        let (w, h) = v.size();
        (v.x + fx * w, v.y + fy * h)
    };

    let finish_wire = move |from: Hit, detach: Option<Pin>, at: Point| {
        let target = editor
            .circuit
            .with_untracked(|c| geometry::pin_near(c, at))
            .and_then(|hit| link(from, hit));
        editor.edit(|c| {
            if let Some(old) = detach {
                c.disconnect(old);
            }
            if let Some((from, to)) = target {
                c.connect(from, to);
            }
        });
        target.is_some()
    };

    let down = move |ev: PointerEvent| {
        if ev.button() != 0 || !ev.is_primary() {
            return;
        }
        let at = position(&ev);
        if let Some(el) = svg.get_untracked() {
            // Keeps receiving the drag when the pointer leaves the board. Failing only
            // makes the drag stop at the edge.
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
        // Second click of a wire drawn in two clicks.
        if let Drag::Wire {
            from,
            detach,
            held: false,
            ..
        } = drag.get_untracked()
        {
            drag.set(Drag::None);
            if finish_wire(from, detach, at) {
                return;
            }
        }
        let hit = editor.circuit.with_untracked(|c| geometry::hit(c, at));
        let start_wire = |from, detach| Drag::Wire {
            from,
            detach,
            start: at,
            at,
            held: true,
        };
        let next = match hit {
            Some(h @ Hit::Output(_)) if editable => start_wire(h, None),
            Some(h @ Hit::Input(to)) if editable => {
                // Pulling on a connected input unplugs its wire.
                let source = editor
                    .circuit
                    .with_untracked(|c| c.wires.iter().find(|w| w.to == to).map(|w| w.from));
                match source {
                    Some(from) => start_wire(Hit::Output(from), Some(to)),
                    None => start_wire(h, None),
                }
            }
            Some(
                Hit::Output(Pin { part: id, .. })
                | Hit::Input(Pin { part: id, .. })
                | Hit::Part(id),
            ) => {
                editor.selection.set(Some(Selection::Part(id)));
                editor.circuit.with_untracked(|c| {
                    c.part(id).map_or(Drag::None, |p| Drag::Part {
                        id,
                        grab: (at.0 - f64::from(p.x), at.1 - f64::from(p.y)),
                        start: at,
                        moved: false,
                        before: c.clone(),
                    })
                })
            }
            Some(Hit::Wire(to)) => {
                editor.selection.set(Some(Selection::Wire(to)));
                Drag::None
            }
            None => {
                editor.selection.set(None);
                Drag::Pan {
                    start: fraction(&ev),
                    view: view.get_untracked(),
                }
            }
        };
        drag.set(next);
    };

    let moved = move |ev: PointerEvent| {
        let now = position(&ev);
        match drag.get_untracked() {
            Drag::None => {}
            Drag::Part {
                id,
                grab,
                start,
                moved,
                before,
            } => {
                if !editable || (!moved && !far(start, now)) {
                    return;
                }
                editor.drag_to(
                    id,
                    geometry::snap(now.0 - grab.0),
                    geometry::snap(now.1 - grab.1),
                );
                if !moved {
                    drag.set(Drag::Part {
                        id,
                        grab,
                        start,
                        moved: true,
                        before,
                    });
                }
            }
            Drag::Wire { .. } => drag.update(|d| {
                if let Drag::Wire { at, .. } = d {
                    *at = now;
                }
            }),
            Drag::Pan { start, view: v } => {
                let (fx, fy) = fraction(&ev);
                let (w, h) = v.size();
                view.set(View {
                    x: v.x - (fx - start.0) * w,
                    y: v.y - (fy - start.1) * h,
                    ..v
                });
            }
        }
    };

    let up = move |ev: PointerEvent| {
        let now = position(&ev);
        match drag.get_untracked() {
            Drag::Part {
                id, moved, before, ..
            } => {
                drag.set(Drag::None);
                let is_switch = editor
                    .circuit
                    .with_untracked(|c| c.part(id).is_some_and(|p| p.kind == PartKind::Switch));
                if moved {
                    editor.committed(before);
                } else if is_switch {
                    editor.toggle(id);
                }
            }
            Drag::Wire {
                from,
                detach,
                start,
                held: true,
                ..
            } => {
                if far(start, now) {
                    drag.set(Drag::None);
                    finish_wire(from, detach, now);
                } else if let Some(to) = detach {
                    // A click on a connected input selects its wire.
                    drag.set(Drag::None);
                    editor.selection.set(Some(Selection::Wire(to)));
                } else {
                    // A click on a pin: the wire follows the pointer until the next click.
                    drag.update(|d| {
                        if let Drag::Wire { held, .. } = d {
                            *held = false;
                        }
                    });
                }
            }
            Drag::Pan { .. } => drag.set(Drag::None),
            Drag::Wire { .. } | Drag::None => {}
        }
    };

    // The browser took the pointer over (a system gesture): put everything back.
    let cancel = move |_: PointerEvent| {
        if let Drag::Part { before, .. } = drag.get_untracked() {
            editor.circuit.set(before);
        }
        drag.set(Drag::None);
    };

    let key = move |ev: KeyboardEvent| {
        let command = ev.ctrl_key() || ev.meta_key();
        let nudge = |dx: i32, dy: i32| {
            if let Some(Selection::Part(id)) = editor.selection.get_untracked() {
                editor.edit(|c| {
                    if let Some(p) = c.part(id).copied() {
                        c.move_to(id, p.x + dx * GRID, p.y + dy * GRID);
                    }
                });
            }
        };
        match ev.key().as_str() {
            "Delete" | "Backspace" => editor.delete_selected(),
            "Escape" => {
                // A held drag ends with the pointer; this cancels a wire in two clicks.
                if matches!(drag.get_untracked(), Drag::Wire { .. }) {
                    drag.set(Drag::None);
                }
                editor.selection.set(None);
            }
            "z" | "Z" if command && ev.shift_key() => editor.redo(),
            "z" | "Z" if command => editor.undo(),
            "y" | "Y" if command => editor.redo(),
            "ArrowLeft" => nudge(-1, 0),
            "ArrowRight" => nudge(1, 0),
            "ArrowUp" => nudge(0, -1),
            "ArrowDown" => nudge(0, 1),
            _ => return,
        }
        ev.prevent_default();
    };

    let palette = palette
        .into_iter()
        .map(|kind| {
            let add = move |_| {
                let (x, y) = view.get_untracked().center();
                editor.add(kind, (x - 30.0, y - 20.0));
            };
            let icon = Component {
                id: 0,
                kind,
                x: 0,
                y: 0,
            };
            let (w, h) = geometry::size(kind);
            let name = part_name(kind, t.fr);
            view! {
                <button class="circuit-part-button" on:click=add title=format!("{} {name}", t.add)>
                    <svg viewBox=format!("-8 -4 {} {}", w + 16, h + 8) aria-hidden="true">{shape(&icon, &Sim::default())}</svg>
                    <span>{name}</span>
                </button>
            }
        })
        .collect_view();

    let grid_id = "circuit-grid";
    view! {
        <div class="circuit-board" class:readonly=!editable>
            {editable.then(|| view! {
                <div class="circuit-palette" role="group" aria-label=t.palette>{palette}</div>
            })}
            <div class="circuit-tools">
                {editable.then(|| view! {
                    <button class="circuit-tool" title=format!("{} (Ctrl+Z)", t.undo) aria-label=t.undo
                        disabled=move || !editor.can_undo() on:click=move |_| editor.undo()>"↶"</button>
                    <button class="circuit-tool" title=format!("{} (Ctrl+Y)", t.redo) aria-label=t.redo
                        disabled=move || !editor.can_redo() on:click=move |_| editor.redo()>"↷"</button>
                    <button class="circuit-tool" title=t.delete_help
                        disabled=move || !editor.can_delete() on:click=move |_| editor.delete_selected()>"✕ " {t.delete}</button>
                    <button class="circuit-tool" title=t.arrange_help on:click=move |_| {
                        editor.edit(jt_circuits_engine::netlist::arrange);
                        view.set(editor.circuit.with_untracked(View::fit));
                    }>{t.arrange}</button>
                })}
                <span class="circuit-zoom">
                    <button class="circuit-tool" title=t.zoom_out aria-label=t.zoom_out on:click=move |_| view.update(|v| *v = v.zoomed(0.8))>"−"</button>
                    <button class="circuit-tool" title=t.zoom_in aria-label=t.zoom_in on:click=move |_| view.update(|v| *v = v.zoomed(1.25))>"+"</button>
                    <button class="circuit-tool" on:click=move |_| view.set(editor.circuit.with_untracked(View::fit))>{t.zoom_fit}</button>
                </span>
            </div>
            <svg
                node_ref=svg
                class="circuit-svg"
                class:panning=move || matches!(drag.get(), Drag::Pan { .. })
                tabindex="0"
                role="application"
                aria-label=t.board_label
                viewBox=move || {
                    let v = view.get();
                    let (w, h) = v.size();
                    format!("{} {} {w} {h}", v.x, v.y)
                }
                on:pointerdown=down
                on:pointermove=moved
                on:pointerup=up
                on:pointercancel=cancel
                on:keydown=key
            >
                <defs>
                    <pattern id=grid_id width="20" height="20" patternUnits="userSpaceOnUse">
                        <circle cx="10" cy="10" r="1" class="circuit-dot"/>
                    </pattern>
                </defs>
                <rect class="circuit-background" fill=format!("url(#{grid_id})")
                    x=move || view.get().x y=move || view.get().y
                    width=move || view.get().size().0 height=move || view.get().size().1/>
                {move || editor.circuit.with(|c| editor.sim.with(|s| {
                    let selection = editor.selection.get();
                    view! { {wires(c, s, selection)} {parts(c, s, selection, labels, t.fr)} }
                }))}
                {move || rubber(&drag.get(), editor)}
            </svg>
            {move || editor.sim.with(|s| !s.stable()).then(|| view! {
                <p class="warning" role="status">{t.unstable}</p>
            })}
        </div>
    }
}

/// The wire being drawn, and a ring around the pin it would connect to.
fn rubber(drag: &Drag, editor: Editor) -> Option<impl IntoView + use<>> {
    let Drag::Wire { from, at, .. } = *drag else {
        return None;
    };
    editor.circuit.with(|c| {
        let place = |hit: Hit| match hit {
            Hit::Output(p) => c.part(p.part).map(|q| geometry::output_at(q, p.pin)),
            Hit::Input(p) => c.part(p.part).map(|q| geometry::input_at(q, p.pin)),
            _ => None,
        };
        let start = place(from)?;
        let target = geometry::pin_near(c, at)
            .filter(|hit| link(from, *hit).is_some())
            .and_then(place);
        let end = target.unwrap_or(at);
        let path = match from {
            Hit::Input(_) => geometry::curve_path(end, start),
            _ => geometry::curve_path(start, end),
        };
        let ring = target.map(|(x, y)| view! { <circle class="circuit-target" cx=x cy=y r="10"/> });
        Some(view! { <path class="circuit-wire drawing" d=path/> {ring} })
    })
}

fn wires(c: &Circuit, sim: &Sim, selection: Option<Selection>) -> impl IntoView + use<> {
    c.wires
        .iter()
        .filter_map(|w| {
            let (a, b) = geometry::ends(c, w)?;
            let on = sim.output(w.from);
            let selected = selection == Some(Selection::Wire(w.to));
            Some(view! {
                <path class="circuit-wire" class:on=on class:selected=selected d=geometry::curve_path(a, b)/>
            })
        })
        .collect_view()
}

fn parts(
    c: &Circuit,
    sim: &Sim,
    selection: Option<Selection>,
    labels: Labels,
    fr: bool,
) -> impl IntoView + use<> {
    let (mut switches, mut lamps) = (0, 0);
    c.parts
        .iter()
        .map(|p| {
            let index = match p.kind {
                PartKind::Switch => &mut switches,
                PartKind::Lamp => &mut lamps,
                _ => &mut 0,
            };
            let label = match p.kind {
                PartKind::Switch => {
                    let text = labels.get(p.kind, *index);
                    Some(view! { <text class="circuit-label" x="-5" y="25" text-anchor="end">{text}</text> }.into_any())
                }
                PartKind::Lamp => {
                    let text = labels.get(p.kind, *index);
                    Some(view! { <text class="circuit-label" x="42" y="25">{text}</text> }.into_any())
                }
                PartKind::HalfAdder
                | PartKind::FullAdder
                | PartKind::Mux
                | PartKind::Latch
                | PartKind::FlipFlop => {
                    let (w, _) = geometry::size(p.kind);
                    let text = part_name(p.kind, fr);
                    Some(view! { <text class="circuit-name" x=w / 2 y="-4">{text}</text> }.into_any())
                }
                _ => None,
            };
            *index += 1;
            let selected = selection == Some(Selection::Part(p.id));
            view! {
                <g transform=format!("translate({} {})", p.x, p.y) class="circuit-part" class:selected=selected>
                    {shape(p, sim)}
                    {label}
                </g>
            }
        })
        .collect_view()
}

/// The drawing of a part, relative to its top-left corner. Gates use their usual
/// distinctive shapes; other parts are boxes with named pins.
fn shape(p: &Component, sim: &Sim) -> impl IntoView + use<> {
    let (w, h) = geometry::size(p.kind);
    let origin = Component { x: 0, y: 0, ..*p };
    let input = |i: u8| sim.input(Pin { part: p.id, pin: i });
    let output = |i: u8| sim.output(Pin { part: p.id, pin: i });

    let pin = |(x, y): Point, on: bool| {
        view! { <circle class="circuit-pin" class:on=on cx=x cy=y r="5"/> }
    };
    // Short lines from the pins to the body.
    let lead = |(x, y): Point, to: f64, on: bool| {
        view! { <line class="circuit-lead" class:on=on x1=x y1=y x2=to y2=y/> }
    };
    let ins = |inner: f64| {
        (0..p.kind.inputs() as u8)
            .map(|i| {
                let at = geometry::input_at(&origin, i);
                (lead(at, inner, input(i)), pin(at, input(i)))
            })
            .unzip::<_, _, Vec<_>, Vec<_>>()
    };
    let outs = |inner: f64| {
        (0..p.kind.outputs() as u8)
            .map(|i| {
                let at = geometry::output_at(&origin, i);
                (lead(at, inner, output(i)), pin(at, output(i)))
            })
            .unzip::<_, _, Vec<_>, Vec<_>>()
    };

    let gate = |path: &'static str, name: &'static str, inverted: bool, text_x: f64| {
        let (in_leads, in_pins) = ins(14.0);
        let (out_leads, out_pins) = outs(46.0);
        let extra = matches!(p.kind, PartKind::Xor | PartKind::Xnor)
            .then(|| view! { <path class="circuit-body open" d="M5,0 Q14,20 5,40"/> });
        let bubble =
            inverted.then(|| view! { <circle class="circuit-body" cx="51" cy="20" r="4"/> });
        view! {
            {in_leads} {out_leads}
            <path class="circuit-body" d=path/>
            {extra} {bubble}
            <text class="circuit-name" x=text_x y="24">{name}</text>
            {in_pins} {out_pins}
        }
        .into_any()
    };
    const AND: &str = "M10,0 H28 A19,20 0 0 1 28,40 H10 Z";
    const OR: &str = "M10,0 Q36,0 47,20 Q36,40 10,40 Q19,20 10,0 Z";

    match p.kind {
        PartKind::Nand => gate(AND, "NAND", true, 28.0),
        PartKind::And => gate(AND, "AND", false, 28.0),
        PartKind::Or => gate(OR, "OR", false, 29.0),
        PartKind::Nor => gate(OR, "NOR", true, 28.0),
        PartKind::Xor => gate(OR, "XOR", false, 28.0),
        PartKind::Xnor => gate(OR, "XNOR", true, 28.0),
        PartKind::Not => gate("M12,2 L47,20 L12,38 Z", "NOT", true, 24.0),
        PartKind::Switch => {
            let on = output(0);
            view! {
                <rect class="circuit-switch" class:on=on x="0" y="6" width="32" height="28" rx="6"/>
                <text class="circuit-value" class:on=on x="16" y="25">{if on { "1" } else { "0" }}</text>
                {lead((40.0, 20.0), 32.0, on)}
                {pin((40.0, 20.0), on)}
            }
            .into_any()
        }
        PartKind::Lamp => {
            let on = input(0);
            view! {
                {lead((0.0, 20.0), 10.0, on)}
                <circle class="circuit-lamp" class:on=on cx="24" cy="20" r="14"/>
                <text class="circuit-value" class:on=on x="24" y="25">{if on { "1" } else { "0" }}</text>
                {pin((0.0, 20.0), on)}
            }
            .into_any()
        }
        _ => {
            let (in_leads, in_pins) = ins(8.0);
            let (out_leads, out_pins) = outs(f64::from(w) - 8.0);
            let name = |(x, y): Point, text: &'static str, anchor: &'static str| {
                view! { <text class="circuit-pin-name" x=x y=y + 4.0 text-anchor=anchor>{text}</text> }
            };
            let in_names = p
                .kind
                .input_names()
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let (_, y) = geometry::input_at(&origin, i as u8);
                    name((12.0, y), n, "start")
                })
                .collect_view();
            let out_names = p
                .kind
                .output_names()
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    let (x, y) = geometry::output_at(&origin, i as u8);
                    name((x - 12.0, y), n, "end")
                })
                .collect_view();
            // On the board, boxes also carry their name above.
            let (symbol, x) = match p.kind {
                PartKind::HalfAdder => ("½+", 30.0),
                PartKind::FullAdder => ("+", 30.0),
                _ => ("", 0.0),
            };
            view! {
                {in_leads} {out_leads}
                <rect class="circuit-body" x="8" y="0" width=w - 16 height=h rx="4"/>
                <text class="circuit-symbol" x=x y=f64::from(h) / 2.0 + 7.0>{symbol}</text>
                {in_names} {out_names} {in_pins} {out_pins}
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_follow_the_level_or_the_alphabet() {
        let l = Labels::Fixed(&["ON"], &["Q"]);
        assert_eq!(l.get(PartKind::Switch, 0), "ON");
        assert_eq!(l.get(PartKind::Lamp, 0), "Q");
        assert_eq!(l.get(PartKind::Lamp, 3), "");
        assert_eq!(Labels::Numbered.get(PartKind::Switch, 1), "B");
        assert_eq!(Labels::Numbered.get(PartKind::Switch, 27), "B1");
        assert_eq!(Labels::Numbered.get(PartKind::Lamp, 0), "1");
    }

    #[test]
    fn a_large_design_is_shown_whole() {
        let mut c = Circuit::default();
        c.add(PartKind::Nand, 0, 0);
        assert_eq!(View::fit(&c), View::HOME);
        c.add(PartKind::Nand, 1800, 300);
        let v = View::fit(&c);
        let (w, _) = v.size();
        assert!(v.x < 0.0 && v.x + w > 1860.0);
    }

    #[test]
    fn a_wire_needs_an_output_and_an_input() {
        let p = Pin { part: 1, pin: 0 };
        let q = Pin { part: 2, pin: 0 };
        assert_eq!(link(Hit::Input(q), Hit::Output(p)), Some((p, q)));
        assert_eq!(link(Hit::Input(q), Hit::Input(p)), None);
        assert_eq!(link(Hit::Output(q), Hit::Part(1)), None);
    }
}
