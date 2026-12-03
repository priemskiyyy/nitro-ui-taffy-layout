use taffy::{AvailableSpace, Dimension, LengthPercentageAuto, Point, ResolveOrZero, Size, compute_root_layout};

use crate::abi::{NLFrame, NLInsets};
use crate::node::Node;
use crate::tree::{Tree, id};

/// Lays out the tree under `root` in a viewport, where NaN is an intrinsic dimension.
///
/// # Safety
/// `root` and every node under it must be live.
pub unsafe fn solve(root: *mut Node, width: f32, height: f32) {
    let node = unsafe { &mut *root };
    let viewport = (width.to_bits(), height.to_bits());
    if node.viewport == Some(viewport) && !node.dirty {
        return;
    }
    if node.viewport != Some(viewport) {
        node.cache.clear();
    }
    node.viewport = Some(viewport);

    // Yoga and Starlight size a root whose size is auto to the viewport exactly. Taffy fits a flex root
    // to its content, so the root is given the viewport's size for the solve.
    let styled = node.style.size;
    let margin = node
        .style
        .margin
        .resolve_or_zero(width.is_finite().then_some(width), |_, _| 0.0);
    node.style.size = Size {
        width: fill(
            styled.width,
            node.style.max_size.width,
            width,
            margin.left + margin.right,
        ),
        height: fill(
            styled.height,
            node.style.max_size.height,
            height,
            margin.top + margin.bottom,
        ),
    };
    let available = Size {
        width: space(width),
        height: space(height),
    };
    compute_root_layout(&mut Tree, id(root), available);
    unsafe { &mut *root }.style.size = styled;

    unsafe { place(root, root, Point { x: 0.0, y: 0.0 }, false) };
}

fn fill(styled: Dimension, maximum: LengthPercentageAuto, viewport: f32, margins: f32) -> Dimension {
    if !styled.is_auto() || !maximum.is_auto() || !viewport.is_finite() {
        return styled;
    }
    Dimension::length((viewport - margins).max(0.0))
}

fn space(viewport: f32) -> AvailableSpace {
    if viewport.is_finite() {
        AvailableSpace::Definite(viewport)
    } else {
        AvailableSpace::MaxContent
    }
}

/// Places `node` and its subtree after a solve: works out where each node is, snaps its frame to the
/// pixel grid as Yoga does, and marks the branches with frames their views haven't been given.
/// Returns whether `node`'s subtree has any.
unsafe fn place(node: *mut Node, root: *mut Node, parent_origin: Point<f64>, hidden: bool) -> bool {
    let placed = unsafe { &mut *node };
    let hidden = hidden || placed.style.display == taffy::Display::None;
    let layout = placed.unrounded;

    // An absolute box's location is relative to its containing block, which may be further up than its
    // parent. A hidden subtree is laid out at its parent's origin.
    let base = if !hidden && placed.style.position.is_out_of_flow() {
        unsafe { containing_block_origin(placed) }
    } else {
        parent_origin
    };
    let origin = Point {
        x: base.x + f64::from(layout.location.x),
        y: base.y + f64::from(layout.location.y),
    };
    placed.origin = origin;

    // Yoga treats a node its view measures as text, and never rounds text smaller: it may be cut off.
    let text = placed.measure.is_some();
    let scale = f64::from(placed.scale);
    let (width, height) = (f64::from(layout.size.width), f64::from(layout.size.height));
    let x = snap(origin.x - parent_origin.x, scale, Round::text_start(text));
    let y = snap(origin.y - parent_origin.y, scale, Round::text_start(text));
    let right = snap(origin.x + width, scale, Round::text_end(text, width * scale));
    let bottom = snap(origin.y + height, scale, Round::text_end(text, height * scale));
    placed.frame = NLFrame {
        x: x as f32,
        y: y as f32,
        width: (right - snap(origin.x, scale, Round::text_start(text))) as f32,
        height: (bottom - snap(origin.y, scale, Round::text_start(text))) as f32,
    };
    placed.insets = NLInsets {
        top: layout.padding.top + layout.border.top,
        right: layout.padding.right + layout.border.right,
        bottom: layout.padding.bottom + layout.border.bottom,
        left: layout.padding.left + layout.border.left,
    };
    placed.dirty = false;

    let mut pending = placed.on_frame.is_some() && unapplied(placed, node == root);
    let mut index = 0;
    while index < unsafe { &*node }.children.len() {
        let child = unsafe { &*node }.children[index];
        pending |= unsafe { place(child, root, origin, hidden) };
        index += 1;
    }
    let placed = unsafe { &mut *node };
    placed.pending |= pending;
    placed.pending
}

/// Where the containing block of an absolute box is: its nearest positioned ancestor, or the root.
unsafe fn containing_block_origin(node: &Node) -> Point<f64> {
    let fixed = node.style.position == taffy::Position::Fixed;
    let mut current = node.parent;
    while !current.is_null() {
        let ancestor = unsafe { &*current };
        if ancestor.parent.is_null() || (!fixed && ancestor.style.position.is_positioned()) {
            return ancestor.origin;
        }
        current = ancestor.parent;
    }
    Point { x: 0.0, y: 0.0 }
}

/// The frame a view gets: a root sits at its own origin.
fn shown(node: &Node, is_root: bool) -> NLFrame {
    if is_root {
        return NLFrame {
            x: 0.0,
            y: 0.0,
            ..node.frame
        };
    }
    node.frame
}

fn unapplied(node: &Node, is_root: bool) -> bool {
    shown(node, is_root) != node.applied || node.insets != node.applied_insets
}

/// Gives each view under `root` whose frame or insets changed its new frame. Percentage padding can
/// change a view's insets without moving it, and a text view needs them, so insets count too.
///
/// # Safety
/// `root` and every node under it must be live.
pub unsafe fn apply(root: *mut Node) {
    unsafe { apply_from(root, root) }
}

unsafe fn apply_from(node: *mut Node, root: *mut Node) {
    let applied = unsafe { &mut *node };
    if !applied.pending {
        return;
    }
    applied.pending = false;
    if let Some(on_frame) = applied.on_frame
        && unapplied(applied, node == root)
    {
        let frame = shown(applied, node == root);
        applied.applied = frame;
        applied.applied_insets = applied.insets;
        unsafe { on_frame(applied.frame_context, frame.x, frame.y, frame.width, frame.height) };
    }
    // A view's frame callback may change the tree, so each child is read afresh.
    let mut index = 0;
    while index < unsafe { &*node }.children.len() {
        let child = unsafe { &*node }.children[index];
        unsafe { apply_from(child, root) };
        index += 1;
    }
}

/// Which way a length that falls between pixels goes.
#[derive(Clone, Copy, PartialEq)]
pub enum Round {
    Nearest,
    Up,
    Down,
}

impl Round {
    /// Where text starts: Yoga rounds it down.
    fn text_start(text: bool) -> Round {
        if text { Round::Down } else { Round::Nearest }
    }

    /// Where text ends: Yoga rounds it up if its size is a fraction of a pixel, and down if not.
    fn text_end(text: bool, pixels: f64) -> Round {
        if !text {
            return Round::Nearest;
        }
        let fraction = pixels % 1.0;
        let whole = near(fraction, 0.0) || near(fraction, 1.0);
        if whole { Round::Down } else { Round::Up }
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.0001
}

/// Snaps a length to the pixel grid as Yoga's `roundValueToPixelGrid` does: a length within a
/// ten-thousandth of a pixel is on it, and otherwise one goes the way `round` says, with halves going
/// up. A scale of zero leaves it as it is.
pub fn snap(value: f64, scale: f64, round: Round) -> f64 {
    if !scale.is_finite() || scale <= 0.0 || !value.is_finite() {
        return value;
    }
    let scaled = value * scale;
    let mut fraction = scaled % 1.0;
    if fraction < 0.0 {
        fraction += 1.0;
    }
    let up = if near(fraction, 0.0) {
        false
    } else if near(fraction, 1.0) {
        true
    } else {
        match round {
            Round::Up => true,
            Round::Down => false,
            Round::Nearest => fraction > 0.5 || near(fraction, 0.5),
        }
    };
    (scaled - fraction + if up { 1.0 } else { 0.0 }) / scale
}
