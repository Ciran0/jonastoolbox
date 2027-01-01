//! The simulated Windows desktop: icons, windows, taskbar, Start menu, context menus.
//!
//! The state and the rules are in `jt_computer_engine::desktop`; this module shows them and
//! turns clicks, drags and keys into actions. What only concerns the display (selection,
//! open menu, position of the windows) stays here.

use crate::texts as t;
use jt_computer_engine::Tr;
use jt_computer_engine::desktop::{
    Action, App, BIN, DESKTOP, DOCUMENTS, MAX_NAME, MAX_TEXT, NodeId, PLACES, Program, Refusal,
    Size, USB, WinId,
};
use jt_computer_engine::missions::Run;
use leptos::prelude::*;

/// What a context menu is about.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Target {
    /// A file or folder.
    Item(NodeId),
    /// The background of a folder.
    Background(NodeId),
}

/// A question in the middle of the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Dialog {
    /// Closing a window whose text is not saved.
    Unsaved(WinId),
    /// Choosing where to save; `true`: then close the window.
    SaveAs(WinId, bool),
}

/// The state of the display.
#[derive(Clone, Copy)]
struct Ui {
    run: RwSignal<Run>,
    selected: RwSignal<Option<NodeId>>,
    /// The folder in which the last click was: where the keyboard pastes.
    place: RwSignal<NodeId>,
    menu: RwSignal<Option<(f64, f64, Target)>>,
    /// The item being renamed, and the folder in which it is shown.
    renaming: RwSignal<Option<NodeId>>,
    dialog: RwSignal<Option<Dialog>>,
    dragged: RwSignal<Option<NodeId>>,
    refusal: RwSignal<Option<Tr>>,
    screen: NodeRef<leptos::html::Div>,
    fr: bool,
}

impl Ui {
    /// Carries out an action; tells the student when it is refused. `true`: done.
    fn act(&self, action: Action) -> bool {
        self.menu.set(None);
        let result = self
            .run
            .try_update(|r| r.act(action.clone()))
            .unwrap_or(Err(Refusal::Impossible));
        match result {
            Ok(()) => {
                self.refusal.set(None);
                true
            }
            Err(Refusal::Unsaved) => {
                let window = match action {
                    Action::Close(w) => Some(w),
                    _ => self.run.with_untracked(|r| {
                        r.desktop
                            .windows
                            .iter()
                            .find(|w| matches!(w.app, App::Notepad { unsaved: true, .. }))
                            .map(|w| w.id)
                    }),
                };
                self.dialog.set(window.map(Dialog::Unsaved));
                false
            }
            Err(r) => {
                self.refusal.set(Some(r.message()));
                false
            }
        }
    }

    fn new_folder(&self, place: NodeId) {
        if self.act(Action::NewFolder(place)) {
            // As in Windows, the new folder is ready to be named.
            let id = self
                .run
                .with_untracked(|r| r.desktop.nodes.last().map(|n| n.id));
            self.selected.set(id);
            self.renaming.set(id);
        }
    }

    fn save(&self, window: WinId, then_close: bool) {
        let has_file = self.run.with_untracked(|r| {
            r.desktop
                .window(window)
                .is_some_and(|w| matches!(w.app, App::Notepad { file: Some(_), .. }))
        });
        if has_file {
            if self.act(Action::Save(window)) && then_close {
                self.act(Action::Close(window));
            }
        } else {
            self.dialog.set(Some(Dialog::SaveAs(window, then_close)));
        }
    }

    fn drop_on(&self, folder: NodeId) {
        if let Some(id) = self.dragged.get_untracked() {
            self.dragged.set(None);
            if folder == BIN {
                self.act(Action::Delete(id));
            } else {
                self.act(Action::Move(id, folder));
            }
        }
    }

    fn open_menu(&self, ev: &web_sys::MouseEvent, target: Target) {
        ev.prevent_default();
        ev.stop_propagation();
        // Inside the screen, whatever the position of the page.
        let (x, y) = self.screen.get_untracked().map_or((0.0, 0.0), |s| {
            let r = s.get_bounding_client_rect();
            (
                (f64::from(ev.client_x()) - r.left()).min(r.width() - 200.0),
                (f64::from(ev.client_y()) - r.top()).min(r.height() - 230.0),
            )
        });
        self.menu.set(Some((x.max(0.0), y.max(0.0), target)));
    }

    fn key(&self, ev: &web_sys::KeyboardEvent) {
        // Keys typed in a field belong to it, except "save".
        let typing = self.renaming.get_untracked().is_some()
            || self.dialog.get_untracked().is_some()
            || event_target::<web_sys::Element>(ev).tag_name() == "TEXTAREA";
        let ctrl = ev.ctrl_key() || ev.meta_key();
        let key = ev.key();
        if ctrl && key.eq_ignore_ascii_case("s") {
            ev.prevent_default();
            let front = self.run.with_untracked(|r| {
                r.desktop
                    .front()
                    .filter(|w| matches!(w.app, App::Notepad { .. }))
                    .map(|w| w.id)
            });
            if let Some(w) = front
                && self.dialog.get_untracked().is_none()
            {
                self.save(w, false);
            }
            return;
        }
        if typing {
            return;
        }
        let selected = self.selected.get_untracked();
        let action = match (key.to_ascii_lowercase().as_str(), ctrl) {
            ("c", true) => selected.map(Action::Copy),
            ("x", true) => selected.map(Action::Cut),
            ("v", true) => Some(Action::Paste(self.place.get_untracked())),
            ("delete", false) => selected.map(Action::Delete),
            ("f2", false) => {
                self.renaming.set(selected);
                None
            }
            ("escape", _) => {
                self.menu.set(None);
                None
            }
            _ => None,
        };
        if let Some(a) = action {
            ev.prevent_default();
            self.act(a);
        }
    }

    fn place_name(&self, id: NodeId) -> String {
        PLACES.iter().find(|p| p.0 == id).map_or_else(
            || {
                self.run
                    .with(|r| r.desktop.node(id).map(|n| n.name.clone()))
                    .unwrap_or_default()
            },
            |p| p.1.get(self.fr).to_string(),
        )
    }
}

/// The picture of a file or folder.
fn icon(folder: bool, extension: &str) -> (&'static str, &'static str) {
    const PAGE: &str = r#"<path d="M9 3h20l10 10v32H9z" class="c-white"/><path d="M29 3v10h10z" class="c-light"/>"#;
    match (folder, extension) {
        (true, _) => (
            r#"<path d="M3 12q0-4 4-4h12l5 6h18q4 0 4 4v20q0 4-4 4H7q-4 0-4-4z" class="c-folder2"/><path d="M3 19h43v19q0 4-4 4H7q-4 0-4-4z" class="c-folder"/>"#,
            "",
        ),
        (_, "jpg" | "png") => (
            PAGE,
            r#"<rect x="13" y="18" width="22" height="20" class="c-screen"/><path d="M13 38l8-10 5 5 4-5 5 6v4z" class="c-hill"/><circle cx="29" cy="23" r="2.5" class="c-yellow"/>"#,
        ),
        (_, "mp3") => (
            PAGE,
            r#"<path d="M20 20l12-3v15" class="l-blue"/><path d="M20 20v15" class="l-blue"/><circle cx="17.500" cy="35" r="3.500" class="c-blue"/><circle cx="29.500" cy="32" r="3.500" class="c-blue"/>"#,
        ),
        (_, "pdf") => (
            PAGE,
            r#"<rect x="6" y="22" width="26" height="13" rx="2" class="c-red"/><text x="19" y="32" font-size="9" text-anchor="middle" class="c-textw">PDF</text>"#,
        ),
        (_, "xlsx") => (
            PAGE,
            r#"<rect x="14" y="19" width="20" height="19" class="c-jackgreen"/><path d="M14 25h20M14 31h20M21 19v19M28 19v19" class="l-dark2"/>"#,
        ),
        (_, "pptx") => (
            PAGE,
            r#"<circle cx="24" cy="28" r="9" class="c-folder2"/><path d="M24 28V19a9 9 0 0 1 9 9z" class="c-red"/>"#,
        ),
        (_, "docx") => (
            PAGE,
            r#"<path d="M14 20h20M14 26h20M14 32h20M14 38h12" class="l-blue"/>"#,
        ),
        _ => (
            PAGE,
            r#"<path d="M14 20h20M14 26h20M14 32h14" class="l-gray"/>"#,
        ),
    }
}

/// The program that would open a file.
fn opens_with(extension: &str) -> &'static str {
    match extension {
        "jpg" | "png" => "Photos",
        "mp3" | "mp4" => "Media Player",
        "pdf" => "Microsoft Edge",
        "docx" => "Word",
        "xlsx" => "Excel",
        "pptx" => "PowerPoint",
        _ => "—",
    }
}

#[component]
fn FileIcon(folder: bool, #[prop(into)] extension: String) -> impl IntoView {
    let (a, b) = icon(folder, &extension);
    view! { <svg class="os-icon" viewBox="0 0 48 48" aria-hidden="true"><g inner_html=format!("{a}{b}")></g></svg> }
}

const EXPLORER_ICON: &str = r#"<path d="M3 12q0-4 4-4h12l5 6h18q4 0 4 4v20q0 4-4 4H7q-4 0-4-4z" class="c-folder2"/><path d="M3 21h43v17q0 4-4 4H7q-4 0-4-4z" class="c-folder"/><rect x="15" y="31" width="19" height="11" rx="3" class="c-blue"/>"#;
const NOTEPAD_ICON: &str = r#"<rect x="8" y="6" width="32" height="38" rx="4" class="c-blue"/><rect x="12" y="13" width="24" height="27" class="c-white"/><path d="M16 20h16M16 26h16M16 32h10" class="l-gray"/>"#;
const START_ICON: &str = r#"<rect x="6" y="6" width="17" height="17" rx="2" class="c-accent"/><rect x="25" y="6" width="17" height="17" rx="2" class="c-accent"/><rect x="6" y="25" width="17" height="17" rx="2" class="c-accent"/><rect x="25" y="25" width="17" height="17" rx="2" class="c-accent"/>"#;
const USB_ICON: &str = r#"<rect x="3" y="15" width="29" height="18" rx="5" class="c-purple"/><path d="M32 18h13v12H32z" class="c-metal"/><path d="M37 21h4v2h-4zM37 25h4v2h-4z" class="c-black"/>"#;
const BIN_ICON: &str = r#"<path d="M11 12h26l-3 31H14z" class="c-bin"/><path d="M10 12h28" class="l-white"/><path d="M19 24l5-6 5 6M29 29l3 7h-8M18 36l-2-7 5 0" class="pc-recycle"/>"#;

#[component]
fn Picture(svg: &'static str) -> impl IntoView {
    view! { <svg class="os-icon" viewBox="0 0 48 48" aria-hidden="true"><g inner_html=svg></g></svg> }
}

/// The simulated computer.
#[component]
pub fn Computer(
    /// The mission being carried out.
    run: RwSignal<Run>,
    /// Language.
    fr: bool,
) -> impl IntoView {
    let ui = Ui {
        run,
        selected: RwSignal::new(None),
        place: RwSignal::new(DESKTOP),
        menu: RwSignal::new(None),
        renaming: RwSignal::new(None),
        dialog: RwSignal::new(None),
        dragged: RwSignal::new(None),
        refusal: RwSignal::new(None),
        screen: NodeRef::new(),
        fr,
    };
    let off = Memo::new(move |_| run.with(|r| r.desktop.off));
    // In the order of creation, so that raising a window does not rebuild it.
    let windows = Memo::new(move |_| {
        let mut ids: Vec<WinId> = run.with(|r| r.desktop.windows.iter().map(|w| w.id).collect());
        ids.sort_unstable();
        ids
    });
    view! {
        <div class="os" node_ref=ui.screen tabindex="-1"
            on:keydown=move |ev| ui.key(&ev)
            on:click=move |_| ui.menu.set(None)>
            {move || if off.get() {
                view! { <div class="os-off"><p>{t::OFF.get(fr)}</p></div> }.into_any()
            } else {
                view! {
                    <div class="os-desktop"
                        on:click=move |_| {
                            ui.selected.set(None);
                            ui.place.set(DESKTOP);
                            if run.with_untracked(|r| r.desktop.start_open) {
                                ui.act(Action::ToggleStart);
                            }
                        }
                        on:contextmenu=move |ev| ui.open_menu(&ev, Target::Background(DESKTOP))
                        on:dragover=move |ev| ev.prevent_default()
                        on:drop=move |ev| { ev.prevent_default(); ui.drop_on(DESKTOP); }>
                        <button class="os-item" on:dblclick=move |_| { ui.act(Action::Open(BIN)); }
                            on:keydown=move |ev| if ev.key() == "Enter" { ui.act(Action::Open(BIN)); }
                            on:dragover=move |ev| ev.prevent_default()
                            on:drop=move |ev| { ev.prevent_default(); ev.stop_propagation(); ui.drop_on(BIN); }
                            on:contextmenu=move |ev| { ev.prevent_default(); ev.stop_propagation(); ui.act(Action::Open(BIN)); }>
                            <Picture svg=BIN_ICON/>
                            <span>{move || ui.place_name(BIN)}</span>
                        </button>
                        <Items ui folder=Signal::derive(|| DESKTOP)/>
                    </div>
                    <For each=move || windows.get() key=|id| *id children=move |id| view! { <WindowView ui id/> }/>
                    <StartMenu ui/>
                    <Taskbar ui/>
                    <ContextMenu ui/>
                    <DialogBox ui/>
                    {move || ui.refusal.get().map(|r| view! {
                        <div class="os-toast" role="alert" on:click=move |_| ui.refusal.set(None)>{r.get(fr)}</div>
                    })}
                }
                .into_any()
            }}
        </div>
    }
}

/// The items of a folder.
#[component]
fn Items(ui: Ui, folder: Signal<NodeId>) -> impl IntoView {
    // Rebuilt only when the items change, not at each click.
    let items = Memo::new(move |_| {
        let f = folder.get();
        ui.run.with(|r| {
            r.desktop
                .children(f)
                .into_iter()
                .map(|n| (n.id, n.name.clone(), n.folder))
                .collect::<Vec<_>>()
        })
    });
    view! { <For each=move || items.get() key=Clone::clone children=move |(id, name, is_folder)| view! { <Item ui id name is_folder folder/> }/> }
}

/// A file or folder.
#[component]
fn Item(
    ui: Ui,
    id: NodeId,
    name: String,
    is_folder: bool,
    /// The folder in which it is shown.
    folder: Signal<NodeId>,
) -> impl IntoView {
    let (stem, extension) = match name.rsplit_once('.') {
        Some((s, e)) if !is_folder => (s.to_string(), e.to_string()),
        _ => (name.clone(), String::new()),
    };
    let stem = StoredValue::new(stem);
    let name = StoredValue::new(name);
    let over = RwSignal::new(false);
    let open = move || {
        ui.act(Action::Open(id));
    };
    let label = move || {
        if ui.renaming.get() == Some(id) {
            let input = NodeRef::<leptos::html::Input>::new();
            input.on_load(|i| {
                let _ = i.focus();
                i.select();
            });
            let finish = move || {
                // Also called when the field disappears: only the first time counts.
                if ui.renaming.get_untracked() != Some(id) {
                    return;
                }
                let Some(text) = input.get_untracked().map(|i| i.value()) else {
                    return;
                };
                ui.renaming.set(None);
                if text.trim() != stem.get_value() {
                    ui.act(Action::Rename(id, text));
                }
            };
            view! {
                <input class="os-rename" node_ref=input maxlength=MAX_NAME.to_string() value=stem.get_value()
                    aria-label=t::RENAME.get(ui.fr)
                    on:click=move |ev| ev.stop_propagation()
                    on:dblclick=move |ev| ev.stop_propagation()
                    on:keydown=move |ev| {
                        ev.stop_propagation();
                        match ev.key().as_str() {
                            "Enter" => finish(),
                            "Escape" => ui.renaming.set(None),
                            _ => {}
                        }
                    }
                    on:blur=move |_| finish()/>
            }
            .into_any()
        } else {
            view! { <span>{name.get_value()}</span> }.into_any()
        }
    };
    view! {
        <div class="os-item" role="button" tabindex="0"
            draggable=move || if ui.renaming.get() == Some(id) { "false" } else { "true" }
            class:selected=move || ui.selected.get() == Some(id)
            class:over=move || over.get()
            class:cut=move || ui.run.with(|r| r.desktop.clipboard == Some((id, true)))
            on:click=move |ev| {
                ev.stop_propagation();
                ui.menu.set(None);
                ui.selected.set(Some(id));
                ui.place.set(folder.get_untracked());
            }
            on:dblclick=move |ev| { ev.stop_propagation(); open(); }
            on:keydown=move |ev| if ev.key() == "Enter" { open(); }
            on:focus=move |_| ui.selected.set(Some(id))
            on:contextmenu=move |ev| {
                ui.selected.set(Some(id));
                ui.place.set(folder.get_untracked());
                ui.open_menu(&ev, Target::Item(id));
            }
            on:dragstart=move |ev| { ev.stop_propagation(); ui.dragged.set(Some(id)); }
            on:dragend=move |_| ui.dragged.set(None)
            on:dragover=move |ev| if is_folder { ev.prevent_default(); ev.stop_propagation(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=move |ev| if is_folder {
                ev.prevent_default();
                ev.stop_propagation();
                over.set(false);
                ui.drop_on(id);
            }>
            <FileIcon folder=is_folder extension/>
            {label}
        </div>
    }
}

/// A window.
#[component]
fn WindowView(ui: Ui, id: WinId) -> impl IntoView {
    let fr = ui.fr;
    let size = Memo::new(move |_| ui.run.with(|r| r.desktop.window(id).map(|w| w.size)));
    let order = Memo::new(move |_| {
        ui.run.with(|r| {
            r.desktop
                .windows
                .iter()
                .position(|w| w.id == id)
                .unwrap_or(0)
        })
    });
    // Each new window a little lower, as in Windows.
    let shift = f64::from(id.saturating_sub(1) % 5) * 22.0;
    let at = RwSignal::new((112.0 + shift, 18.0 + shift));
    let grip = StoredValue::new(None::<(f64, f64)>);
    let app = ui
        .run
        .with_untracked(|r| r.desktop.window(id).map(|w| w.app.clone()));
    let title = move || {
        ui.run
            .with(|r| r.desktop.window(id).map(|w| w.app.clone()))
            .map(|app| match app {
                App::Explorer(f) => ui.place_name(f),
                App::Notepad { file, unsaved, .. } => {
                    let name =
                        file.map_or_else(|| t::UNTITLED.get(fr).to_string(), |f| ui.place_name(f));
                    format!(
                        "{}{name} – {}",
                        if unsaved { "• " } else { "" },
                        t::NOTEPAD.get(fr)
                    )
                }
                App::Viewer(f) => ui.place_name(f),
            })
    };
    let content = match app {
        Some(App::Explorer(_)) => view! { <ExplorerView ui id/> }.into_any(),
        Some(App::Notepad { .. }) => view! { <NotepadView ui id/> }.into_any(),
        Some(App::Viewer(f)) => view! { <ViewerView ui file=f/> }.into_any(),
        None => ().into_any(),
    };
    view! {
        <section class="os-window" aria-label=title
            class:maximized=move || size.get() == Some(Size::Maximized)
            class:hidden=move || size.get() == Some(Size::Minimized)
            style:left=move || format!("{}px", at.get().0)
            style:top=move || format!("{}px", at.get().1)
            style:z-index=move || (order.get() + 2).to_string()
            on:mousedown=move |_| {
                // Clicking a window behind brings it to the front; not an action when it
                // already is there.
                let front = ui.run.with_untracked(|r| r.desktop.front().map(|w| w.id));
                let there = ui.run.with_untracked(|r| r.desktop.window(id).is_some());
                if there && front != Some(id) {
                    ui.act(Action::Focus(id));
                }
            }>
            <header class="os-title"
                on:dblclick=move |_| { ui.act(Action::ToggleMaximize(id)); }
                on:pointerdown=move |ev| if size.get_untracked() == Some(Size::Normal) {
                    let (x, y) = at.get_untracked();
                    grip.set_value(Some((x - f64::from(ev.client_x()), y - f64::from(ev.client_y()))));
                    let _ = event_target::<web_sys::Element>(&ev).set_pointer_capture(ev.pointer_id());
                }
                on:pointermove=move |ev| if let Some((dx, dy)) = grip.get_value() {
                    // The title bar stays reachable.
                    let (w, h) = ui.screen.get_untracked().map_or((800.0, 500.0), |s| {
                        (f64::from(s.client_width()), f64::from(s.client_height()))
                    });
                    at.set((
                        (f64::from(ev.client_x()) + dx).clamp(-200.0, (w - 120.0).max(0.0)),
                        (f64::from(ev.client_y()) + dy).clamp(0.0, (h - 90.0).max(0.0)),
                    ));
                }
                on:pointerup=move |_| grip.set_value(None)
                on:pointercancel=move |_| grip.set_value(None)>
                <span>{title}</span>
                // The buttons are not part of the grip.
                <div on:pointerdown=move |ev| ev.stop_propagation() on:dblclick=move |ev| ev.stop_propagation()>
                    <button aria-label=t::MINIMIZE.get(fr) title=t::MINIMIZE.get(fr) on:click=move |_| { ui.act(Action::Minimize(id)); }>"—"</button>
                    <button aria-label=t::MAXIMIZE.get(fr) title=t::MAXIMIZE.get(fr) on:click=move |_| { ui.act(Action::ToggleMaximize(id)); }>"▢"</button>
                    <button class="os-close" aria-label=t::CLOSE.get(fr) title=t::CLOSE.get(fr) on:click=move |_| { ui.act(Action::Close(id)); }>"✕"</button>
                </div>
            </header>
            {content}
        </section>
    }
}

/// The inside of an explorer window.
#[component]
fn ExplorerView(ui: Ui, id: WinId) -> impl IntoView {
    let fr = ui.fr;
    let folder = Memo::new(move |_| {
        ui.run.with(|r| match r.desktop.window(id).map(|w| &w.app) {
            Some(App::Explorer(f)) => *f,
            _ => DOCUMENTS,
        })
    });
    let browse = move |f: NodeId| {
        ui.selected.set(None);
        ui.place.set(f);
        ui.act(Action::Browse(id, f));
    };
    let path = move || {
        let steps = ui.run.with(|r| r.desktop.path(folder.get()));
        let mut out = vec![view! { <span class="muted">{t::THIS_PC.get(fr)}</span> }.into_any()];
        for f in steps {
            out.push(view! { <span class="muted">" › "</span> }.into_any());
            let name = ui.place_name(f);
            out.push(
                view! { <button class="link-button" on:click=move |_| browse(f)>{name}</button> }
                    .into_any(),
            );
        }
        out
    };
    let parent = move || {
        ui.run
            .with(|r| r.desktop.node(folder.get()).map(|n| n.parent))
    };
    // The selected item, when it is in this folder.
    let current = move || {
        let s = ui.selected.get()?;
        ui.run
            .with(|r| r.desktop.node(s).is_some_and(|n| n.parent == folder.get()))
            .then_some(s)
    };
    let on_selected = move |label: Tr, run: fn(Ui, NodeId)| {
        view! {
            <button disabled=move || current().is_none()
                on:click=move |_| if let Some(s) = current() { run(ui, s); }>{label.get(fr)}</button>
        }
    };
    let commands = move || {
        if folder.get() == BIN {
            view! {
                <button on:click=move |_| { ui.act(Action::EmptyBin); }>{t::EMPTY_BIN.get(fr)}</button>
                {on_selected(t::RESTORE, |ui, s| { ui.act(Action::Restore(s)); })}
            }
            .into_any()
        } else {
            view! {
                <button on:click=move |_| ui.new_folder(folder.get_untracked())>"＋ " {t::NEW_FOLDER.get(fr)}</button>
                {on_selected(t::CUT, |ui, s| { ui.act(Action::Cut(s)); })}
                {on_selected(t::COPY, |ui, s| { ui.act(Action::Copy(s)); })}
                <button disabled=move || ui.run.with(|r| r.desktop.clipboard.is_none())
                    on:click=move |_| { ui.act(Action::Paste(folder.get_untracked())); }>{t::PASTE.get(fr)}</button>
                {on_selected(t::RENAME, |ui, s| ui.renaming.set(Some(s)))}
                {on_selected(t::DELETE, |ui, s| { ui.act(Action::Delete(s)); })}
            }
            .into_any()
        }
    };
    let places = PLACES
        .iter()
        .map(|(p, name)| {
            let p = *p;
            view! {
                <button class:current=move || folder.get() == p on:click=move |_| browse(p)
                    on:dragover=move |ev| ev.prevent_default()
                    on:drop=move |ev| { ev.prevent_default(); ev.stop_propagation(); ui.drop_on(p); }>
                    {match p {
                        BIN => view! { <Picture svg=BIN_ICON/> }.into_any(),
                        USB => view! { <Picture svg=USB_ICON/> }.into_any(),
                        _ => view! { <FileIcon folder=true extension=""/> }.into_any(),
                    }}
                    {name.get(fr)}
                </button>
            }
        })
        .collect_view();
    let count = move || ui.run.with(|r| r.desktop.children(folder.get()).len());
    view! {
        <div class="os-address">
            <button aria-label=t::UP.get(fr) title=t::UP.get(fr) disabled=move || parent().is_none()
                on:click=move |_| if let Some(p) = parent() { browse(p); }>"↑"</button>
            <div>{path}</div>
        </div>
        <div class="os-commands">{commands}</div>
        <div class="os-body">
            <nav class="os-places">{places}</nav>
            <div class="os-files"
                on:click=move |_| {
                    ui.selected.set(None);
                    ui.menu.set(None);
                    ui.place.set(folder.get_untracked());
                }
                on:contextmenu=move |ev| {
                    ui.place.set(folder.get_untracked());
                    ui.open_menu(&ev, Target::Background(folder.get_untracked()));
                }
                on:dragover=move |ev| ev.prevent_default()
                on:drop=move |ev| { ev.prevent_default(); ev.stop_propagation(); ui.drop_on(folder.get_untracked()); }>
                <Items ui folder=folder.into()/>
                {move || (count() == 0).then(|| view! { <p class="muted small">{t::EMPTY.get(fr)}</p> })}
            </div>
        </div>
        <footer class="os-status">{move || format!("{} {}", count(), t::ITEMS.get(fr))}</footer>
    }
}

/// The inside of a notepad window.
#[component]
fn NotepadView(ui: Ui, id: WinId) -> impl IntoView {
    let fr = ui.fr;
    let text = move || {
        ui.run.with(|r| match r.desktop.window(id).map(|w| &w.app) {
            Some(App::Notepad { text, .. }) => text.clone(),
            _ => String::new(),
        })
    };
    view! {
        <div class="os-commands">
            <button on:click=move |_| ui.save(id, false)>"💾 " {t::SAVE.get(fr)}</button>
        </div>
        <textarea class="os-text" maxlength=MAX_TEXT.to_string() spellcheck="false" aria-label=t::NOTEPAD.get(fr)
            prop:value=text
            on:input=move |ev| { ui.act(Action::Type(id, event_target_value(&ev))); }></textarea>
    }
}

/// A file opened by another program.
#[component]
fn ViewerView(ui: Ui, file: NodeId) -> impl IntoView {
    let extension = ui
        .run
        .with_untracked(|r| r.desktop.node(file).map(|n| n.extension().to_string()))
        .unwrap_or_default();
    view! {
        <div class="os-viewer">
            <FileIcon folder=false extension=extension.clone()/>
            <p>{t::OPENED_WITH.get(ui.fr)} " " <strong>{opens_with(&extension)}</strong></p>
        </div>
    }
}

/// The taskbar: a click starts a program, hides its window or brings it back.
#[component]
fn Taskbar(ui: Ui) -> impl IntoView {
    let fr = ui.fr;
    let program = move |which: Program, name: Tr, svg: &'static str, always: bool| {
        let mine = move |app: &App| {
            matches!(
                (which, app),
                (Program::Explorer, App::Explorer(_)) | (Program::Notepad, App::Notepad { .. })
            )
        };
        // The last one used.
        let window = move || {
            ui.run.with(|r| {
                r.desktop
                    .windows
                    .iter()
                    .rev()
                    .find(|w| mine(&w.app))
                    .map(|w| (w.id, w.size))
            })
        };
        let click = move |ev: web_sys::MouseEvent| {
            ev.stop_propagation();
            let front = ui.run.with_untracked(|r| r.desktop.front().map(|w| w.id));
            ui.act(match untrack(window) {
                None => Action::Launch(which),
                Some((id, size)) if size != Size::Minimized && front == Some(id) => {
                    Action::Minimize(id)
                }
                Some((id, _)) => Action::Focus(id),
            });
        };
        view! {
            <button class="os-task" class:open=move || window().is_some()
                class:hidden=move || !always && window().is_none()
                aria-label=name.get(fr) title=name.get(fr) on:click=click>
                <Picture svg/>
            </button>
        }
    };
    view! {
        <div class="os-taskbar">
            <button class="os-task" aria-label=t::START.get(fr) title=t::START.get(fr)
                aria-expanded=move || ui.run.with(|r| r.desktop.start_open).to_string()
                on:click=move |ev| { ev.stop_propagation(); ui.act(Action::ToggleStart); }>
                <Picture svg=START_ICON/>
            </button>
            {program(Program::Explorer, t::EXPLORER, EXPLORER_ICON, true)}
            {program(Program::Notepad, t::NOTEPAD, NOTEPAD_ICON, false)}
            <span class="os-clock">"10:42"<br/>"14/09/2026"</span>
        </div>
    }
}

/// The Start menu.
#[component]
fn StartMenu(ui: Ui) -> impl IntoView {
    let fr = ui.fr;
    let open = Memo::new(move |_| ui.run.with(|r| r.desktop.start_open));
    let launch = move |p: Program, name: Tr, svg: &'static str| {
        view! {
            <button on:click=move |_| { ui.act(Action::Launch(p)); }><Picture svg/> <span>{name.get(fr)}</span></button>
        }
    };
    move || {
        open.get().then(|| view! {
            <div class="os-start" on:click=move |ev| ev.stop_propagation()>
                <p class="muted small">{t::PROGRAMS.get(fr)}</p>
                <div class="os-programs">
                    {launch(Program::Explorer, t::EXPLORER, EXPLORER_ICON)}
                    {launch(Program::Notepad, t::NOTEPAD, NOTEPAD_ICON)}
                </div>
                <button class="os-power" on:click=move |_| { ui.act(Action::ShutDown); }>"⏻ " {t::SHUT_DOWN.get(fr)}</button>
            </div>
        })
    }
}

/// The menu of a right click.
#[component]
fn ContextMenu(ui: Ui) -> impl IntoView {
    let fr = ui.fr;
    let entry = move |label: Tr, run: Callback<()>| {
        view! { <button role="menuitem" on:click=move |ev| { ev.stop_propagation(); ui.menu.set(None); run.run(()); }>{label.get(fr)}</button> }
            .into_any()
    };
    let act = move |label: Tr, a: Action| {
        entry(
            label,
            Callback::new(move |()| {
                ui.act(a.clone());
            }),
        )
    };
    move || {
        ui.menu.get().map(|(x, y, target)| {
            let entries = match target {
                Target::Item(id) if ui.run.with_untracked(|r| r.desktop.root(id)) == BIN => {
                    vec![act(t::RESTORE, Action::Restore(id))]
                }
                Target::Item(id) => vec![
                    act(t::OPEN, Action::Open(id)),
                    act(t::CUT, Action::Cut(id)),
                    act(t::COPY, Action::Copy(id)),
                    entry(t::RENAME, Callback::new(move |()| ui.renaming.set(Some(id)))),
                    act(t::DELETE, Action::Delete(id)),
                ],
                Target::Background(BIN) => vec![act(t::EMPTY_BIN, Action::EmptyBin)],
                Target::Background(f) => vec![
                    entry(t::NEW_FOLDER, Callback::new(move |()| ui.new_folder(f))),
                    act(t::PASTE, Action::Paste(f)),
                ],
            };
            view! {
                <div class="os-menu" role="menu" style:left=format!("{x}px") style:top=format!("{y}px")
                    on:contextmenu=move |ev| ev.prevent_default()>{entries}</div>
            }
        })
    }
}

/// The questions about unsaved texts.
#[component]
fn DialogBox(ui: Ui) -> impl IntoView {
    let fr = ui.fr;
    let cancel = move || {
        view! {
            <button class="button secondary" on:click=move |_| ui.dialog.set(None)>{t::CANCEL.get(fr)}</button>
        }
    };
    move || {
        ui.dialog.get().map(|d| {
            let body = match d {
                Dialog::Unsaved(w) => view! {
                    <p>{t::UNSAVED.get(fr)}</p>
                    <div class="actions">
                        <button class="button" on:click=move |_| { ui.dialog.set(None); ui.save(w, true); }>{t::SAVE.get(fr)}</button>
                        <button class="button secondary" on:click=move |_| { ui.dialog.set(None); ui.act(Action::Discard(w)); }>{t::DONT_SAVE.get(fr)}</button>
                        {cancel()}
                    </div>
                }
                .into_any(),
                Dialog::SaveAs(w, then_close) => {
                    let folder = RwSignal::new(DESKTOP);
                    let name = NodeRef::<leptos::html::Input>::new();
                    name.on_load(|i| {
                        let _ = i.focus();
                    });
                    let options = PLACES
                        .iter()
                        .filter(|p| p.0 != BIN)
                        .map(|p| view! { <option value=p.0.to_string()>{p.1.get(fr)}</option> })
                        .collect_view();
                    view! {
                        <form on:submit=move |ev| {
                            ev.prevent_default();
                            let text = name.get_untracked().map(|i| i.value()).unwrap_or_default();
                            // When refused, the question stays, with the reason below.
                            if ui.act(Action::SaveAs(w, folder.get_untracked(), text)) {
                                ui.dialog.set(None);
                                if then_close {
                                    ui.act(Action::Close(w));
                                }
                            }
                        }>
                            <h3>{t::SAVE_AS.get(fr)}</h3>
                            <label>{t::FOLDER.get(fr)}
                                <select on:change=move |ev| folder.set(event_target_value(&ev).parse().unwrap_or(DESKTOP))>{options}</select>
                            </label>
                            <label>{t::FILE_NAME.get(fr)} <input node_ref=name maxlength=MAX_NAME.to_string() autocomplete="off"/></label>
                            <div class="actions"><button class="button" type="submit">{t::SAVE.get(fr)}</button> {cancel()}</div>
                        </form>
                    }
                    .into_any()
                }
            };
            view! { <div class="os-modal" on:click=move |ev| ev.stop_propagation()><div role="dialog" aria-modal="true">{body}</div></div> }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_of_the_missions_have_their_own_picture() {
        let plain = icon(false, "txt");
        for e in ["docx", "pdf", "jpg", "png", "mp3", "xlsx", "pptx"] {
            assert_ne!(icon(false, e), plain, "{e}");
            assert_ne!(opens_with(e), "—", "{e}");
        }
    }
}
