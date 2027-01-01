//! A small simulated Windows desktop: files and folders, windows, a clipboard, the recycle
//! bin and a notepad.
//!
//! Everything a student does is an [`Action`]; [`Desktop::apply`] carries it out or says why
//! it is impossible. Sizes are bounded, because the server replays the actions.

use crate::{Tr, tr};
use serde::{Deserialize, Serialize};

/// Id of a file or folder.
pub type NodeId = u16;
/// Id of a window.
pub type WinId = u16;

/// The desktop folder.
pub const DESKTOP: NodeId = 0;
/// The documents folder.
pub const DOCUMENTS: NodeId = 1;
/// The pictures folder.
pub const PICTURES: NodeId = 2;
/// The music folder.
pub const MUSIC: NodeId = 3;
/// The USB stick.
pub const USB: NodeId = 4;
/// The recycle bin.
pub const BIN: NodeId = 5;
/// The fixed places, which cannot be moved, renamed or deleted.
pub const PLACES: [(NodeId, Tr); 6] = [
    (DESKTOP, tr("Bureau", "Desktop")),
    (DOCUMENTS, tr("Documents", "Documents")),
    (PICTURES, tr("Images", "Pictures")),
    (MUSIC, tr("Musique", "Music")),
    (USB, tr("Clé USB (E:)", "USB stick (E:)")),
    (BIN, tr("Corbeille", "Recycle bin")),
];

/// Longest file name, in characters.
pub const MAX_NAME: usize = 60;
/// Longest text in the notepad, in characters.
pub const MAX_TEXT: usize = 1_000;
const MAX_NODES: usize = 80;
const MAX_WINDOWS: usize = 6;
/// Characters Windows refuses in a file name.
const FORBIDDEN: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// A file or a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Its id.
    pub id: NodeId,
    /// The folder containing it.
    pub parent: NodeId,
    /// Its name, extension included.
    pub name: String,
    /// `true`: folder.
    pub folder: bool,
    /// The text of a text file.
    pub text: String,
    /// Where it was before being deleted.
    origin: NodeId,
}

impl Node {
    /// The extension, without the dot (`""` for folders and files without one).
    pub fn extension(&self) -> &str {
        if self.folder {
            return "";
        }
        self.name.rsplit_once('.').map_or("", |(_, e)| e)
    }

    /// The name without the extension.
    pub fn stem(&self) -> &str {
        if self.folder {
            return &self.name;
        }
        self.name.rsplit_once('.').map_or(&self.name, |(s, _)| s)
    }
}

/// What a window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum App {
    /// The file explorer on a folder (or the recycle bin).
    Explorer(NodeId),
    /// The notepad.
    Notepad {
        /// The file, once saved.
        file: Option<NodeId>,
        /// The text in the window.
        text: String,
        /// Whether it differs from the file.
        unsaved: bool,
    },
    /// A file shown by another program (a picture, a presentation…).
    Viewer(NodeId),
}

/// The size of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// Floating.
    Normal,
    /// Hidden in the taskbar.
    Minimized,
    /// The whole screen.
    Maximized,
}

/// A window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    /// Its id.
    pub id: WinId,
    /// What it shows.
    pub app: App,
    /// Its size.
    pub size: Size,
    /// Whether it was maximised before being minimised.
    was_maximized: bool,
}

/// A program of the Start menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Program {
    /// The file explorer.
    Explorer,
    /// The notepad.
    Notepad,
}

/// Something the student does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Action {
    /// Click on the Start button.
    ToggleStart,
    /// Start a program.
    Launch(Program),
    /// Open a file or a folder in a window of its own.
    Open(NodeId),
    /// Show a folder in an explorer window.
    Browse(WinId, NodeId),
    /// Hide a window in the taskbar.
    Minimize(WinId),
    /// Bring a window to the front (and back from the taskbar).
    Focus(WinId),
    /// Maximise a window, or give it back its size.
    ToggleMaximize(WinId),
    /// Close a window (refused while its text is not saved).
    Close(WinId),
    /// Close a window and lose its text.
    Discard(WinId),
    /// Create a folder in a folder.
    NewFolder(NodeId),
    /// Rename; the extension is kept.
    Rename(NodeId, String),
    /// Move into a folder.
    Move(NodeId, NodeId),
    /// Put in the clipboard, to copy.
    Copy(NodeId),
    /// Put in the clipboard, to move.
    Cut(NodeId),
    /// Paste into a folder.
    Paste(NodeId),
    /// Send to the recycle bin.
    Delete(NodeId),
    /// Take out of the recycle bin.
    Restore(NodeId),
    /// Delete for good what is in the recycle bin.
    EmptyBin,
    /// The text of a notepad window.
    Type(WinId, String),
    /// Save the file of a notepad window.
    Save(WinId),
    /// Save a notepad window as a new file in a folder.
    SaveAs(WinId, NodeId, String),
    /// Shut the computer down (refused while a text is not saved).
    ShutDown,
}

/// Why an action is impossible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Something that does not exist (any more) or makes no sense.
    Impossible,
    /// Empty or too long.
    BadName,
    /// A character Windows refuses.
    ForbiddenCharacter,
    /// Another item of the folder has this name.
    NameTaken,
    /// A folder into itself.
    IntoItself,
    /// A text is not saved.
    Unsaved,
    /// Nothing was copied.
    EmptyClipboard,
    /// Too many files or windows.
    Full,
}

impl Refusal {
    /// The explanation shown to the student.
    pub fn message(self) -> Tr {
        match self {
            Refusal::Impossible => tr("Ce n'est pas possible ici.", "That is not possible here."),
            Refusal::BadName => tr(
                "Écris un nom (60 caractères au plus).",
                "Type a name (60 characters at most).",
            ),
            Refusal::ForbiddenCharacter => tr(
                "Un nom ne peut pas contenir : \\ / : * ? \" < > |",
                "A name cannot contain: \\ / : * ? \" < > |",
            ),
            Refusal::NameTaken => tr(
                "Ce dossier contient déjà un élément de ce nom.",
                "This folder already contains an item with this name.",
            ),
            Refusal::IntoItself => tr(
                "Un dossier ne peut pas aller dans lui-même.",
                "A folder cannot go into itself.",
            ),
            Refusal::Unsaved => tr("Un texte n'est pas enregistré.", "A text is not saved."),
            Refusal::EmptyClipboard => tr(
                "Rien à coller : copie ou coupe d'abord un élément.",
                "Nothing to paste: copy or cut an item first.",
            ),
            Refusal::Full => tr(
                "Il y a déjà beaucoup d'éléments : ferme ou supprime d'abord quelque chose.",
                "There is already a lot here: close or delete something first.",
            ),
        }
    }
}

type R = Result<(), Refusal>;

/// The state of the simulated computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desktop {
    /// Files and folders (without the fixed places).
    pub nodes: Vec<Node>,
    /// Open windows, the front one last.
    pub windows: Vec<Window>,
    /// Whether the Start menu is open.
    pub start_open: bool,
    /// What was copied (`false`) or cut (`true`).
    pub clipboard: Option<(NodeId, bool)>,
    /// Whether the computer is off.
    pub off: bool,
    next_node: NodeId,
    next_window: WinId,
}

impl Desktop {
    /// A computer with these files: name and folder containing it. Names without a dot are
    /// folders. Ids are given in order from 6 (the next free one after the fixed places), so
    /// a later item can be put in an earlier folder.
    pub fn new(files: &[(&str, NodeId)]) -> Self {
        let mut d = Self {
            nodes: Vec::new(),
            windows: Vec::new(),
            start_open: false,
            clipboard: None,
            off: false,
            next_node: PLACES.len() as NodeId,
            next_window: 1,
        };
        for (name, parent) in files {
            d.add(
                (*name).to_string(),
                *parent,
                !name.contains('.'),
                String::new(),
            );
        }
        d
    }

    /// Gives a file its text (to prepare a mission).
    pub fn with_text(mut self, name: &str, text: &str) -> Self {
        if let Some(n) = self.nodes.iter_mut().find(|n| n.name == name) {
            n.text = text.to_string();
        }
        self
    }

    fn add(&mut self, name: String, parent: NodeId, folder: bool, text: String) -> NodeId {
        let id = self.next_node;
        self.next_node += 1;
        self.nodes.push(Node {
            id,
            parent,
            name,
            folder,
            text,
            origin: parent,
        });
        id
    }

    /// A file or folder.
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    fn node_mut(&mut self, id: NodeId) -> Result<&mut Node, Refusal> {
        self.nodes
            .iter_mut()
            .find(|n| n.id == id)
            .ok_or(Refusal::Impossible)
    }

    /// A window.
    pub fn window(&self, id: WinId) -> Option<&Window> {
        self.windows.iter().find(|w| w.id == id)
    }

    fn window_mut(&mut self, id: WinId) -> Result<&mut Window, Refusal> {
        self.windows
            .iter_mut()
            .find(|w| w.id == id)
            .ok_or(Refusal::Impossible)
    }

    /// The contents of a folder: folders first, then by name.
    pub fn children(&self, folder: NodeId) -> Vec<&Node> {
        let mut out: Vec<&Node> = self.nodes.iter().filter(|n| n.parent == folder).collect();
        out.sort_by_key(|n| (!n.folder, n.name.to_lowercase()));
        out
    }

    /// Whether a place or a folder exists under this id.
    fn is_folder(&self, id: NodeId) -> bool {
        usize::from(id) < PLACES.len() || self.node(id).is_some_and(|n| n.folder)
    }

    /// The fixed place containing `id` (itself, for a place).
    pub fn root(&self, mut id: NodeId) -> NodeId {
        // At most one step per node, so a damaged tree could not loop for ever.
        for _ in 0..=self.nodes.len() {
            match self.node(id) {
                Some(n) => id = n.parent,
                None => break,
            }
        }
        id
    }

    /// The folders from the fixed place down to `id`, itself included.
    pub fn path(&self, mut id: NodeId) -> Vec<NodeId> {
        let mut out = vec![id];
        while let Some(n) = self.node(id) {
            id = n.parent;
            out.insert(0, id);
            if out.len() > self.nodes.len() + 1 {
                break;
            }
        }
        out
    }

    /// Whether an item called `name` (any case) is in `folder`.
    pub fn has(&self, folder: NodeId, name: &str) -> bool {
        self.child(folder, name).is_some()
    }

    /// The item called `name` (any case) in `folder`.
    pub fn child(&self, folder: NodeId, name: &str) -> Option<&Node> {
        let name = name.to_lowercase();
        self.nodes
            .iter()
            .find(|n| n.parent == folder && n.name.to_lowercase() == name)
    }

    /// The front window, unless it is minimised.
    pub fn front(&self) -> Option<&Window> {
        self.windows
            .iter()
            .rev()
            .find(|w| w.size != Size::Minimized)
    }

    /// A name not used in `folder`: `name`, or `name (2)`, `name (3)`…
    fn free_name(&self, folder: NodeId, stem: &str, extension: &str) -> String {
        let full = |s: &str| {
            if extension.is_empty() {
                s.to_string()
            } else {
                format!("{s}.{extension}")
            }
        };
        let mut name = full(stem);
        let mut n = 2;
        while self.has(folder, &name) {
            name = full(&format!("{stem} ({n})"));
            n += 1;
        }
        name
    }

    fn checked_name(name: &str) -> Result<&str, Refusal> {
        let name = name.trim();
        if name.contains(FORBIDDEN) || name.chars().any(char::is_control) {
            return Err(Refusal::ForbiddenCharacter);
        }
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(Refusal::BadName);
        }
        Ok(name)
    }

    fn open_window(&mut self, app: App) -> R {
        if self.windows.len() >= MAX_WINDOWS {
            return Err(Refusal::Full);
        }
        let id = self.next_window;
        self.next_window += 1;
        self.windows.push(Window {
            id,
            app,
            size: Size::Normal,
            was_maximized: false,
        });
        Ok(())
    }

    fn raise(&mut self, id: WinId) {
        if let Some(i) = self.windows.iter().position(|w| w.id == id) {
            let w = self.windows.remove(i);
            self.windows.push(w);
        }
    }

    /// Closes the windows showing something deleted for good.
    fn close_orphans(&mut self) {
        let nodes = &self.nodes;
        let exists =
            |id: NodeId| usize::from(id) < PLACES.len() || nodes.iter().any(|n| n.id == id);
        for w in &mut self.windows {
            if let App::Notepad { file, unsaved, .. } = &mut w.app
                && file.is_some_and(|f| !exists(f))
            {
                // The text stays in the window, not saved anywhere.
                *file = None;
                *unsaved = true;
            }
        }
        self.windows.retain(|w| match &w.app {
            App::Explorer(f) | App::Viewer(f) => exists(*f),
            App::Notepad { .. } => true,
        });
    }

    fn move_to(&mut self, id: NodeId, folder: NodeId) -> R {
        let node = self.node(id).ok_or(Refusal::Impossible)?;
        if !self.is_folder(folder) || self.root(folder) == BIN || self.root(id) == BIN {
            return Err(Refusal::Impossible);
        }
        if node.parent == folder {
            return Ok(());
        }
        if self.path(folder).contains(&id) {
            return Err(Refusal::IntoItself);
        }
        if self.has(folder, &node.name) {
            return Err(Refusal::NameTaken);
        }
        self.node_mut(id)?.parent = folder;
        Ok(())
    }

    /// Copies an item, and what it contains, into a folder.
    fn copy_to(&mut self, id: NodeId, folder: NodeId) -> R {
        if self.path(folder).contains(&id) {
            return Err(Refusal::IntoItself);
        }
        let inside: Vec<NodeId> = self
            .nodes
            .iter()
            .filter(|n| self.path(n.id).contains(&id))
            .map(|n| n.id)
            .collect();
        if self.nodes.len() + inside.len() > MAX_NODES {
            return Err(Refusal::Full);
        }
        let mut pending = vec![(id, folder)];
        while let Some((from, to)) = pending.pop() {
            let n = self.node(from).ok_or(Refusal::Impossible)?.clone();
            let name = self.free_name(to, n.stem(), n.extension());
            let copy = self.add(name, to, n.folder, n.text);
            pending.extend(
                self.nodes
                    .iter()
                    .filter(|c| c.parent == from && inside.contains(&c.id))
                    .map(|c| (c.id, copy)),
            );
        }
        Ok(())
    }

    /// Carries out an action.
    pub fn apply(&mut self, action: &Action) -> R {
        if self.off {
            return Err(Refusal::Impossible);
        }
        // Anything but the Start button closes the Start menu, as a click elsewhere does.
        let was_open = std::mem::take(&mut self.start_open);
        let result = self.carry_out(action, was_open);
        if result.is_err() {
            self.start_open = was_open;
        }
        result
    }

    fn carry_out(&mut self, action: &Action, start_was_open: bool) -> R {
        match action {
            Action::ToggleStart => self.start_open = !start_was_open,
            Action::Launch(Program::Explorer) => self.open_window(App::Explorer(DOCUMENTS))?,
            Action::Launch(Program::Notepad) => self.open_window(App::Notepad {
                file: None,
                text: String::new(),
                unsaved: false,
            })?,
            Action::Open(id) => {
                if self.is_folder(*id) {
                    return self.open_window(App::Explorer(*id));
                }
                let n = self.node(*id).ok_or(Refusal::Impossible)?;
                if self.root(*id) == BIN {
                    return Err(Refusal::Impossible);
                }
                let app = if n.extension() == "txt" {
                    App::Notepad {
                        file: Some(*id),
                        text: n.text.clone(),
                        unsaved: false,
                    }
                } else {
                    App::Viewer(*id)
                };
                self.open_window(app)?;
            }
            Action::Browse(w, folder) => {
                if !self.is_folder(*folder) {
                    return Err(Refusal::Impossible);
                }
                match &mut self.window_mut(*w)?.app {
                    App::Explorer(f) => *f = *folder,
                    _ => return Err(Refusal::Impossible),
                }
                self.raise(*w);
            }
            Action::Minimize(w) => {
                let w = self.window_mut(*w)?;
                w.was_maximized = w.size == Size::Maximized;
                w.size = Size::Minimized;
            }
            Action::Focus(id) => {
                let w = self.window_mut(*id)?;
                if w.size == Size::Minimized {
                    w.size = if w.was_maximized {
                        Size::Maximized
                    } else {
                        Size::Normal
                    };
                }
                self.raise(*id);
            }
            Action::ToggleMaximize(id) => {
                let w = self.window_mut(*id)?;
                w.size = match w.size {
                    Size::Maximized => Size::Normal,
                    _ => Size::Maximized,
                };
                self.raise(*id);
            }
            Action::Close(id) => {
                let w = self.window(*id).ok_or(Refusal::Impossible)?;
                if matches!(w.app, App::Notepad { unsaved: true, .. }) {
                    return Err(Refusal::Unsaved);
                }
                self.windows.retain(|w| w.id != *id);
            }
            Action::Discard(id) => self.windows.retain(|w| w.id != *id),
            Action::NewFolder(folder) => {
                if !self.is_folder(*folder) || self.root(*folder) == BIN {
                    return Err(Refusal::Impossible);
                }
                if self.nodes.len() >= MAX_NODES {
                    return Err(Refusal::Full);
                }
                let name = self.free_name(*folder, "Nouveau dossier", "");
                self.add(name, *folder, true, String::new());
            }
            Action::Rename(id, name) => {
                let name = Self::checked_name(name)?;
                if self.root(*id) == BIN {
                    return Err(Refusal::Impossible);
                }
                let node = self.node(*id).ok_or(Refusal::Impossible)?;
                let ext = node.extension();
                let suffix = format!(".{ext}").to_lowercase();
                let full = if ext.is_empty() || name.to_lowercase().ends_with(&suffix) {
                    name.to_string()
                } else {
                    format!("{name}.{ext}")
                };
                if self.child(node.parent, &full).is_some_and(|n| n.id != *id) {
                    return Err(Refusal::NameTaken);
                }
                self.node_mut(*id)?.name = full;
            }
            Action::Move(id, folder) => self.move_to(*id, *folder)?,
            Action::Copy(id) | Action::Cut(id) => {
                if self.node(*id).is_none() || self.root(*id) == BIN {
                    return Err(Refusal::Impossible);
                }
                self.clipboard = Some((*id, matches!(action, Action::Cut(_))));
            }
            Action::Paste(folder) => {
                let (id, cut) = self.clipboard.ok_or(Refusal::EmptyClipboard)?;
                if self.node(id).is_none() || self.root(id) == BIN {
                    self.clipboard = None;
                    return Err(Refusal::EmptyClipboard);
                }
                if !self.is_folder(*folder) || self.root(*folder) == BIN {
                    return Err(Refusal::Impossible);
                }
                if cut {
                    self.move_to(id, *folder)?;
                    self.clipboard = None;
                } else {
                    self.copy_to(id, *folder)?;
                }
            }
            Action::Delete(id) => {
                if self.root(*id) == BIN {
                    return Err(Refusal::Impossible);
                }
                let n = self.node_mut(*id)?;
                n.origin = n.parent;
                n.parent = BIN;
            }
            Action::Restore(id) => {
                let n = self.node(*id).ok_or(Refusal::Impossible)?;
                if n.parent != BIN {
                    return Err(Refusal::Impossible);
                }
                // Its folder may have been deleted since.
                let to = if self.is_folder(n.origin) && self.root(n.origin) != BIN {
                    n.origin
                } else {
                    DESKTOP
                };
                let name = self.free_name(to, n.stem(), n.extension());
                let n = self.node_mut(*id)?;
                n.parent = to;
                n.name = name;
            }
            Action::EmptyBin => {
                let gone: Vec<NodeId> = self
                    .nodes
                    .iter()
                    .filter(|n| self.root(n.id) == BIN)
                    .map(|n| n.id)
                    .collect();
                self.nodes.retain(|n| !gone.contains(&n.id));
                self.close_orphans();
            }
            Action::Type(id, text) => {
                if text.chars().count() > MAX_TEXT {
                    return Err(Refusal::Full);
                }
                let App::Notepad {
                    text: old, unsaved, ..
                } = &mut self.window_mut(*id)?.app
                else {
                    return Err(Refusal::Impossible);
                };
                if old != text {
                    old.clone_from(text);
                    *unsaved = true;
                }
            }
            Action::Save(id) => {
                let App::Notepad {
                    file: Some(f),
                    text,
                    ..
                } = self.window(*id).ok_or(Refusal::Impossible)?.app.clone()
                else {
                    return Err(Refusal::Impossible);
                };
                self.node_mut(f)?.text = text;
                self.mark_saved(*id, f)?;
            }
            Action::SaveAs(id, folder, name) => {
                let App::Notepad { text, .. } =
                    self.window(*id).ok_or(Refusal::Impossible)?.app.clone()
                else {
                    return Err(Refusal::Impossible);
                };
                if !self.is_folder(*folder) || self.root(*folder) == BIN {
                    return Err(Refusal::Impossible);
                }
                if self.nodes.len() >= MAX_NODES {
                    return Err(Refusal::Full);
                }
                let name = Self::checked_name(name)?;
                let full = if name.to_lowercase().ends_with(".txt") {
                    name.to_string()
                } else {
                    format!("{name}.txt")
                };
                if self.has(*folder, &full) {
                    return Err(Refusal::NameTaken);
                }
                let f = self.add(full, *folder, false, text);
                self.mark_saved(*id, f)?;
            }
            Action::ShutDown => {
                let unsaved = |w: &Window| matches!(w.app, App::Notepad { unsaved: true, .. });
                if self.windows.iter().any(unsaved) {
                    return Err(Refusal::Unsaved);
                }
                self.windows.clear();
                self.off = true;
            }
        }
        Ok(())
    }

    fn mark_saved(&mut self, id: WinId, saved_as: NodeId) -> R {
        if let App::Notepad { file, unsaved, .. } = &mut self.window_mut(id)?.app {
            *file = Some(saved_as);
            *unsaved = false;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn pc() -> Desktop {
        // 6: a folder, 7: a file, 8: a file in the folder
        Desktop::new(&[("École", DESKTOP), ("notes.txt", DESKTOP), ("photo.jpg", 6)])
    }

    #[test]
    fn renaming_keeps_the_extension_and_refuses_bad_names() {
        let mut d = pc();
        d.apply(&Action::Rename(7, "Maths".into())).expect("ok");
        assert!(d.has(DESKTOP, "maths.txt"));
        d.apply(&Action::Rename(7, "Sciences.TXT".into()))
            .expect("ok");
        assert!(d.has(DESKTOP, "Sciences.txt"));
        assert_eq!(
            d.apply(&Action::Rename(7, "a/b".into())),
            Err(Refusal::ForbiddenCharacter)
        );
        assert_eq!(
            d.apply(&Action::Rename(7, "  ".into())),
            Err(Refusal::BadName)
        );
        d.apply(&Action::NewFolder(DESKTOP)).expect("ok");
        assert_eq!(
            d.apply(&Action::Rename(6, "nouveau dossier".into())),
            Err(Refusal::NameTaken)
        );
        assert_eq!(
            d.apply(&Action::Rename(DOCUMENTS, "x".into())),
            Err(Refusal::Impossible)
        );
    }

    #[test]
    fn copying_keeps_the_original_and_cutting_does_not() {
        let mut d = pc();
        assert_eq!(d.apply(&Action::Paste(USB)), Err(Refusal::EmptyClipboard));
        d.apply(&Action::Copy(6)).expect("ok");
        d.apply(&Action::Paste(USB)).expect("ok");
        let copy = d.child(USB, "École").expect("copied").id;
        assert!(d.has(copy, "photo.jpg") && d.has(6, "photo.jpg"));
        assert_eq!(d.apply(&Action::Paste(6)), Err(Refusal::IntoItself));
        d.apply(&Action::Cut(7)).expect("ok");
        d.apply(&Action::Paste(6)).expect("ok");
        assert!(!d.has(DESKTOP, "notes.txt") && d.has(6, "notes.txt"));
        assert_eq!(d.apply(&Action::Paste(USB)), Err(Refusal::EmptyClipboard));
        assert_eq!(d.apply(&Action::Move(6, 6)), Err(Refusal::IntoItself));
    }

    #[test]
    fn the_bin_gives_back_or_forgets() {
        let mut d = pc();
        d.apply(&Action::Delete(8)).expect("ok");
        d.apply(&Action::Delete(6)).expect("ok");
        // Its folder is in the bin too: it goes to the desktop.
        d.apply(&Action::Restore(8)).expect("ok");
        assert!(d.has(DESKTOP, "photo.jpg"));
        d.apply(&Action::Open(BIN)).expect("ok");
        d.apply(&Action::EmptyBin).expect("ok");
        assert!(d.node(6).is_none());
        assert_eq!(d.apply(&Action::Restore(6)), Err(Refusal::Impossible));
        assert_eq!(d.windows.len(), 1);
    }

    #[test]
    fn unsaved_text_is_protected() {
        let mut d = pc();
        d.apply(&Action::ToggleStart).expect("ok");
        d.apply(&Action::Launch(Program::Notepad)).expect("ok");
        assert!(!d.start_open);
        let w = d.windows[0].id;
        d.apply(&Action::Type(w, "Bonjour".into())).expect("ok");
        assert_eq!(d.apply(&Action::Close(w)), Err(Refusal::Unsaved));
        assert_eq!(d.apply(&Action::ShutDown), Err(Refusal::Unsaved));
        assert_eq!(
            d.apply(&Action::Save(w)),
            Err(Refusal::Impossible),
            "no file yet"
        );
        assert_eq!(
            d.apply(&Action::SaveAs(w, DESKTOP, "notes".into())),
            Err(Refusal::NameTaken)
        );
        d.apply(&Action::SaveAs(w, DOCUMENTS, "lettre".into()))
            .expect("ok");
        assert_eq!(
            d.child(DOCUMENTS, "lettre.txt").map(|n| n.text.as_str()),
            Some("Bonjour")
        );
        d.apply(&Action::ShutDown).expect("ok");
        assert!(d.off);
        assert_eq!(d.apply(&Action::ToggleStart), Err(Refusal::Impossible));
    }

    #[test]
    fn windows_come_back_as_they_were() {
        let mut d = pc();
        d.apply(&Action::Open(6)).expect("ok");
        let w = d.windows[0].id;
        d.apply(&Action::ToggleMaximize(w)).expect("ok");
        d.apply(&Action::Minimize(w)).expect("ok");
        assert!(d.front().is_none());
        d.apply(&Action::Focus(w)).expect("ok");
        assert_eq!(d.windows[0].size, Size::Maximized);
    }

    fn any_action() -> impl Strategy<Value = Action> {
        let id = 0u16..14;
        let w = 0u16..5;
        prop_oneof![
            id.clone().prop_map(Action::Open),
            id.clone().prop_map(Action::NewFolder),
            (id.clone(), id.clone()).prop_map(|(a, b)| Action::Move(a, b)),
            id.clone().prop_map(Action::Copy),
            id.clone().prop_map(Action::Cut),
            id.clone().prop_map(Action::Paste),
            id.clone().prop_map(Action::Delete),
            id.clone().prop_map(Action::Restore),
            Just(Action::EmptyBin),
            (w.clone(), id.clone()).prop_map(|(w, i)| Action::Browse(w, i)),
            (w.clone(), "[a-c]{1,2}").prop_map(|(w, t)| Action::Type(w, t)),
            (w.clone(), id.clone(), "[a-c]").prop_map(|(w, i, n)| Action::SaveAs(w, i, n)),
            w.clone().prop_map(Action::Save),
            w.prop_map(Action::Close),
            (id, "[a-c]").prop_map(|(i, n)| Action::Rename(i, n)),
        ]
    }

    proptest! {
        /// Whatever is done, every item stays in an existing folder, without loops and
        /// without two items of the same name.
        #[test]
        fn the_files_stay_a_tree(actions in proptest::collection::vec(any_action(), 0..60)) {
            let mut d = pc();
            for a in &actions {
                let _ = d.apply(a);
                prop_assert!(d.nodes.len() <= MAX_NODES);
                for n in &d.nodes {
                    prop_assert!(usize::from(d.root(n.id)) < PLACES.len());
                    prop_assert!(d.is_folder(n.parent));
                    let twins = d.nodes.iter().filter(|m| m.parent == n.parent && m.name.to_lowercase() == n.name.to_lowercase()).count();
                    prop_assert!(twins == 1 || n.parent == BIN);
                }
            }
        }
    }
}
