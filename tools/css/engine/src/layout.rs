//! Where each box goes. The computation is done by the `taffy` crate; this module turns
//! the page into boxes and the styles into taffy's.

use crate::cascade::Styled;
use crate::html::{Node, Page};
use crate::style::{Align, Display, HEIGHT, Len, Line, Position, Style, Track, WIDTH};
use taffy::prelude::{
    AvailableSpace, Dimension, FromLength, FromPercent, LengthPercentage, LengthPercentageAuto,
    NodeId, TaffyAuto, TaffyTree, fr, length, line, percent, span,
};
use taffy::style::{
    AlignContent, AlignContentKeyword, AlignItems, AlignItemsKeyword, AlignmentSafety, BoxSizing,
    FlexDirection, FlexWrap, GridTemplateComponent, Overflow,
};

/// A rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[allow(missing_docs)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// A box of the page.
#[derive(Debug, Clone)]
pub struct Box {
    /// Its style.
    pub style: Style,
    /// The box it is in.
    pub parent: Option<usize>,
    /// The boxes in it.
    pub children: Vec<usize>,
    /// Child of a flex or grid container.
    pub item: bool,
    /// The box it is placed in: its parent, or another ancestor when it is out of the flow.
    pub container: usize,
    /// Its border box, before transformations.
    pub rect: Rect,
}

/// The boxes of a page: 0 is the window, 1 is `<html>`.
pub fn boxes(page: &Page, styles: &[Option<Styled>]) -> Vec<Box> {
    let window = Style {
        display: Display::Block,
        position: Position::Relative,
        size: [Some(Len::px(WIDTH)), Some(Len::px(HEIGHT))],
        ..Style::default()
    };
    let mut out = vec![Box {
        style: window,
        parent: None,
        children: Vec::new(),
        item: false,
        container: 0,
        rect: Rect::default(),
    }];
    add_element(page, styles, 0, 0, false, &mut out);
    out
}

fn push(out: &mut Vec<Box>, mut style: Style, parent: usize, item: bool) -> usize {
    // Flex and grid items, and boxes out of the flow, are never inline.
    if item || matches!(style.position, Position::Absolute | Position::Fixed) {
        style.display = match style.display {
            Display::Inline | Display::InlineBlock => Display::Block,
            Display::InlineFlex => Display::Flex,
            Display::InlineGrid => Display::Grid,
            d => d,
        };
    }
    if style.display == Display::Inline {
        (style.size, style.min_size, style.max_size) = ([None; 2], [None; 2], [None; 2]);
    }
    let i = out.len();
    out.push(Box {
        style,
        parent: Some(parent),
        children: Vec::new(),
        item,
        container: parent,
        rect: Rect::default(),
    });
    out[parent].children.push(i);
    i
}

fn is_inline(d: Display) -> bool {
    matches!(
        d,
        Display::Inline | Display::InlineBlock | Display::InlineFlex | Display::InlineGrid
    )
}

fn add_element(
    page: &Page,
    styles: &[Option<Styled>],
    node: usize,
    parent: usize,
    item: bool,
    out: &mut Vec<Box>,
) {
    let (Some(e), Some(Some(s))) = (page.element(node), styles.get(node)) else {
        return;
    };
    if s.own.display == Display::None {
        return;
    }
    let me = push(out, s.own.clone(), parent, item);
    let container = !matches!(
        out[me].style.display,
        Display::Block | Display::Inline | Display::InlineBlock
    );
    // The row that holds neighbouring inline boxes, and whether a space precedes.
    let (mut row, mut space) = (None::<usize>, false);
    let mut add = |child: Option<usize>, style: &Style, out: &mut Vec<Box>, space: bool| {
        let out_of_flow = matches!(style.position, Position::Absolute | Position::Fixed);
        let inline = !container && !out_of_flow && is_inline(style.display);
        let target = if inline {
            let r = *row.get_or_insert_with(|| {
                let line = Style {
                    display: Display::Flex,
                    wrap: true,
                    align_items: Align::End,
                    ..Style::default()
                };
                push(out, line, me, false)
            });
            if space && !out[r].children.is_empty() {
                out[r].style.gap[1] = Len::px(4.0);
            }
            r
        } else {
            if !out_of_flow && !container {
                row = None;
            }
            me
        };
        match child {
            Some(c) => add_element(page, styles, c, target, container, out),
            None => {
                push(out, style.clone(), target, container);
            }
        }
    };
    if let Some(b) = s.before.as_ref().filter(|b| b.display != Display::None) {
        add(None, b, out, false);
    }
    for c in &e.children {
        match (&page.nodes[*c], &styles[*c]) {
            (Node::Text(_), _) => space = true,
            (_, Some(cs)) if cs.own.display != Display::None => {
                add(Some(*c), &cs.own, out, space);
                space = false;
            }
            _ => {}
        }
    }
    if let Some(a) = s.after.as_ref().filter(|a| a.display != Display::None) {
        add(None, a, out, false);
    }
}

/// Converts a length; a sum of pixels and percentage needs the reference size, known after
/// a first computation.
fn convert<T: FromLength + FromPercent>(l: Len, reference: Option<f32>) -> T {
    match reference {
        _ if l.pct == 0.0 => length(l.px),
        _ if l.px == 0.0 => percent(l.pct),
        Some(r) => length(l.of(r)),
        None => percent(l.pct),
    }
}

fn auto_or<T: FromLength + FromPercent + TaffyAuto>(l: Option<Len>, r: Option<f32>) -> T {
    l.map_or(T::AUTO, |l| convert(l, r))
}

fn items(a: Align) -> AlignItems {
    let keyword = match a {
        Align::Start => AlignItemsKeyword::Start,
        Align::End => AlignItemsKeyword::End,
        Align::FlexStart => AlignItemsKeyword::FlexStart,
        Align::FlexEnd => AlignItemsKeyword::FlexEnd,
        Align::Center => AlignItemsKeyword::Center,
        Align::Baseline => AlignItemsKeyword::Baseline,
        Align::Stretch => AlignItemsKeyword::Stretch,
        _ => AlignItemsKeyword::Normal,
    };
    AlignItems {
        keyword,
        safety: AlignmentSafety::Default,
    }
}

fn content(a: Align) -> AlignContent {
    let keyword = match a {
        Align::Normal | Align::Baseline => AlignContentKeyword::Normal,
        Align::Start => AlignContentKeyword::Start,
        Align::End => AlignContentKeyword::End,
        Align::FlexStart => AlignContentKeyword::FlexStart,
        Align::FlexEnd => AlignContentKeyword::FlexEnd,
        Align::Center => AlignContentKeyword::Center,
        Align::Stretch => AlignContentKeyword::Stretch,
        Align::SpaceBetween => AlignContentKeyword::SpaceBetween,
        Align::SpaceAround => AlignContentKeyword::SpaceAround,
        Align::SpaceEvenly => AlignContentKeyword::SpaceEvenly,
    };
    AlignContent {
        keyword,
        safety: AlignmentSafety::Default,
    }
}

fn tracks(t: &[Track]) -> Vec<GridTemplateComponent<String>> {
    t.iter()
        .map(|t| match t {
            Track::Auto => GridTemplateComponent::AUTO,
            Track::Fr(n) => fr(*n),
            Track::Len(l) => convert(*l, None),
        })
        .collect()
}

/// The widths of the drawn borders: top, right, bottom, left.
pub fn borders(s: &Style) -> [f32; 4] {
    std::array::from_fn(|i| {
        if s.border_on[i] {
            s.border_width[i]
        } else {
            0.0
        }
    })
}

/// Whether a style has a transformation.
pub fn transformed(s: &Style) -> bool {
    !s.transform.is_empty() || s.translate.is_some() || s.rotate.is_some() || s.scale.is_some()
}

fn taffy_style(s: &Style, reference: Option<[f32; 2]>) -> taffy::Style {
    let (w, h) = (reference.map(|r| r[0]), reference.map(|r| r[1]));
    let b = borders(s);
    let moved = matches!(
        s.position,
        Position::Relative | Position::Absolute | Position::Fixed
    );
    let inset = if moved { s.inset } else { [None; 4] };
    let size = |v: [Option<Len>; 2]| taffy::Size::<LengthPercentageAuto> {
        width: auto_or(v[0], w),
        height: auto_or(v[1], h),
    };
    let grid = |a: Line| match a {
        Line::Auto => taffy::style::GridPlacement::Auto,
        Line::At(n) => line(n),
        Line::Span(n) => span(n),
    };
    taffy::Style {
        display: match s.display {
            Display::None => taffy::Display::None,
            Display::Flex | Display::InlineFlex => taffy::Display::Flex,
            Display::Grid | Display::InlineGrid => taffy::Display::Grid,
            _ => taffy::Display::Block,
        },
        box_sizing: if s.border_box {
            BoxSizing::BorderBox
        } else {
            BoxSizing::ContentBox
        },
        overflow: if s.clip {
            taffy::Point {
                x: Overflow::Hidden,
                y: Overflow::Hidden,
            }
        } else {
            taffy::Point::default()
        },
        position: match s.position {
            // A transformed box contains the absolute boxes inside it.
            Position::Static if transformed(s) => taffy::Position::Relative,
            Position::Static => taffy::Position::Static,
            Position::Relative => taffy::Position::Relative,
            Position::Absolute => taffy::Position::Absolute,
            Position::Fixed => taffy::Position::Fixed,
            Position::Sticky => taffy::Position::Sticky,
        },
        inset: taffy::Rect {
            top: auto_or(inset[0], h),
            right: auto_or(inset[1], w),
            bottom: auto_or(inset[2], h),
            left: auto_or(inset[3], w),
        },
        size: taffy::Size::<Dimension> {
            width: auto_or(s.size[0], w),
            height: auto_or(s.size[1], h),
        },
        min_size: size(s.min_size),
        max_size: size(s.max_size),
        aspect_ratio: s.aspect_ratio,
        margin: taffy::Rect {
            top: auto_or(s.margin[0], w),
            right: auto_or(s.margin[1], w),
            bottom: auto_or(s.margin[2], w),
            left: auto_or(s.margin[3], w),
        },
        padding: taffy::Rect::<LengthPercentage> {
            top: convert(s.padding[0], w),
            right: convert(s.padding[1], w),
            bottom: convert(s.padding[2], w),
            left: convert(s.padding[3], w),
        },
        border: taffy::Rect {
            top: length(b[0]),
            right: length(b[1]),
            bottom: length(b[2]),
            left: length(b[3]),
        },
        align_items: items(s.align_items),
        align_self: s.align_self.map(items),
        justify_items: items(s.justify_items),
        justify_self: s.justify_self.map(items),
        align_content: content(s.align_content),
        justify_content: content(s.justify_content),
        gap: taffy::Size {
            width: convert(s.gap[1], None),
            height: convert(s.gap[0], None),
        },
        flex_direction: match (s.column, s.reverse) {
            (false, false) => FlexDirection::Row,
            (false, true) => FlexDirection::RowReverse,
            (true, false) => FlexDirection::Column,
            (true, true) => FlexDirection::ColumnReverse,
        },
        flex_wrap: if s.wrap {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        flex_basis: auto_or(s.basis, None),
        flex_grow: s.grow,
        flex_shrink: s.shrink,
        grid_template_columns: tracks(&s.columns),
        grid_template_rows: tracks(&s.rows),
        grid_column: taffy::Line {
            start: grid(s.grid_lines[0]),
            end: grid(s.grid_lines[1]),
        },
        grid_row: taffy::Line {
            start: grid(s.grid_lines[2]),
            end: grid(s.grid_lines[3]),
        },
        ..taffy::Style::default()
    }
}

/// Computes the place of every box. `false`: impossible.
pub fn place(boxes: &mut [Box]) -> bool {
    // Only sums such as `calc(50% - 10px)` need a second computation.
    compute(boxes, None).is_some() && {
        let mixed = |l: &Len| l.px != 0.0 && l.pct != 0.0;
        let again = boxes.iter().any(|b| {
            let s = &b.style;
            s.padding.iter().any(mixed)
                || [&s.size, &s.min_size, &s.max_size]
                    .into_iter()
                    .flatten()
                    .chain(&s.inset)
                    .chain(&s.margin)
                    .flatten()
                    .any(mixed)
        });
        !again || {
            let references = boxes
                .iter()
                .map(|b| {
                    let c = &boxes[b.container];
                    let border = borders(&c.style);
                    let inner = |size: f32, a: usize, z: usize| {
                        let padding = if b.container == b.parent.unwrap_or(0)
                            && !matches!(b.style.position, Position::Absolute | Position::Fixed)
                        {
                            c.style.padding[a].of(c.rect.w) + c.style.padding[z].of(c.rect.w)
                        } else {
                            0.0
                        };
                        (size - border[a] - border[z] - padding).max(0.0)
                    };
                    [inner(c.rect.w, 3, 1), inner(c.rect.h, 0, 2)]
                })
                .collect::<Vec<_>>();
            compute(boxes, Some(&references)).is_some()
        }
    }
}

fn compute(boxes: &mut [Box], references: Option<&[[f32; 2]]>) -> Option<()> {
    let mut tree: TaffyTree<()> = TaffyTree::with_capacity(boxes.len());
    tree.disable_rounding();
    let ids: Vec<NodeId> = boxes
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let mut style = taffy_style(&b.style, references.map(|r| r[i]));
            if i == 0 {
                // The window: margins do not go through it.
                style.display = taffy::Display::FlowRoot;
            }
            tree.new_leaf(style).ok()
        })
        .collect::<Option<_>>()?;
    for (b, id) in boxes.iter().zip(&ids) {
        let children: Vec<NodeId> = b.children.iter().map(|c| ids[*c]).collect();
        tree.set_children(*id, &children).ok()?;
    }
    let window = taffy::Size {
        width: AvailableSpace::Definite(WIDTH),
        height: AvailableSpace::Definite(HEIGHT),
    };
    tree.compute_layout(ids[0], window).ok()?;
    for b in boxes.iter_mut() {
        b.container = b.parent.unwrap_or(0);
    }
    for (i, id) in ids.iter().enumerate() {
        for hoisted in tree.hoisted_children(*id).ok()? {
            if let Some(n) = ids.iter().position(|x| x == hoisted) {
                boxes[n].container = i;
            }
        }
    }
    // A container is an ancestor: it always comes first.
    for (i, id) in ids.iter().enumerate() {
        let l = tree.layout(*id).ok()?;
        let origin = if i == 0 {
            Rect::default()
        } else {
            boxes[boxes[i].container].rect
        };
        let all = [l.location.x, l.location.y, l.size.width, l.size.height];
        if !all.iter().all(|v| v.is_finite()) {
            return None;
        }
        boxes[i].rect = Rect {
            x: origin.x + l.location.x,
            y: origin.y + l.location.y,
            w: l.size.width,
            h: l.size.height,
        };
    }
    Some(())
}
