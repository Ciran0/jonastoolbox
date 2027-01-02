//! The style of an element: which properties exist and what their values mean.

use crate::color::{self, Color};
use crate::css::Value;

/// Width of the drawing, in pixels.
pub const WIDTH: f32 = 400.0;
/// Height of the drawing, in pixels.
pub const HEIGHT: f32 = 300.0;

/// A length: pixels plus a percentage (0.5 = 50 %).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Len {
    /// Pixels.
    pub px: f32,
    /// Share of the reference size.
    pub pct: f32,
}

impl Len {
    /// So many pixels.
    pub const fn px(px: f32) -> Self {
        Self { px, pct: 0.0 }
    }

    /// The length in pixels.
    pub fn of(self, reference: f32) -> f32 {
        self.px + self.pct * reference
    }
}

/// `display`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Display {
    None,
    Inline,
    Block,
    InlineBlock,
    Flex,
    InlineFlex,
    Grid,
    InlineGrid,
}

/// `position`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Position {
    Static,
    Relative,
    Absolute,
    Fixed,
    Sticky,
}

/// Alignment keywords, shared by all alignment properties.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(missing_docs)]
pub enum Align {
    #[default]
    Normal,
    Start,
    End,
    FlexStart,
    FlexEnd,
    Center,
    Baseline,
    Stretch,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// The size of a grid track.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub enum Track {
    Auto,
    Fr(f32),
    Len(Len),
}

/// A start or end line in a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(missing_docs)]
pub enum Line {
    #[default]
    Auto,
    At(i16),
    Span(u16),
}

/// The shape of a gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Angle in radians, 0 = to the top.
    Linear(f32),
    /// Towards a corner: signs of x and y.
    Corner(f32, f32),
    /// Circle or ellipse: size and centre.
    Radial {
        /// Same radius on both axes.
        circle: bool,
        /// Its size.
        size: RadialSize,
        /// Its centre.
        at: [Len; 2],
    },
    /// Starting angle in radians, and centre.
    Conic(f32, [Len; 2]),
}

/// The size of a radial gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub enum RadialSize {
    FarthestCorner,
    FarthestSide,
    ClosestCorner,
    ClosestSide,
    Exact(Len, Len),
}

/// A gradient. Positions of a conic gradient are shares of a turn.
#[derive(Debug, Clone, PartialEq)]
pub struct Gradient {
    /// Its shape.
    pub shape: Shape,
    /// Colours and their positions.
    pub stops: Vec<(Color, Option<Len>)>,
    /// `repeating-…`.
    pub repeating: bool,
}

/// `background-size`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub enum BgSize {
    Auto,
    Exact(Option<Len>, Option<Len>),
}

/// One background image and how it is laid.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// The image; `None` for `none`.
    pub image: Option<Gradient>,
    /// Its position.
    pub position: [Len; 2],
    /// Its size.
    pub size: BgSize,
    /// Whether it repeats on each axis.
    pub repeat: [bool; 2],
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            image: None,
            position: [Len::default(); 2],
            size: BgSize::Auto,
            repeat: [true; 2],
        }
    }
}

/// A `box-shadow`.
#[derive(Debug, Clone, PartialEq)]
pub struct Shadow {
    /// Offset.
    pub x: f32,
    /// Offset.
    pub y: f32,
    /// Blur radius.
    pub blur: f32,
    /// Growth.
    pub spread: f32,
    /// Colour.
    pub color: Color,
    /// Inside the box.
    pub inset: bool,
}

/// `clip-path`.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub enum ClipPath {
    Ellipse {
        /// `None`: the closest side.
        radius: [Option<Len>; 2],
        circle: bool,
        at: [Len; 2],
    },
    Polygon(Vec<[Len; 2]>),
    Inset([Len; 4], Len),
}

/// One function of `transform`. Angles are in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(missing_docs)]
pub enum Transform {
    Translate(Len, Len),
    Rotate(f32),
    Scale(f32, f32),
    Skew(f32, f32),
    Matrix([f32; 6]),
}

/// All the properties of an element.
#[derive(Debug, Clone, PartialEq)]
#[allow(missing_docs)]
pub struct Style {
    pub display: Display,
    pub position: Position,
    /// top, right, bottom, left; `None`: auto. The same order everywhere below.
    pub inset: [Option<Len>; 4],
    pub margin: [Option<Len>; 4],
    pub padding: [Len; 4],
    pub border_width: [f32; 4],
    /// `None`: the text colour.
    pub border_color: [Option<Color>; 4],
    pub border_on: [bool; 4],
    pub size: [Option<Len>; 2],
    pub min_size: [Option<Len>; 2],
    pub max_size: [Option<Len>; 2],
    pub aspect_ratio: Option<f32>,
    pub border_box: bool,
    pub column: bool,
    pub reverse: bool,
    pub wrap: bool,
    pub grow: f32,
    pub shrink: f32,
    pub basis: Option<Len>,
    pub gap: [Len; 2],
    pub align_items: Align,
    pub align_self: Option<Align>,
    pub align_content: Align,
    pub justify_content: Align,
    pub justify_items: Align,
    pub justify_self: Option<Align>,
    pub columns: Vec<Track>,
    pub rows: Vec<Track>,
    /// Column start, column end, row start, row end.
    pub grid_lines: [Line; 4],
    /// Top left, top right, bottom right, bottom left: horizontal and vertical.
    pub radius: [[Len; 2]; 4],
    pub background: Color,
    pub layers: Vec<Layer>,
    pub shadows: Vec<Shadow>,
    pub outline: Option<(f32, Option<Color>)>,
    pub outline_offset: f32,
    pub opacity: f32,
    pub clip: bool,
    pub visible: bool,
    pub transform: Vec<Transform>,
    pub translate: Option<Transform>,
    pub rotate: Option<Transform>,
    pub scale: Option<Transform>,
    pub origin: [Len; 2],
    pub clip_path: Option<ClipPath>,
    pub z_index: Option<i32>,
    pub content: bool,
    // Text: not drawn, but inherited and checked by the exercises.
    pub color: Color,
    pub font_size: f32,
    /// Other properties of text, as written.
    pub text: Vec<(String, Vec<Value>)>,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            display: Display::Inline,
            position: Position::Static,
            inset: [None; 4],
            margin: [Some(Len::default()); 4],
            padding: [Len::default(); 4],
            border_width: [3.0; 4],
            border_color: [None; 4],
            border_on: [false; 4],
            size: [None; 2],
            min_size: [None; 2],
            max_size: [None; 2],
            aspect_ratio: None,
            border_box: false,
            column: false,
            reverse: false,
            wrap: false,
            grow: 0.0,
            shrink: 1.0,
            basis: None,
            gap: [Len::default(); 2],
            align_items: Align::Normal,
            align_self: None,
            align_content: Align::Normal,
            justify_content: Align::Normal,
            justify_items: Align::Normal,
            justify_self: None,
            columns: Vec::new(),
            rows: Vec::new(),
            grid_lines: [Line::Auto; 4],
            radius: [[Len::default(); 2]; 4],
            background: [0.0; 4],
            layers: Vec::new(),
            shadows: Vec::new(),
            outline: None,
            outline_offset: 0.0,
            opacity: 1.0,
            clip: false,
            visible: true,
            transform: Vec::new(),
            translate: None,
            rotate: None,
            scale: None,
            origin: [Len { px: 0.0, pct: 0.5 }; 2],
            clip_path: None,
            z_index: None,
            content: false,
            color: [0.0, 0.0, 0.0, 1.0],
            font_size: 16.0,
            text: Vec::new(),
        }
    }
}

/// Why a declaration has no effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Bad {
    UnknownProperty,
    Value,
    Unit,
    /// Correct, but not drawn here.
    Unsupported,
}

type Res<T> = Result<T, Bad>;

/// Properties of text and others that change nothing in a drawing.
const TEXT: &[&str] = &[
    "font-family",
    "font-weight",
    "font-style",
    "font-variant",
    "font",
    "text-align",
    "text-decoration",
    "text-decoration-line",
    "text-decoration-color",
    "text-decoration-style",
    "text-transform",
    "text-indent",
    "text-shadow",
    "letter-spacing",
    "word-spacing",
    "line-height",
    "white-space",
    "word-break",
    "overflow-wrap",
    "text-overflow",
    "list-style",
    "list-style-type",
    "list-style-position",
    "cursor",
    "user-select",
    "pointer-events",
    "scroll-behavior",
    "object-fit",
    "caret-color",
    "accent-color",
    "color-scheme",
    "quotes",
    "vertical-align",
    "will-change",
    "backface-visibility",
    "direction",
    "border-collapse",
    "border-spacing",
    "font-feature-settings",
    "resize",
    "box-decoration-break",
];

/// Text properties that children do not inherit.
const NOT_INHERITED: &[&str] = &[
    "text-decoration",
    "text-decoration-line",
    "text-decoration-color",
    "text-decoration-style",
    "vertical-align",
    "object-fit",
    "user-select",
    "text-overflow",
    "will-change",
    "backface-visibility",
    "scroll-behavior",
    "resize",
    "box-decoration-break",
];

/// Properties that exist but are not drawn.
const UNSUPPORTED: &[&str] = &[
    "filter",
    "backdrop-filter",
    "mix-blend-mode",
    "background-blend-mode",
    "isolation",
    "float",
    "clear",
    "animation",
    "animation-name",
    "animation-duration",
    "animation-delay",
    "animation-iteration-count",
    "animation-direction",
    "animation-timing-function",
    "animation-fill-mode",
    "transition",
    "transition-property",
    "transition-duration",
    "transition-delay",
    "transition-timing-function",
    "mask",
    "mask-image",
    "mask-size",
    "mask-position",
    "mask-repeat",
    "perspective",
    "perspective-origin",
    "transform-style",
    "border-image",
    "columns",
    "column-count",
    "column-width",
    "column-rule",
    "background-attachment",
    "background-origin",
    "background-clip",
    "-webkit-background-clip",
    "-webkit-box-reflect",
    "-webkit-mask",
    "zoom",
    "writing-mode",
    "shape-outside",
    "offset-path",
    "grid-template-areas",
    "grid-area",
    "grid-auto-flow",
    "grid-auto-rows",
    "grid-auto-columns",
    "grid-template",
    "grid",
    "contain",
    "clip",
    "all",
    "order",
    "table-layout",
    "container",
    "container-type",
];

/// Properties that are drawn.
const DRAWN: &[&str] = &[
    "display",
    "position",
    "top",
    "right",
    "bottom",
    "left",
    "inset",
    "margin",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "margin-inline",
    "margin-block",
    "padding",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "padding-inline",
    "padding-block",
    "border",
    "border-top",
    "border-right",
    "border-bottom",
    "border-left",
    "border-width",
    "border-style",
    "border-color",
    "border-top-width",
    "border-right-width",
    "border-bottom-width",
    "border-left-width",
    "border-top-style",
    "border-right-style",
    "border-bottom-style",
    "border-left-style",
    "border-top-color",
    "border-right-color",
    "border-bottom-color",
    "border-left-color",
    "width",
    "height",
    "min-width",
    "min-height",
    "max-width",
    "max-height",
    "aspect-ratio",
    "box-sizing",
    "flex",
    "flex-direction",
    "flex-wrap",
    "flex-flow",
    "flex-grow",
    "flex-shrink",
    "flex-basis",
    "gap",
    "row-gap",
    "column-gap",
    "align-items",
    "align-self",
    "align-content",
    "justify-content",
    "justify-items",
    "justify-self",
    "place-items",
    "place-content",
    "place-self",
    "grid-template-columns",
    "grid-template-rows",
    "grid-column",
    "grid-row",
    "grid-column-start",
    "grid-column-end",
    "grid-row-start",
    "grid-row-end",
    "border-radius",
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-right-radius",
    "border-bottom-left-radius",
    "background",
    "background-color",
    "background-image",
    "background-size",
    "background-position",
    "background-repeat",
    "box-shadow",
    "outline",
    "outline-width",
    "outline-color",
    "outline-style",
    "outline-offset",
    "opacity",
    "overflow",
    "overflow-x",
    "overflow-y",
    "visibility",
    "transform",
    "transform-origin",
    "translate",
    "rotate",
    "scale",
    "clip-path",
    "z-index",
    "content",
    "color",
    "font-size",
];

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];
const CORNERS: [&str; 4] = ["top-left", "top-right", "bottom-right", "bottom-left"];

/// The known property closest to a misspelt one.
pub fn closest(name: &str) -> Option<&'static str> {
    let limit = (name.chars().count() / 3).clamp(1, 3);
    DRAWN
        .iter()
        .chain(TEXT)
        .map(|p| (distance(name, p), *p))
        .filter(|(d, _)| *d <= limit)
        .min()
        .map(|(_, p)| p)
}

/// Number of letters to add, remove, change or swap to go from one word to the other.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().take(40).collect(), b.chars().collect());
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            rows[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let change = usize::from(a[i - 1] != b[j - 1]);
                let mut d = (rows[i - 1][j] + 1)
                    .min(rows[i][j - 1] + 1)
                    .min(rows[i - 1][j - 1] + change);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    d = d.min(rows[i - 2][j - 2] + 1);
                }
                d
            };
        }
    }
    rows[a.len()][b.len()]
}

impl Style {
    /// The starting style of a child: inherited properties only.
    pub fn inherit(parent: &Style) -> Self {
        Self {
            color: parent.color,
            font_size: parent.font_size,
            visible: parent.visible,
            text: parent
                .text
                .iter()
                .filter(|(n, _)| !NOT_INHERITED.contains(&n.as_str()))
                .cloned()
                .collect(),
            ..Self::default()
        }
    }

    /// Applies a declaration (variables already replaced).
    pub fn apply(&mut self, name: &str, v: &[Value], parent: &Style) -> Res<()> {
        if let [Value::Ident(k)] = v
            && matches!(k.as_str(), "inherit" | "initial" | "unset" | "revert")
        {
            let from = if k == "inherit" {
                parent.clone()
            } else {
                Style::default()
            };
            return self.copy(name, &from);
        }
        let em = if name == "font-size" {
            parent.font_size
        } else {
            self.font_size
        };
        let r = Reader { em };
        if let Some(i) = SIDES.iter().position(|s| *s == name) {
            self.inset[i] = r.auto(one(v)?)?;
            return Ok(());
        }
        match name {
            "display" => {
                self.display = match word(v)? {
                    "none" => Display::None,
                    "block" | "flow-root" | "list-item" => Display::Block,
                    "inline" => Display::Inline,
                    "inline-block" => Display::InlineBlock,
                    "flex" => Display::Flex,
                    "inline-flex" => Display::InlineFlex,
                    "grid" => Display::Grid,
                    "inline-grid" => Display::InlineGrid,
                    "contents" | "table" | "table-cell" | "table-row" | "inline-table" => {
                        return Err(Bad::Unsupported);
                    }
                    _ => return Err(Bad::Value),
                }
            }
            "position" => {
                self.position = match word(v)? {
                    "static" => Position::Static,
                    "relative" => Position::Relative,
                    "absolute" => Position::Absolute,
                    "fixed" => Position::Fixed,
                    "sticky" => Position::Sticky,
                    _ => return Err(Bad::Value),
                }
            }
            "inset" => self.inset = four(v, |x| r.auto(x))?,
            "margin" => self.margin = four(v, |x| r.auto(x))?,
            "margin-inline" | "margin-block" => {
                let [a, b] = two(v, |x| r.auto(x))?;
                let first = if name == "margin-block" { 0 } else { 3 };
                self.margin[first] = a;
                self.margin[if first == 0 { 2 } else { 1 }] = b;
            }
            "padding" => self.padding = four(v, |x| r.positive(x))?,
            "padding-inline" | "padding-block" => {
                let [a, b] = two(v, |x| r.positive(x))?;
                let first = if name == "padding-block" { 0 } else { 3 };
                self.padding[first] = a;
                self.padding[if first == 0 { 2 } else { 1 }] = b;
            }
            "border" => {
                let (w, on, c) = r.border(v)?;
                self.border_width = [w; 4];
                self.border_on = [on; 4];
                self.border_color = [c; 4];
            }
            "border-width" => self.border_width = four(v, |x| r.border_width(x))?,
            "border-style" => self.border_on = four(v, border_style)?,
            "border-color" => self.border_color = four(v, border_color)?,
            "width" => self.size[0] = r.size(one(v)?)?,
            "height" => self.size[1] = r.size(one(v)?)?,
            "min-width" => self.min_size[0] = r.size(one(v)?)?,
            "min-height" => self.min_size[1] = r.size(one(v)?)?,
            "max-width" => self.max_size[0] = r.size(one(v)?)?,
            "max-height" => self.max_size[1] = r.size(one(v)?)?,
            "aspect-ratio" => {
                self.aspect_ratio = match v {
                    [Value::Ident(a)] if a == "auto" => None,
                    [a] => Some(number(a)?),
                    [a, Value::Delim('/'), b] => Some(number(a)? / number(b)?),
                    _ => return Err(Bad::Value),
                }
                .filter(|x| x.is_finite() && *x > 0.0);
            }
            "box-sizing" => {
                self.border_box = match word(v)? {
                    "border-box" => true,
                    "content-box" => false,
                    _ => return Err(Bad::Value),
                }
            }
            "flex" => match v {
                [Value::Ident(k)] if k == "none" => {
                    (self.grow, self.shrink, self.basis) = (0.0, 0.0, None);
                }
                [Value::Ident(k)] if k == "auto" => {
                    (self.grow, self.shrink, self.basis) = (1.0, 1.0, None);
                }
                _ => {
                    let (mut numbers, mut basis) = (Vec::new(), Some(Len::default()));
                    for x in v {
                        match x {
                            Value::Num(n, u) if u.is_empty() && numbers.len() < 2 => {
                                numbers.push(n.max(0.0));
                            }
                            x => basis = r.size(x)?,
                        }
                    }
                    self.grow = numbers.first().copied().unwrap_or(1.0);
                    self.shrink = numbers.get(1).copied().unwrap_or(1.0);
                    self.basis = basis;
                }
            },
            "flex-grow" => self.grow = number(one(v)?)?.max(0.0),
            "flex-shrink" => self.shrink = number(one(v)?)?.max(0.0),
            "flex-basis" => self.basis = r.size(one(v)?)?,
            "flex-direction" | "flex-wrap" | "flex-flow" => {
                for x in v {
                    match ident(x)? {
                        "row" => (self.column, self.reverse) = (false, false),
                        "row-reverse" => (self.column, self.reverse) = (false, true),
                        "column" => (self.column, self.reverse) = (true, false),
                        "column-reverse" => (self.column, self.reverse) = (true, true),
                        "wrap" => self.wrap = true,
                        "nowrap" => self.wrap = false,
                        "wrap-reverse" => return Err(Bad::Unsupported),
                        _ => return Err(Bad::Value),
                    }
                }
            }
            "gap" => self.gap = two(v, |x| r.positive(x))?,
            "row-gap" => self.gap[0] = r.positive(one(v)?)?,
            "column-gap" => self.gap[1] = r.positive(one(v)?)?,
            "align-items" => self.align_items = align(one(v)?)?,
            "align-self" => self.align_self = align_self(one(v)?)?,
            "align-content" => self.align_content = align(one(v)?)?,
            "justify-content" => self.justify_content = align(one(v)?)?,
            "justify-items" => self.justify_items = align(one(v)?)?,
            "justify-self" => self.justify_self = align_self(one(v)?)?,
            "place-items" => [self.align_items, self.justify_items] = two(v, align)?,
            "place-content" => [self.align_content, self.justify_content] = two(v, align)?,
            "place-self" => [self.align_self, self.justify_self] = two(v, align_self)?,
            "grid-template-columns" => self.columns = r.tracks(v)?,
            "grid-template-rows" => self.rows = r.tracks(v)?,
            "grid-column" | "grid-row" => {
                let first = if name == "grid-column" { 0 } else { 2 };
                let mut parts = v.split(|x| *x == Value::Delim('/'));
                self.grid_lines[first] = grid_line(parts.next().unwrap_or_default())?;
                self.grid_lines[first + 1] = match parts.next() {
                    Some(p) => grid_line(p)?,
                    None => Line::Auto,
                };
            }
            "grid-column-start" => self.grid_lines[0] = grid_line(v)?,
            "grid-column-end" => self.grid_lines[1] = grid_line(v)?,
            "grid-row-start" => self.grid_lines[2] = grid_line(v)?,
            "grid-row-end" => self.grid_lines[3] = grid_line(v)?,
            "border-radius" => {
                let mut parts = v.split(|x| *x == Value::Delim('/'));
                let h = four(parts.next().unwrap_or_default(), |x| r.positive(x))?;
                let vertical = match parts.next() {
                    Some(p) => four(p, |x| r.positive(x))?,
                    None => h,
                };
                for i in 0..4 {
                    self.radius[i] = [h[i], vertical[i]];
                }
            }
            "background" => self.read_background(&r, v)?,
            "background-color" => self.background = self.own_color(one(v)?)?,
            "background-image" => {
                let images = v
                    .split(|x| *x == Value::Delim(','))
                    .map(|p| match p {
                        [Value::Ident(k)] if k == "none" => Ok(None),
                        [x] => r.gradient(x).map(Some),
                        _ => Err(Bad::Value),
                    })
                    .collect::<Res<Vec<_>>>()?;
                let old = std::mem::take(&mut self.layers);
                self.layers = images
                    .into_iter()
                    .enumerate()
                    .map(|(i, image)| Layer {
                        image,
                        ..old.get(i % old.len().max(1)).cloned().unwrap_or_default()
                    })
                    .collect();
            }
            "background-size" => self.each_layer(v, |p, l| {
                l.size = r.bg_size(p)?;
                Ok(())
            })?,
            "background-position" => self.each_layer(v, |p, l| {
                l.position = r.position(p)?;
                Ok(())
            })?,
            "background-repeat" => self.each_layer(v, |p, l| {
                l.repeat = bg_repeat(p)?;
                Ok(())
            })?,
            "box-shadow" => {
                self.shadows = if matches!(v, [Value::Ident(k)] if k == "none") {
                    Vec::new()
                } else {
                    v.split(|x| *x == Value::Delim(','))
                        .map(|p| self.read_shadow(&r, p))
                        .collect::<Res<_>>()?
                }
            }
            "outline" => {
                let (w, on, c) = r.border(v)?;
                self.outline = on.then_some((w, c));
            }
            "outline-width" => {
                let w = r.border_width(one(v)?)?;
                self.outline = self.outline.map(|(_, c)| (w, c));
            }
            "outline-color" => {
                let c = border_color(one(v)?)?;
                self.outline = self.outline.map(|(w, _)| (w, c));
            }
            "outline-style" => {
                let on = border_style(one(v)?)?;
                self.outline = on.then(|| self.outline.unwrap_or((3.0, None)));
            }
            "outline-offset" => self.outline_offset = r.pixels(one(v)?)?,
            "opacity" => {
                self.opacity = match one(v)? {
                    Value::Num(n, u) if u == "%" => n / 100.0,
                    x => number(x)?,
                }
                .clamp(0.0, 1.0);
            }
            "overflow" | "overflow-x" | "overflow-y" => {
                self.clip = match ident(v.first().ok_or(Bad::Value)?)? {
                    "hidden" | "clip" | "auto" | "scroll" => true,
                    "visible" => false,
                    _ => return Err(Bad::Value),
                }
            }
            "visibility" => {
                self.visible = match word(v)? {
                    "visible" => true,
                    "hidden" | "collapse" => false,
                    _ => return Err(Bad::Value),
                }
            }
            "transform" => {
                self.transform = if matches!(v, [Value::Ident(k)] if k == "none") {
                    Vec::new()
                } else {
                    v.iter().map(|x| r.transform(x)).collect::<Res<_>>()?
                }
            }
            "transform-origin" => self.origin = r.position(&v[..v.len().min(2)])?,
            "translate" => {
                let [x, y] = match v {
                    [x] => [r.len(x)?, Len::default()],
                    [x, y] => [r.len(x)?, r.len(y)?],
                    _ => return Err(Bad::Value),
                };
                self.translate = Some(Transform::Translate(x, y));
            }
            "rotate" => self.rotate = Some(Transform::Rotate(angle(one(v)?)?)),
            "scale" => {
                let [x, y] = two(v, factor)?;
                self.scale = Some(Transform::Scale(x, y));
            }
            "clip-path" => {
                self.clip_path = match one(v)? {
                    Value::Ident(k) if k == "none" => None,
                    Value::Func(name, args) => Some(r.clip_path(name, args)?),
                    _ => return Err(Bad::Value),
                }
            }
            "z-index" => {
                self.z_index = match one(v)? {
                    Value::Ident(k) if k == "auto" => None,
                    x => Some(number(x)? as i32),
                }
            }
            "content" => {
                self.content = !matches!(v, [Value::Ident(k)] if k == "none" || k == "normal");
            }
            "color" => {
                self.color = match one(v)? {
                    Value::Ident(k) if k == "currentcolor" => parent.color,
                    x => color::parse(x).ok_or(Bad::Value)?,
                }
            }
            "font-size" => {
                self.font_size = match one(v)? {
                    Value::Ident(k) => match k.as_str() {
                        "xx-small" => 9.0,
                        "x-small" => 10.0,
                        "small" => 13.0,
                        "medium" => 16.0,
                        "large" => 18.0,
                        "x-large" => 24.0,
                        "xx-large" => 32.0,
                        "smaller" => parent.font_size / 1.2,
                        "larger" => parent.font_size * 1.2,
                        _ => return Err(Bad::Value),
                    },
                    x => r.positive(x)?.of(parent.font_size),
                }
                .clamp(0.0, 1_000.0);
            }
            _ => return self.apply_other(name, v, &r),
        }
        Ok(())
    }

    /// Properties named after a side or a corner, and those that are not drawn.
    fn apply_other(&mut self, name: &str, v: &[Value], r: &Reader) -> Res<()> {
        for (i, side) in SIDES.iter().enumerate() {
            if name.strip_prefix("margin-") == Some(side) {
                self.margin[i] = r.auto(one(v)?)?;
                return Ok(());
            }
            if name.strip_prefix("padding-") == Some(side) {
                self.padding[i] = r.positive(one(v)?)?;
                return Ok(());
            }
            let Some(rest) = name
                .strip_prefix("border-")
                .and_then(|n| n.strip_prefix(side))
            else {
                continue;
            };
            match rest {
                "" => {
                    (
                        self.border_width[i],
                        self.border_on[i],
                        self.border_color[i],
                    ) = r.border(v)?;
                }
                "-width" => self.border_width[i] = r.border_width(one(v)?)?,
                "-style" => self.border_on[i] = border_style(one(v)?)?,
                "-color" => self.border_color[i] = border_color(one(v)?)?,
                _ => continue,
            }
            return Ok(());
        }
        for (i, corner) in CORNERS.iter().enumerate() {
            if name == format!("border-{corner}-radius") {
                self.radius[i] = two(v, |x| r.positive(x))?;
                return Ok(());
            }
        }
        if TEXT.contains(&name) {
            self.text.retain(|(n, _)| n != name);
            self.text.push((name.to_string(), v.to_vec()));
            self.text.sort_by(|a, b| a.0.cmp(&b.0));
            return Ok(());
        }
        Err(if UNSUPPORTED.contains(&name) || name.starts_with('-') {
            Bad::Unsupported
        } else {
            Bad::UnknownProperty
        })
    }

    /// `inherit` and `initial`: copies a property from another style.
    fn copy(&mut self, name: &str, from: &Style) -> Res<()> {
        match name {
            "display" => self.display = from.display,
            "position" => self.position = from.position,
            "margin" => self.margin = from.margin,
            "padding" => self.padding = from.padding,
            "inset" => self.inset = from.inset,
            "top" => self.inset[0] = from.inset[0],
            "right" => self.inset[1] = from.inset[1],
            "bottom" => self.inset[2] = from.inset[2],
            "left" => self.inset[3] = from.inset[3],
            "width" => self.size[0] = from.size[0],
            "height" => self.size[1] = from.size[1],
            "background" => {
                self.background = from.background;
                self.layers.clone_from(&from.layers);
            }
            "background-color" => self.background = from.background,
            "border-radius" => self.radius = from.radius,
            "border" => {
                self.border_width = from.border_width;
                self.border_on = from.border_on;
                self.border_color = from.border_color;
            }
            "box-shadow" => self.shadows.clone_from(&from.shadows),
            "transform" => self.transform.clone_from(&from.transform),
            "clip-path" => self.clip_path.clone_from(&from.clip_path),
            "opacity" => self.opacity = from.opacity,
            "box-sizing" => self.border_box = from.border_box,
            "color" => self.color = from.color,
            "font-size" => self.font_size = from.font_size,
            _ if TEXT.contains(&name) => {
                self.text.retain(|(n, _)| n != name);
                self.text
                    .extend(from.text.iter().filter(|(n, _)| n == name).cloned());
                self.text.sort_by(|a, b| a.0.cmp(&b.0));
            }
            _ if DRAWN.contains(&name) || UNSUPPORTED.contains(&name) => {
                return Err(Bad::Unsupported);
            }
            _ => return Err(Bad::UnknownProperty),
        }
        Ok(())
    }

    fn own_color(&self, v: &Value) -> Res<Color> {
        match v {
            Value::Ident(k) if k == "currentcolor" => Ok(self.color),
            v => color::parse(v).ok_or(Bad::Value),
        }
    }

    fn each_layer(
        &mut self,
        v: &[Value],
        set: impl Fn(&[Value], &mut Layer) -> Res<()>,
    ) -> Res<()> {
        let parts: Vec<&[Value]> = v.split(|x| *x == Value::Delim(',')).collect();
        if self.layers.is_empty() {
            self.layers.push(Layer::default());
        }
        let count = parts.len();
        for (i, l) in self.layers.iter_mut().enumerate() {
            set(parts[i % count], l)?;
        }
        Ok(())
    }

    fn read_background(&mut self, r: &Reader, v: &[Value]) -> Res<()> {
        let parts: Vec<&[Value]> = v.split(|x| *x == Value::Delim(',')).collect();
        let (mut layers, mut background) = (Vec::new(), [0.0; 4]);
        for (i, part) in parts.iter().enumerate() {
            let mut l = Layer::default();
            let (mut place, mut size, mut slash) = (Vec::new(), Vec::new(), false);
            let mut repeat = Vec::new();
            for x in *part {
                match x {
                    Value::Delim('/') => slash = true,
                    Value::Func(n, _) if n.ends_with("gradient") => l.image = Some(r.gradient(x)?),
                    Value::Func(n, _) if n == "url" => return Err(Bad::Unsupported),
                    Value::Ident(k) if k == "none" => {}
                    Value::Ident(k) if k.contains("repeat") || k == "space" || k == "round" => {
                        repeat.push(x.clone());
                    }
                    Value::Ident(k) if k.ends_with("-box") || k == "fixed" || k == "local" => {
                        return Err(Bad::Unsupported);
                    }
                    Value::Ident(k) if k == "scroll" => {}
                    x if self.own_color(x).is_ok() => {
                        if i + 1 != parts.len() {
                            return Err(Bad::Value);
                        }
                        background = self.own_color(x)?;
                    }
                    x if slash && size.len() < 2 => size.push(x.clone()),
                    x => place.push(x.clone()),
                }
            }
            if !place.is_empty() {
                l.position = r.position(&place)?;
            }
            if slash {
                l.size = r.bg_size(&size)?;
            }
            if !repeat.is_empty() {
                l.repeat = bg_repeat(&repeat)?;
            }
            layers.push(l);
        }
        self.background = background;
        self.layers = layers;
        Ok(())
    }

    fn read_shadow(&self, r: &Reader, v: &[Value]) -> Res<Shadow> {
        let (mut lens, mut color, mut inset) = (Vec::new(), None, false);
        for x in v {
            match x {
                Value::Ident(k) if k == "inset" => inset = true,
                x => match self.own_color(x) {
                    Ok(c) if color.is_none() => color = Some(c),
                    Ok(_) => return Err(Bad::Value),
                    Err(_) => lens.push(r.pixels(x)?),
                },
            }
        }
        if !(2..=4).contains(&lens.len()) {
            return Err(Bad::Value);
        }
        Ok(Shadow {
            x: lens[0],
            y: lens[1],
            blur: lens.get(2).copied().unwrap_or(0.0).clamp(0.0, 500.0),
            spread: lens.get(3).copied().unwrap_or(0.0),
            color: color.unwrap_or(self.color),
            inset,
        })
    }
}

fn one(v: &[Value]) -> Res<&Value> {
    match v {
        [x] => Ok(x),
        _ => Err(Bad::Value),
    }
}

fn ident(v: &Value) -> Res<&str> {
    match v {
        Value::Ident(k) => Ok(k),
        _ => Err(Bad::Value),
    }
}

fn word(v: &[Value]) -> Res<&str> {
    ident(one(v)?)
}

fn number(v: &Value) -> Res<f32> {
    match v {
        Value::Num(n, u) if u.is_empty() => Ok(*n),
        _ => Err(Bad::Value),
    }
}

fn factor(v: &Value) -> Res<f32> {
    match v {
        Value::Num(n, u) if u == "%" => Ok(n / 100.0),
        v => number(v),
    }
}

/// One to four values for top, right, bottom, left.
fn four<T: Copy>(v: &[Value], f: impl Fn(&Value) -> Res<T>) -> Res<[T; 4]> {
    let v: Vec<T> = v.iter().map(f).collect::<Res<_>>()?;
    Ok(match v[..] {
        [a] => [a; 4],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => return Err(Bad::Value),
    })
}

fn two<T: Copy>(v: &[Value], f: impl Fn(&Value) -> Res<T>) -> Res<[T; 2]> {
    match v {
        [a] => f(a).map(|a| [a; 2]),
        [a, b] => Ok([f(a)?, f(b)?]),
        _ => Err(Bad::Value),
    }
}

fn border_style(v: &Value) -> Res<bool> {
    match ident(v)? {
        "none" | "hidden" => Ok(false),
        "solid" => Ok(true),
        "dashed" | "dotted" | "double" | "groove" | "ridge" | "inset" | "outset" => {
            Err(Bad::Unsupported)
        }
        _ => Err(Bad::Value),
    }
}

/// `None`: the text colour.
fn border_color(v: &Value) -> Res<Option<Color>> {
    match v {
        Value::Ident(k) if k == "currentcolor" => Ok(None),
        v => color::parse(v).map(Some).ok_or(Bad::Value),
    }
}

fn align(v: &Value) -> Res<Align> {
    Ok(match ident(v)? {
        "normal" => Align::Normal,
        "start" | "self-start" | "left" => Align::Start,
        "end" | "self-end" | "right" => Align::End,
        "flex-start" => Align::FlexStart,
        "flex-end" => Align::FlexEnd,
        "center" => Align::Center,
        "baseline" => Align::Baseline,
        "stretch" => Align::Stretch,
        "space-between" => Align::SpaceBetween,
        "space-around" => Align::SpaceAround,
        "space-evenly" => Align::SpaceEvenly,
        _ => return Err(Bad::Value),
    })
}

fn align_self(v: &Value) -> Res<Option<Align>> {
    match v {
        Value::Ident(k) if k == "auto" => Ok(None),
        v => align(v).map(Some),
    }
}

fn grid_line(v: &[Value]) -> Res<Line> {
    let small = |v: &Value| number(v).map(|n| n.clamp(-20.0, 20.0) as i16);
    match v {
        [Value::Ident(k)] if k == "auto" => Ok(Line::Auto),
        [Value::Ident(k), n] | [n, Value::Ident(k)] if k == "span" => {
            Ok(Line::Span(small(n)?.max(1).unsigned_abs()))
        }
        [n] => match small(n)? {
            0 => Err(Bad::Value),
            n => Ok(Line::At(n)),
        },
        _ => Err(Bad::Value),
    }
}

fn bg_repeat(v: &[Value]) -> Res<[bool; 2]> {
    let axis = |v: &Value| match ident(v)? {
        "repeat" => Ok(true),
        "no-repeat" => Ok(false),
        "space" | "round" => Err(Bad::Unsupported),
        _ => Err(Bad::Value),
    };
    match v {
        [Value::Ident(k)] if k == "repeat-x" => Ok([true, false]),
        [Value::Ident(k)] if k == "repeat-y" => Ok([false, true]),
        v => two(v, axis),
    }
}

/// An angle, in radians.
fn angle(v: &Value) -> Res<f32> {
    match v {
        Value::Num(n, u) => match u.as_str() {
            "deg" => Ok(n.to_radians()),
            "turn" => Ok(n * std::f32::consts::TAU),
            "rad" => Ok(*n),
            "grad" => Ok((n * 0.9).to_radians()),
            "" if *n == 0.0 => Ok(0.0),
            "" => Err(Bad::Unit),
            _ => Err(Bad::Value),
        },
        _ => Err(Bad::Value),
    }
}

/// Reads values that depend on the size of the text.
struct Reader {
    em: f32,
}

impl Reader {
    fn len(&self, v: &Value) -> Res<Len> {
        match v {
            Value::Num(n, u) => {
                let px = match u.as_str() {
                    "px" => 1.0,
                    "%" => {
                        return Ok(Len {
                            px: 0.0,
                            pct: n / 100.0,
                        });
                    }
                    "em" => self.em,
                    "rem" => 16.0,
                    "ex" | "ch" => self.em / 2.0,
                    "vw" | "dvw" | "svw" | "lvw" | "vmax" => WIDTH / 100.0,
                    "vh" | "dvh" | "svh" | "lvh" | "vmin" => HEIGHT / 100.0,
                    "cm" => 96.0 / 2.54,
                    "mm" => 96.0 / 25.4,
                    "in" => 96.0,
                    "pt" => 96.0 / 72.0,
                    "pc" => 16.0,
                    "q" => 96.0 / 101.6,
                    "" if *n == 0.0 => 0.0,
                    "" => return Err(Bad::Unit),
                    _ => return Err(Bad::Value),
                };
                Ok(Len::px((n * px).clamp(-100_000.0, 100_000.0)))
            }
            Value::Func(name, args) => match name.as_str() {
                "calc" => match self.sum(args)? {
                    Calc::Len(l) => Ok(l),
                    Calc::Num(0.0) => Ok(Len::default()),
                    Calc::Num(_) => Err(Bad::Value),
                },
                "min" | "max" | "clamp" => {
                    let list = args
                        .split(|x| *x == Value::Delim(','))
                        .map(|p| match self.sum(p)? {
                            Calc::Len(l) if l.pct == 0.0 => Ok(l.px),
                            Calc::Num(0.0) => Ok(0.0),
                            _ => Err(Bad::Unsupported),
                        })
                        .collect::<Res<Vec<_>>>()?;
                    Ok(Len::px(match (name.as_str(), &list[..]) {
                        ("clamp", [low, x, high]) => x.min(*high).max(*low),
                        ("clamp", _) => return Err(Bad::Value),
                        ("min", l) => l.iter().copied().fold(f32::INFINITY, f32::min),
                        (_, l) => l.iter().copied().fold(f32::NEG_INFINITY, f32::max),
                    }))
                }
                _ => Err(Bad::Value),
            },
            _ => Err(Bad::Value),
        }
    }

    /// A sum of products, inside `calc()`.
    fn sum(&self, v: &[Value]) -> Res<Calc> {
        let mut total: Option<Calc> = None;
        let mut i = 0;
        let mut sign = 1.0;
        loop {
            let mut x = self.term(v.get(i).ok_or(Bad::Value)?)?;
            i += 1;
            while let Some(Value::Delim(op @ ('*' | '/'))) = v.get(i) {
                let y = self.term(v.get(i + 1).ok_or(Bad::Value)?)?;
                i += 2;
                x = match (x, y, op) {
                    (Calc::Num(a), Calc::Num(b), '*') => Calc::Num(a * b),
                    (Calc::Len(l), Calc::Num(n), '*') | (Calc::Num(n), Calc::Len(l), '*') => {
                        Calc::Len(Len {
                            px: l.px * n,
                            pct: l.pct * n,
                        })
                    }
                    (_, Calc::Num(0.0), '/') => return Err(Bad::Value),
                    (Calc::Num(a), Calc::Num(b), _) => Calc::Num(a / b),
                    (Calc::Len(l), Calc::Num(n), _) => Calc::Len(Len {
                        px: l.px / n,
                        pct: l.pct / n,
                    }),
                    _ => return Err(Bad::Value),
                };
            }
            total = Some(match (total, x) {
                (None, x) => x,
                (Some(Calc::Num(a)), Calc::Num(b)) => Calc::Num(a + sign * b),
                (Some(Calc::Len(a)), Calc::Len(b)) => Calc::Len(Len {
                    px: a.px + sign * b.px,
                    pct: a.pct + sign * b.pct,
                }),
                _ => return Err(Bad::Value),
            });
            sign = match v.get(i) {
                None => break,
                Some(Value::Delim('+')) => 1.0,
                Some(Value::Delim('-')) => -1.0,
                _ => return Err(Bad::Value),
            };
            i += 1;
        }
        let fine = |x: f32| x.is_finite() && x.abs() < 1e6;
        match total {
            Some(Calc::Num(n)) if fine(n) => Ok(Calc::Num(n)),
            Some(Calc::Len(l)) if fine(l.px) && fine(l.pct) => Ok(Calc::Len(l)),
            _ => Err(Bad::Value),
        }
    }

    fn term(&self, v: &Value) -> Res<Calc> {
        match v {
            Value::Num(n, u) if u.is_empty() => Ok(Calc::Num(*n)),
            Value::Func(name, args) if name.is_empty() => self.sum(args),
            v => self.len(v).map(Calc::Len),
        }
    }

    /// A length, or `None` for `auto`.
    fn auto(&self, v: &Value) -> Res<Option<Len>> {
        match v {
            Value::Ident(k) if k == "auto" => Ok(None),
            v => self.len(v).map(Some),
        }
    }

    fn positive(&self, v: &Value) -> Res<Len> {
        self.len(v).and_then(|l| {
            if l.px < 0.0 && l.pct <= 0.0 {
                Err(Bad::Value)
            } else {
                Ok(l)
            }
        })
    }

    fn size(&self, v: &Value) -> Res<Option<Len>> {
        match v {
            Value::Ident(k) if matches!(k.as_str(), "auto" | "none" | "content") => Ok(None),
            Value::Ident(k)
                if matches!(k.as_str(), "fit-content" | "max-content" | "min-content") =>
            {
                Err(Bad::Unsupported)
            }
            v => self.positive(v).map(Some),
        }
    }

    /// A length without percentage.
    fn pixels(&self, v: &Value) -> Res<f32> {
        self.len(v).and_then(|l| {
            if l.pct == 0.0 {
                Ok(l.px)
            } else {
                Err(Bad::Value)
            }
        })
    }

    fn border_width(&self, v: &Value) -> Res<f32> {
        let w = match v {
            Value::Ident(k) => match k.as_str() {
                "thin" => 1.0,
                "medium" => 3.0,
                "thick" => 5.0,
                _ => return Err(Bad::Value),
            },
            v => self.pixels(v)?,
        };
        if w < 0.0 {
            return Err(Bad::Value);
        }
        // Browsers draw whole pixels.
        Ok(if w > 0.0 && w < 1.0 { 1.0 } else { w.floor() })
    }

    fn border(&self, v: &[Value]) -> Res<(f32, bool, Option<Color>)> {
        let (mut width, mut on, mut color) = (3.0, false, None);
        for x in v {
            if let Ok(w) = self.border_width(x) {
                width = w;
            } else if let Ok(c) = border_color(x) {
                color = c;
            } else if let Value::Num(..) = x {
                return Err(self.border_width(x).err().unwrap_or(Bad::Value));
            } else {
                on = border_style(x)?;
            }
        }
        Ok((width, on, color))
    }

    fn tracks(&self, v: &[Value]) -> Res<Vec<Track>> {
        let mut out = Vec::new();
        for x in v {
            match x {
                Value::Ident(k) if k == "none" => {}
                Value::Ident(k) if k == "auto" => out.push(Track::Auto),
                Value::Num(n, u) if u == "fr" => out.push(Track::Fr(n.max(0.0))),
                Value::Func(name, args) if name == "repeat" => match &args[..] {
                    [Value::Num(n, u), Value::Delim(','), rest @ ..] if u.is_empty() => {
                        let once = self.tracks(rest)?;
                        for _ in 0..(*n as usize).min(20) {
                            out.extend(&once);
                        }
                    }
                    _ => return Err(Bad::Unsupported),
                },
                Value::Func(name, _) if name == "minmax" || name == "fit-content" => {
                    return Err(Bad::Unsupported);
                }
                x => out.push(Track::Len(self.positive(x)?)),
            }
        }
        out.truncate(20);
        Ok(out)
    }

    /// One or two positions, in words or lengths.
    fn position(&self, v: &[Value]) -> Res<[Len; 2]> {
        let share = |pct| Some(Len { px: 0.0, pct });
        let (mut x, mut y, mut centres) = (None, None, 0);
        // "right 10px bottom 20px"
        if v.len() > 2 {
            let mut i = 0;
            while i < v.len() {
                let side = ident(&v[i])?;
                let offset = match v.get(i + 1) {
                    Some(l @ (Value::Num(..) | Value::Func(..))) => {
                        i += 1;
                        self.len(l)?
                    }
                    _ => Len::default(),
                };
                let back = Len {
                    px: -offset.px,
                    pct: 1.0 - offset.pct,
                };
                match side {
                    "left" => x = Some(offset),
                    "right" => x = Some(back),
                    "top" => y = Some(offset),
                    "bottom" => y = Some(back),
                    "center" => {}
                    _ => return Err(Bad::Value),
                }
                i += 1;
            }
        } else {
            for (i, p) in v.iter().enumerate() {
                match p {
                    Value::Ident(k) => match k.as_str() {
                        "left" => x = share(0.0),
                        "right" => x = share(1.0),
                        "top" => y = share(0.0),
                        "bottom" => y = share(1.0),
                        "center" => centres += 1,
                        _ => return Err(Bad::Value),
                    },
                    p if i == 0 => x = Some(self.len(p)?),
                    p => y = Some(self.len(p)?),
                }
            }
            if v.is_empty() || (v.len() == 2 && centres == 0 && (x.is_none() || y.is_none())) {
                return Err(Bad::Value);
            }
        }
        let middle = Len { px: 0.0, pct: 0.5 };
        Ok([x.unwrap_or(middle), y.unwrap_or(middle)])
    }

    fn bg_size(&self, v: &[Value]) -> Res<BgSize> {
        match v {
            [Value::Ident(k)] if matches!(k.as_str(), "auto" | "cover" | "contain") => {
                Ok(BgSize::Auto)
            }
            [x] => Ok(BgSize::Exact(self.auto(x)?, None)),
            [x, y] => Ok(BgSize::Exact(self.auto(x)?, self.auto(y)?)),
            _ => Err(Bad::Value),
        }
    }

    fn gradient(&self, v: &Value) -> Res<Gradient> {
        let Value::Func(name, args) = v else {
            return Err(Bad::Value);
        };
        if name == "url" {
            return Err(Bad::Unsupported);
        }
        let (repeating, kind) = match name.strip_prefix("repeating-") {
            Some(k) => (true, k),
            None => (false, name.as_str()),
        };
        let mut parts: Vec<&[Value]> = args.split(|x| *x == Value::Delim(',')).collect();
        let first = parts.first().copied().unwrap_or_default();
        let is_stop = first.first().is_some_and(|x| {
            color::parse(x).is_some() || *x == Value::Ident("currentcolor".into())
        });
        let head = if is_stop { &[][..] } else { first };
        if !is_stop {
            parts.remove(0);
        }
        let centre = [Len { px: 0.0, pct: 0.5 }; 2];
        let at = head.iter().position(|x| *x == Value::Ident("at".into()));
        let place = at.map_or(Ok(centre), |i| self.position(&head[i + 1..]))?;
        let before = &head[..at.unwrap_or(head.len())];
        let shape = match kind {
            "linear-gradient" => match before {
                [] => Shape::Linear(std::f32::consts::PI),
                [Value::Ident(to), sides @ ..] if to == "to" && !sides.is_empty() => {
                    let (mut x, mut y) = (0.0, 0.0);
                    for s in sides {
                        match ident(s)? {
                            "left" => x = -1.0,
                            "right" => x = 1.0,
                            "top" => y = -1.0,
                            "bottom" => y = 1.0,
                            _ => return Err(Bad::Value),
                        }
                    }
                    if x == 0.0 || y == 0.0 {
                        Shape::Linear(f32::atan2(x, -y))
                    } else {
                        Shape::Corner(x, y)
                    }
                }
                [a] => Shape::Linear(angle(a)?),
                _ => return Err(Bad::Value),
            },
            "radial-gradient" => {
                let (mut circle, mut size, mut lens) = (None, None, Vec::new());
                for x in before {
                    match x {
                        Value::Ident(k) => match k.as_str() {
                            "circle" => circle = Some(true),
                            "ellipse" => circle = Some(false),
                            "closest-side" => size = Some(RadialSize::ClosestSide),
                            "closest-corner" => size = Some(RadialSize::ClosestCorner),
                            "farthest-side" => size = Some(RadialSize::FarthestSide),
                            "farthest-corner" => size = Some(RadialSize::FarthestCorner),
                            _ => return Err(Bad::Value),
                        },
                        x => lens.push(self.positive(x)?),
                    }
                }
                match lens[..] {
                    [] => {}
                    [r] => {
                        size = Some(RadialSize::Exact(r, r));
                        circle = Some(true);
                    }
                    [a, b] => size = Some(RadialSize::Exact(a, b)),
                    _ => return Err(Bad::Value),
                }
                Shape::Radial {
                    circle: circle.unwrap_or(false),
                    size: size.unwrap_or(RadialSize::FarthestCorner),
                    at: place,
                }
            }
            "conic-gradient" => match before {
                [] => Shape::Conic(0.0, place),
                [Value::Ident(from), a] if from == "from" => Shape::Conic(angle(a)?, place),
                _ => return Err(Bad::Value),
            },
            _ => return Err(Bad::Value),
        };
        let conic = kind == "conic-gradient";
        let mut stops = Vec::new();
        for p in parts {
            let (c, positions) = p.split_first().ok_or(Bad::Value)?;
            if matches!(c, Value::Num(..)) {
                // A hint between two colours.
                return Err(Bad::Unsupported);
            }
            let c = match c {
                Value::Ident(k) if k == "currentcolor" => [0.0, 0.0, 0.0, 1.0],
                c => color::parse(c).ok_or(Bad::Value)?,
            };
            let positions = positions
                .iter()
                .map(|x| match x {
                    Value::Num(_, u) if conic && u != "%" => angle(x).map(|a| Len {
                        px: 0.0,
                        pct: a / std::f32::consts::TAU,
                    }),
                    x => self.len(x),
                })
                .collect::<Res<Vec<_>>>()?;
            match positions[..] {
                [] => stops.push((c, None)),
                [a] => stops.push((c, Some(a))),
                [a, b] => stops.extend([(c, Some(a)), (c, Some(b))]),
                _ => return Err(Bad::Value),
            }
        }
        if stops.len() < 2 {
            return Err(Bad::Value);
        }
        Ok(Gradient {
            shape,
            stops,
            repeating,
        })
    }

    fn transform(&self, v: &Value) -> Res<Transform> {
        let Value::Func(name, args) = v else {
            return Err(Bad::Value);
        };
        let args: Vec<&Value> = args.iter().filter(|a| **a != Value::Delim(',')).collect();
        let zero = Len::default();
        Ok(match (name.as_str(), &args[..]) {
            ("translate", [x]) => Transform::Translate(self.len(x)?, zero),
            ("translate", [x, y]) => Transform::Translate(self.len(x)?, self.len(y)?),
            ("translatex", [x]) => Transform::Translate(self.len(x)?, zero),
            ("translatey", [y]) => Transform::Translate(zero, self.len(y)?),
            ("rotate" | "rotatez", [a]) => Transform::Rotate(angle(a)?),
            ("scale", [s]) => Transform::Scale(factor(s)?, factor(s)?),
            ("scale", [x, y]) => Transform::Scale(factor(x)?, factor(y)?),
            ("scalex", [x]) => Transform::Scale(factor(x)?, 1.0),
            ("scaley", [y]) => Transform::Scale(1.0, factor(y)?),
            ("skew" | "skewx", [a]) => Transform::Skew(angle(a)?, 0.0),
            ("skew", [a, b]) => Transform::Skew(angle(a)?, angle(b)?),
            ("skewy", [b]) => Transform::Skew(0.0, angle(b)?),
            ("matrix", [a, b, c, d, e, f]) => {
                let mut m = [0.0; 6];
                for (m, x) in m.iter_mut().zip([a, b, c, d, e, f]) {
                    *m = number(x)?;
                }
                Transform::Matrix(m)
            }
            (n, _) if n.ends_with("3d") || n.ends_with('z') || n == "perspective" => {
                return Err(Bad::Unsupported);
            }
            ("rotatex" | "rotatey", _) => return Err(Bad::Unsupported),
            _ => return Err(Bad::Value),
        })
    }

    fn clip_path(&self, name: &str, args: &[Value]) -> Res<ClipPath> {
        let middle = [Len { px: 0.0, pct: 0.5 }; 2];
        let at = args.iter().position(|x| *x == Value::Ident("at".into()));
        let place = at.map_or(Ok(middle), |i| self.position(&args[i + 1..]));
        let before = &args[..at.unwrap_or(args.len())];
        let radius = |v: &Value| match v {
            Value::Ident(k) if k == "closest-side" => Ok(None),
            Value::Ident(k) if k == "farthest-side" => Err(Bad::Unsupported),
            v => self.positive(v).map(Some),
        };
        match name {
            "circle" => Ok(ClipPath::Ellipse {
                radius: match before {
                    [] => [None; 2],
                    [r] => [radius(r)?; 2],
                    _ => return Err(Bad::Value),
                },
                circle: true,
                at: place?,
            }),
            "ellipse" => Ok(ClipPath::Ellipse {
                radius: match before {
                    [] => [None; 2],
                    [a, b] => [radius(a)?, radius(b)?],
                    _ => return Err(Bad::Value),
                },
                circle: false,
                at: place?,
            }),
            "polygon" => {
                let points = args
                    .split(|x| *x == Value::Delim(','))
                    .map(|p| {
                        two(p, |x| self.len(x))
                            .and_then(|q| if p.len() == 2 { Ok(q) } else { Err(Bad::Value) })
                    })
                    .collect::<Res<Vec<_>>>()?;
                if points.len() < 3 || points.len() > 100 {
                    return Err(Bad::Value);
                }
                Ok(ClipPath::Polygon(points))
            }
            "inset" => {
                let round = args.iter().position(|x| *x == Value::Ident("round".into()));
                let r = match round {
                    Some(i) => self.positive(one(&args[i + 1..])?)?,
                    None => Len::default(),
                };
                Ok(ClipPath::Inset(
                    four(&args[..round.unwrap_or(args.len())], |x| self.len(x))?,
                    r,
                ))
            }
            "path" | "url" | "rect" | "xywh" | "shape" => Err(Bad::Unsupported),
            _ => Err(Bad::Value),
        }
    }
}

/// A number or a length inside `calc()`.
#[derive(Debug, Clone, Copy)]
enum Calc {
    Num(f32),
    Len(Len),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::css::parse_value;

    fn set(name: &str, value: &str) -> Res<Style> {
        let mut s = Style::default();
        s.apply(name, &parse_value(value).expect(value), &Style::default())?;
        Ok(s)
    }

    #[test]
    fn shorthands_and_units() {
        let s = set("margin", "1px 2em auto").expect("valid");
        assert_eq!(
            s.margin,
            [
                Some(Len::px(1.0)),
                Some(Len::px(32.0)),
                None,
                Some(Len::px(32.0))
            ]
        );
        assert_eq!(
            set("width", "calc(50% - 10px * 2)").expect("valid").size[0],
            Some(Len {
                px: -20.0,
                pct: 0.5
            })
        );
        assert_eq!(set("width", "200"), Err(Bad::Unit));
        assert_eq!(
            set("width", "0").expect("valid").size[0],
            Some(Len::default())
        );
        assert_eq!(set("width", "rouge"), Err(Bad::Value));
        assert_eq!(
            set("height", "10vh").expect("valid").size[1],
            Some(Len::px(30.0))
        );
        assert_eq!(set("border", "5 solid red"), Err(Bad::Unit));
        assert_eq!(
            set("border", "solid"),
            set("border", "3px solid currentcolor")
        );
        assert_eq!(set("filter", "blur(2px)"), Err(Bad::Unsupported));
        assert_eq!(set("colour", "red"), Err(Bad::UnknownProperty));
        assert_eq!(set("text-align", "center").expect("valid").text.len(), 1);
    }

    #[test]
    fn backgrounds_and_shapes() {
        let s = set(
            "background",
            "radial-gradient(circle at 20% 30px, red 10px, blue 0) 5px 6px / 50% no-repeat, #fff",
        )
        .expect("valid");
        assert_eq!((s.layers.len(), s.background), (2, [1.0; 4]));
        assert_eq!(s.layers[0].repeat, [false; 2]);
        assert_eq!(set("background", "red, blue"), Err(Bad::Value));
        for v in [
            "linear-gradient(red, blue)",
            "linear-gradient(to top left, red 10% 20%, blue)",
            "repeating-conic-gradient(from 45deg, red 0 10deg, blue 0 20deg)",
            "radial-gradient(closest-side, red, blue)",
        ] {
            assert!(set("background", v).is_ok(), "{v}");
        }
        assert!(set("background", "linear-gradient(red)").is_err());
        assert!(set("clip-path", "polygon(50% 0, 100% 100%, 0 100%)").is_ok());
        assert!(set("clip-path", "circle(40px at left top)").is_ok());
        assert!(set("transform", "translate(-50%, 10px) rotate(45deg) scale(2)").is_ok());
        assert_eq!(set("transform", "rotate(45)"), Err(Bad::Unit));
        assert_eq!(
            set("box-shadow", "0 0 10px 2px red, inset 1px 1px #000")
                .expect("valid")
                .shadows
                .len(),
            2
        );
    }

    #[test]
    fn lists_agree_with_the_reader() {
        // Every drawn property is known to `apply`: a wrong value is a wrong value.
        for p in DRAWN {
            let r = set(p, "zzz");
            assert!(r != Err(Bad::UnknownProperty), "{p}");
        }
        assert_eq!(closest("backgroud"), Some("background"));
        assert_eq!(closest("widht"), Some("width"));
        assert_eq!(closest("heigth"), Some("height"));
        assert_eq!(closest("bordr-raduis"), Some("border-radius"));
        assert_eq!(closest("xyz"), None);
    }
}
