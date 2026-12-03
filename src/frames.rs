//! Solving a tree, snapping its frames to the pixel grid, and giving views their frames.
//!
//! These run inside a pass (see `later.rs`): the tree can't change meanwhile, and nothing is held
//! while a view's frame callback runs, as the view may read its node then.

use taffy::{
    AvailableSpace, Dimension, Display, LengthPercentageAuto, Point, Position, ResolveOrZero, Size, compute_root_layout,
};

use crate::abi::NLFrame;
use crate::node::{Node, no_static_nodes};
use crate::tree::{Tree, id};

/// Lays out the tree under `root` in a viewport, where NaN is an intrinsic dimension.
///
/// # Safety
/// `root` and every node under it must be live.
pub unsafe fn solve(root: *mut Node, width: f32, height: f32) {
    let viewport = Some((width.to_bits(), height.to_bits()));
    let same_viewport = unsafe { (*root).viewport } == viewport;
    if same_viewport && !unsafe { (*root).dirty } {
        return;
    }
    if !same_viewport {
        unsafe { (*root).cache.clear() };
    }
    unsafe { (*root).viewport = viewport };

    // Yoga and Starlight size a root whose size is auto to the viewport exactly. Taffy fits a flex root
    // to its content, so the root is given the viewport's size for the solve.
    let styled = unsafe { (*root).style.size };
    unsafe { (*root).style.size = viewport_size(&(*root).style, width, height) };
    compute_root_layout(
        &mut Tree::new(root),
        id(root),
        Size {
            width: space(width),
            height: space(height),
        },
    );
    unsafe { (*root).style.size = styled };

    let start = Placement {
        origin: Point { x: 0.0, y: 0.0 },
        shift: Point { x: 0.0, y: 0.0 },
        hidden: false,
    };
    unsafe { place(root, root, start) };
}

/// The root's size for a solve: what it's styled, or the viewport less its margins where that's auto.
fn viewport_size(style: &taffy::Style, width: f32, height: f32) -> Size<Dimension> {
    let margin = style
        .margin
        .resolve_or_zero(width.is_finite().then_some(width), |_, _| 0.0);
    Size {
        width: fill(
            style.size.width,
            style.max_size.width,
            width,
            margin.left + margin.right,
        ),
        height: fill(
            style.size.height,
            style.max_size.height,
            height,
            margin.top + margin.bottom,
        ),
    }
}

fn fill(styled: Dimension, maximum: LengthPercentageAuto, viewport: f32, margins: f32) -> Dimension {
    if !styled.is_auto() || !maximum.is_auto() || !viewport.is_finite() {
        return styled;
    }
    Dimension::length((viewport - margins).max(0.0))
}

fn space(viewport: f32) -> AvailableSpace {
    if !viewport.is_finite() {
        return AvailableSpace::MaxContent;
    }
    AvailableSpace::Definite(viewport)
}

/// Where a parent ended up, as its children are placed.
#[derive(Clone, Copy)]
struct Placement {
    origin: Point<f64>,
    /// How far it moved since it was last placed.
    shift: Point<f64>,
    hidden: bool,
}

/// Places `node` and its subtree after a solve: works out where each node is, snaps its frame to the
/// pixel grid as Yoga does, and marks the branches with frames their views haven't been given. Returns
/// whether `node`'s subtree has frames to give.
///
/// A subtree Taffy left as it was is skipped when it stayed where it was, or when it moved with its
/// parent by a whole number of pixels: frames are relative to the parent, and snapping only depends on
/// where a node is through the fraction of a pixel it starts at. A skipped subtree's origins are then
/// out by whole pixels, which is harmless: a node is placed from its parent's origin, and the first
/// time something in it changes, it's placed again.
///
/// # Safety
/// `node`, `root` and everything under `root` must be live.
unsafe fn place(node: *mut Node, root: *mut Node, parent: Placement) -> bool {
    let hidden = parent.hidden || unsafe { (*node).style.display } == Display::None;
    let origin = unsafe { origin_of(node, parent.origin, hidden) };
    let placed = unsafe { &*node };
    let shift = Point {
        x: origin.x - placed.origin.x,
        y: origin.y - placed.origin.y,
    };
    let laid_out_again = placed.touched || placed.dirty;
    if !laid_out_again && (stayed(shift, parent.shift) || carried(parent.shift, placed.scale)) {
        return placed.pending;
    }
    unsafe { snap(node, origin, parent.origin) };

    let here = Placement { origin, shift, hidden };
    let mut pending = unsafe { (*node).on_frame.is_some() && unapplied(&*node, node == root) };
    let mut index = 0;
    while let Some(child) = unsafe { child_at(node, index) } {
        pending |= unsafe { place(child, root, here) };
        index += 1;
    }
    let placed = unsafe { &mut *node };
    placed.pending |= pending;
    placed.pending
}

/// Whether neither a node nor its parent moved.
fn stayed(shift: Point<f64>, parent_shift: Point<f64>) -> bool {
    let still = |shift: Point<f64>| shift.x == 0.0 && shift.y == 0.0;
    still(shift) && still(parent_shift)
}

/// Whether a node that Taffy left as it was moved only as its parent did, by whole pixels. An absolute
/// box moves with its containing block, which is its parent unless the parent is static: so while any
/// node is static, a box might move differently, and nothing is carried.
fn carried(parent_shift: Point<f64>, scale: f32) -> bool {
    let scale = f64::from(scale);
    let whole = |shift: f64| (shift * scale).fract().abs() < 1e-9;
    no_static_nodes() && whole(parent_shift.x) && whole(parent_shift.y)
}

/// `node`'s child at `index`, read afresh each time.
///
/// # Safety
/// `node` must be live.
unsafe fn child_at(node: *mut Node, index: usize) -> Option<*mut Node> {
    let children = unsafe { &(*node).children };
    children.get(index).copied()
}

/// Where Taffy put `node`, in its root's coordinates, before snapping. An absolute box's location is
/// relative to its containing block, which may be further up than its parent. A hidden subtree is laid
/// out at its parent's origin.
///
/// # Safety
/// `node` and its ancestors must be live, and its ancestors placed in this solve.
unsafe fn origin_of(node: *mut Node, parent_origin: Point<f64>, hidden: bool) -> Point<f64> {
    let location = unsafe { (*node).location };
    let absolute = !hidden && unsafe { (*node).style.position.is_out_of_flow() };
    let base = if absolute {
        unsafe { containing_block_origin(node) }
    } else {
        parent_origin
    };
    Point {
        x: base.x + f64::from(location.x),
        y: base.y + f64::from(location.y),
    }
}

/// Where an absolute box's containing block is: its nearest positioned ancestor, or the root.
///
/// # Safety
/// `node` and its ancestors must be live, and its ancestors placed in this solve.
unsafe fn containing_block_origin(node: *mut Node) -> Point<f64> {
    let fixed = unsafe { (*node).style.position } == Position::Fixed;
    let mut current = unsafe { (*node).parent };
    while let Some(ancestor) = unsafe { current.as_ref() } {
        let topmost = ancestor.parent.is_null();
        if topmost || (!fixed && ancestor.style.position.is_positioned()) {
            return ancestor.origin;
        }
        current = ancestor.parent;
    }
    Point { x: 0.0, y: 0.0 }
}

/// Snaps `node`'s frame to the pixel grid as Yoga's `roundLayoutResultsToPixelGrid` does, and keeps
/// where it is and that it's laid out.
///
/// # Safety
/// `node` must be live.
unsafe fn snap(node: *mut Node, origin: Point<f64>, parent_origin: Point<f64>) {
    let placed = unsafe { &mut *node };
    // Yoga treats a node its view measures as text, and never rounds text smaller: it would be cut off.
    let text = placed.measure.is_some();
    let scale = f64::from(placed.scale);
    let (width, height) = (f64::from(placed.size.width), f64::from(placed.size.height));
    let start = Round::start(text);
    let left = to_grid(origin.x, scale, start);
    let top = to_grid(origin.y, scale, start);
    let right = to_grid(origin.x + width, scale, Round::end(text, width * scale));
    let bottom = to_grid(origin.y + height, scale, Round::end(text, height * scale));
    placed.frame = NLFrame {
        x: to_grid(origin.x - parent_origin.x, scale, start) as f32,
        y: to_grid(origin.y - parent_origin.y, scale, start) as f32,
        width: (right - left) as f32,
        height: (bottom - top) as f32,
    };
    placed.origin = origin;
    placed.touched = false;
    placed.dirty = false;
}

/// The frame a view is shown: a root sits at its own origin.
fn shown(node: &Node, is_root: bool) -> NLFrame {
    if !is_root {
        return node.frame;
    }
    NLFrame {
        x: 0.0,
        y: 0.0,
        ..node.frame
    }
}

fn unapplied(node: &Node, is_root: bool) -> bool {
    shown(node, is_root) != node.applied || node.insets != node.applied_insets
}

/// Gives each view under `root` whose frame or insets changed its new frame. Percentage padding can
/// change a view's insets without moving it, and a text view needs them, so insets count too.
///
/// # Safety
/// `root` and every node under it must be live, and each frame callback must accept its context.
pub unsafe fn apply(root: *mut Node) {
    unsafe { apply_from(root, root) }
}

unsafe fn apply_from(node: *mut Node, root: *mut Node) {
    if !unsafe { (*node).pending } {
        return;
    }
    unsafe { (*node).pending = false };
    unsafe { give_frame(node, node == root) };
    let mut index = 0;
    while let Some(child) = unsafe { child_at(node, index) } {
        unsafe { apply_from(child, root) };
        index += 1;
    }
}

/// Gives `node`'s view its frame, if it has a callback and the frame changed.
///
/// # Safety
/// `node` must be live, and its frame callback must accept its context.
unsafe fn give_frame(node: *mut Node, is_root: bool) {
    let Some(show) = (unsafe { (*node).on_frame }) else {
        return;
    };
    let given = unsafe { &mut *node };
    if !unapplied(given, is_root) {
        return;
    }
    let frame = shown(given, is_root);
    given.applied = frame;
    given.applied_insets = given.insets;
    let context = given.frame_context;
    // The view may read its node now, so nothing here holds it.
    unsafe { show(context, frame.x, frame.y, frame.width, frame.height) };
}

/// Which way a length that falls between pixels goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    Nearest,
    Up,
    Down,
}

impl Round {
    /// Where a node starts. Text starts at the pixel at or before it.
    fn start(text: bool) -> Round {
        if text {
            return Round::Down;
        }
        Round::Nearest
    }

    /// Where a node ends. Text whose size is a fraction of a pixel ends at the pixel after it, and
    /// text that's a whole number of pixels at the one at or before it.
    fn end(text: bool, pixels: f64) -> Round {
        if !text {
            return Round::Nearest;
        }
        let fraction = pixels % 1.0;
        if near(fraction, 0.0) || near(fraction, 1.0) {
            return Round::Down;
        }
        Round::Up
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.0001
}

/// Snaps a length to the pixel grid as Yoga's `roundValueToPixelGrid` does: a length within a
/// ten-thousandth of a pixel is on it, and otherwise it goes the way `round` says, with halves going
/// up. A scale of zero leaves it as it is.
#[must_use]
pub fn to_grid(value: f64, scale: f64, round: Round) -> f64 {
    if !scale.is_finite() || scale <= 0.0 || !value.is_finite() {
        return value;
    }
    let scaled = value * scale;
    let fraction = scaled.rem_euclid(1.0);
    let whole = scaled - fraction;
    if near(fraction, 0.0) {
        return whole / scale;
    }
    if near(fraction, 1.0) {
        return (whole + 1.0) / scale;
    }
    let up = match round {
        Round::Up => true,
        Round::Down => false,
        Round::Nearest => fraction > 0.5 || near(fraction, 0.5),
    };
    (whole + if up { 1.0 } else { 0.0 }) / scale
}

#[cfg(test)]
mod tests {
    use super::{Round, to_grid};

    #[test]
    fn lengths_snap_to_the_nearest_pixel_with_halves_going_up() {
        assert_eq!(to_grid(33.333_333, 2.0, Round::Nearest), 33.5);
        assert_eq!(to_grid(10.25, 2.0, Round::Nearest), 10.5);
        assert_eq!(to_grid(10.2, 2.0, Round::Nearest), 10.0);
        assert_eq!(to_grid(-0.25, 2.0, Round::Nearest), 0.0);
        assert_eq!(to_grid(-0.3, 2.0, Round::Nearest), -0.5);
    }

    #[test]
    fn a_length_within_a_ten_thousandth_of_a_pixel_is_on_it() {
        assert_eq!(to_grid(10.000_01, 3.0, Round::Up), 10.0);
        assert_eq!(to_grid(9.999_99, 3.0, Round::Down), 10.0);
    }

    #[test]
    fn text_rounds_outward() {
        assert_eq!(to_grid(10.1, 1.0, Round::Up), 11.0);
        assert_eq!(to_grid(10.9, 1.0, Round::Down), 10.0);
        assert_eq!(Round::start(true), Round::Down);
        assert_eq!(Round::end(true, 50.4), Round::Up);
        assert_eq!(Round::end(true, 50.0), Round::Down);
        assert_eq!(Round::end(false, 50.4), Round::Nearest);
    }

    #[test]
    fn a_scale_that_is_not_a_grid_leaves_lengths_as_they_are() {
        assert_eq!(to_grid(10.3, 0.0, Round::Nearest), 10.3);
        assert_eq!(to_grid(10.3, f64::NAN, Round::Nearest), 10.3);
        assert!(to_grid(f64::INFINITY, 1.0, Round::Nearest).is_infinite());
    }
}
