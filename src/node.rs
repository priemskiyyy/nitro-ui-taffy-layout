//! The node a native view owns, and the changes to the tree.
//!
//! These run only outside a solve or apply (see `later.rs`), so each can hold its nodes while it
//! changes them. Code that runs inside a pass reaches nodes through raw pointers, one field at a time,
//! and holds nothing while a view's callback runs.

use core::ffi::c_void;
use core::ptr;

use taffy::{Cache, Point, Position, Size, Style};

use crate::abi::{ConstraintMode, FrameCallback, MeasureCallback, NLFrame, NLInsets, NLSize};
use crate::style::initial_style;

/// The layout node a native view owns. A parent borrows its children: each node belongs to its own
/// view, which destroys it.
pub struct Node {
    pub style: Style,
    pub parent: *mut Node,
    pub children: Vec<*mut Node>,
    pub cache: Cache,
    /// Where Taffy put the node, relative to its containing block, before snapping.
    pub location: Point<f32>,
    /// The size Taffy gave the node, before snapping.
    pub size: Size<f32>,
    /// Whether the last solve gave this node or one of its descendants a new layout.
    pub touched: bool,
    /// The content box this node lays its children out in, set while it lays them out (see tree.rs).
    pub room: Size<Option<f32>>,
    /// Where the last solve placed the node, in its root's coordinates, before snapping.
    pub origin: Point<f64>,
    /// Pixels per point: frames snap to this grid.
    pub scale: f32,
    /// The snapped frame, relative to the parent.
    pub frame: NLFrame,
    /// Padding plus border, from the last solve that laid the node out.
    pub insets: NLInsets,
    /// The frame and insets the view was last given.
    pub applied: NLFrame,
    pub applied_insets: NLInsets,
    /// Whether this node or a descendant has a frame its view hasn't been given yet.
    pub pending: bool,
    /// Whether the node needs a solve. A dirty node's ancestors are dirty too.
    pub dirty: bool,
    pub measure: MeasureCallback,
    pub measure_context: *mut c_void,
    /// A measured view's recent answers, made on its first measurement.
    pub measurements: Option<Box<Measurements>>,
    pub on_frame: FrameCallback,
    pub frame_context: *mut c_void,
    /// The viewport of the last solve this node was the root of, as bits so NaN compares equal.
    pub viewport: Option<(u32, u32)>,
}

impl Node {
    #[must_use]
    pub fn new(scale: f32) -> Self {
        Node {
            style: initial_style(),
            parent: ptr::null_mut(),
            children: Vec::new(),
            cache: Cache::new(),
            location: Point { x: 0.0, y: 0.0 },
            size: Size {
                width: 0.0,
                height: 0.0,
            },
            touched: false,
            room: Size {
                width: None,
                height: None,
            },
            origin: Point { x: 0.0, y: 0.0 },
            scale,
            // Like Yoga's, a node that was never laid out has no size.
            frame: NLFrame::unapplied(),
            insets: NLInsets::default(),
            applied: NLFrame::unapplied(),
            applied_insets: NLInsets::default(),
            pending: false,
            dirty: true,
            measure: None,
            measure_context: ptr::null_mut(),
            measurements: None,
            on_frame: None,
            frame_context: ptr::null_mut(),
            viewport: None,
        }
    }
}

/// One axis of the constraints a view is measured under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub size: f32,
    pub mode: ConstraintMode,
}

impl Axis {
    /// The constraint can't go past `limit`: an undefined size becomes "at most" it, as Yoga's
    /// `constrainMaxSizeForMode` makes it.
    #[must_use]
    pub fn within(self, limit: Option<f32>) -> Axis {
        let Some(limit) = limit else { return self };
        match self.mode {
            ConstraintMode::Undefined => Axis {
                size: limit,
                mode: ConstraintMode::AtMost,
            },
            ConstraintMode::Exactly | ConstraintMode::AtMost => Axis {
                size: self.size.min(limit),
                mode: self.mode,
            },
        }
    }
}

#[derive(Clone, Copy)]
struct Measurement {
    width: Axis,
    height: Axis,
    size: NLSize,
}

/// A view's last eight measurements, as many as Yoga keeps, reused as Yoga reuses them. Taffy asks a
/// view about its size in several passes, and many of those questions have an answer it already gave.
#[derive(Default)]
pub struct Measurements {
    entries: [Option<Measurement>; 8],
    next: usize,
}

impl Measurements {
    /// The size the view answered for constraints that must get the same answer, if it answered one.
    #[must_use]
    pub fn find(&self, width: Axis, height: Axis) -> Option<NLSize> {
        self.entries
            .iter()
            .flatten()
            .find(|entry| {
                still_holds(width, entry.width, entry.size.width)
                    && still_holds(height, entry.height, entry.size.height)
            })
            .map(|entry| entry.size)
    }

    pub fn store(&mut self, width: Axis, height: Axis, size: NLSize) {
        self.entries[self.next] = Some(Measurement { width, height, size });
        self.next = (self.next + 1) % self.entries.len();
    }
}

fn near(a: f32, b: f32) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() < 0.0001
}

/// Whether a view that answered `answered` for `asked` must answer the same for `wanted`, by the rules
/// of Yoga's `canUseCachedMeasurement`: the same constraint; exactly the size it answered; at most a
/// size its natural size fits in; or a tighter maximum that its answer to a looser one still fits.
fn still_holds(wanted: Axis, asked: Axis, answered: f32) -> bool {
    if wanted.mode == asked.mode && near(wanted.size, asked.size) {
        return true;
    }
    match (wanted.mode, asked.mode) {
        (ConstraintMode::Exactly, _) => near(wanted.size, answered),
        (ConstraintMode::AtMost, ConstraintMode::Undefined) => wanted.size >= answered || near(wanted.size, answered),
        (ConstraintMode::AtMost, ConstraintMode::AtMost) => {
            asked.size > wanted.size && (answered <= wanted.size || near(wanted.size, answered))
        }
        (ConstraintMode::AtMost, ConstraintMode::Exactly) | (ConstraintMode::Undefined, _) => false,
    }
}

/// Clears the cached layouts of `node` and its ancestors, so the next solve lays them out again. The
/// node's own measurements go too: its view may show something else now.
///
/// # Safety
/// `node` and its ancestors must be live, and no solve or apply may be running.
pub unsafe fn mark_dirty(node: *mut Node) {
    unsafe { (*node).measurements = None };
    unsafe { mark_layout_dirty(node) };
}

/// Clears the cached layouts of `node` and its ancestors, and keeps its measurements.
///
/// # Safety
/// As for `mark_dirty`.
unsafe fn mark_layout_dirty(node: *mut Node) {
    let mut current = node;
    while let Some(node) = unsafe { current.as_mut() } {
        node.cache.clear();
        if node.dirty {
            // Its ancestors were marked with it.
            return;
        }
        node.dirty = true;
        current = node.parent;
    }
}

thread_local! {
    /// How many live nodes are static. NitroUI lays out on one thread, so one count serves its trees.
    static STATIC_NODES: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Whether every absolute box's containing block is its parent: true while no node is static.
#[must_use]
pub fn no_static_nodes() -> bool {
    STATIC_NODES.get() == 0
}

/// Keeps count of static nodes as a node's position changes from `was` to `is`.
pub fn count_static(was: Position, is: Position) {
    let was_static = was == Position::Static;
    let is_static = is == Position::Static;
    if was_static == is_static {
        return;
    }
    if is_static {
        STATIC_NODES.set(STATIC_NODES.get() + 1);
        return;
    }
    STATIC_NODES.set(STATIC_NODES.get() - 1);
}

/// Marks `node` and its ancestors as having frames to give.
///
/// # Safety
/// As for `mark_dirty`.
pub unsafe fn mark_pending(node: *mut Node) {
    let mut current = node;
    while let Some(node) = unsafe { current.as_mut() } {
        if node.pending {
            return;
        }
        node.pending = true;
        current = node.parent;
    }
}

/// # Safety
/// As for `mark_dirty`.
pub unsafe fn set_scale(node: *mut Node, scale: f32) {
    if unsafe { (*node).scale } == scale {
        return;
    }
    unsafe { (*node).scale = scale };
    unsafe { mark_dirty(node) };
}

/// # Safety
/// As for `mark_dirty`, and `callback` must accept `context` while the node lives.
pub unsafe fn set_measure(node: *mut Node, context: *mut c_void, callback: MeasureCallback) {
    let measured = unsafe { &mut *node };
    measured.measure_context = context;
    measured.measure = callback;
    unsafe { mark_dirty(node) };
}

/// # Safety
/// As for `mark_dirty`, and `callback` must accept `context` while the node lives.
pub unsafe fn set_on_frame(node: *mut Node, context: *mut c_void, callback: FrameCallback) {
    let framed = unsafe { &mut *node };
    if framed.frame_context == context && same_callback(framed.on_frame, callback) {
        return;
    }
    framed.frame_context = context;
    framed.on_frame = callback;
    framed.applied = NLFrame::unapplied();
    if callback.is_some() {
        unsafe { mark_pending(node) };
    }
}

// The same function can have two addresses, so this may miss and give the view its frame again.
fn same_callback(current: FrameCallback, next: FrameCallback) -> bool {
    match (current, next) {
        (Some(current), Some(next)) => core::ptr::fn_addr_eq(current, next),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    }
}

/// Where `child` is among `parent`'s children. The search starts at the end: views are torn down from
/// the last one, as React unmounts them.
fn index_of(parent: &Node, child: *mut Node) -> Option<usize> {
    parent.children.iter().rposition(|&each| each == child)
}

/// The node after `node` in its parent's children, or null.
///
/// # Safety
/// `node` and its parent must be live.
pub unsafe fn next_sibling(node: *mut Node) -> *mut Node {
    let Some(parent) = (unsafe { (*node).parent.as_ref() }) else {
        return ptr::null_mut();
    };
    let Some(index) = index_of(parent, node) else {
        return ptr::null_mut();
    };
    parent.children.get(index + 1).copied().unwrap_or(ptr::null_mut())
}

/// Takes `child` out of its parent, if it has one. The child keeps its cached layouts: they hold for
/// its subtree wherever it goes next.
///
/// # Safety
/// As for `mark_dirty`.
unsafe fn detach(child: *mut Node) {
    let parent = unsafe { (*child).parent };
    let Some(owner) = (unsafe { parent.as_mut() }) else {
        return;
    };
    if let Some(index) = index_of(owner, child) {
        owner.children.remove(index);
    }
    unsafe { (*child).parent = ptr::null_mut() };
    unsafe { mark_layout_dirty(parent) };
}

/// Whether `node` is `ancestor` or lies under it.
///
/// # Safety
/// `node` and its ancestors must be live.
unsafe fn is_within(node: *mut Node, ancestor: *mut Node) -> bool {
    let mut current = node;
    while !current.is_null() {
        if current == ancestor {
            return true;
        }
        current = unsafe { (*current).parent };
    }
    false
}

/// Whether inserting `child` under `parent` would put a node inside itself. NitroUI never does, so
/// this is checked only in a NITRO_DEBUG build, where it stops the program, as the Yoga and Starlight
/// providers' checks do.
///
/// # Safety
/// `parent`, `child` and their ancestors must be live.
unsafe fn makes_cycle(parent: *mut Node, child: *mut Node) -> bool {
    if !cfg!(feature = "nitro-debug") {
        return false;
    }
    let cycle = unsafe { is_within(parent, child) };
    assert!(!cycle, "A node can't be inserted inside itself");
    cycle
}

/// # Safety
/// As for `mark_dirty`, for `parent` and `child`.
pub unsafe fn append(parent: *mut Node, child: *mut Node) {
    if unsafe { (*parent).children.last() } == Some(&child) || unsafe { makes_cycle(parent, child) } {
        return;
    }
    unsafe { detach(child) };
    unsafe { (*parent).children.push(child) };
    unsafe { (*child).parent = parent };
    unsafe { mark_layout_dirty(parent) };
}

/// # Safety
/// As for `mark_dirty`, for `parent`, `child` and `before`, which may be null.
pub unsafe fn insert_before(parent: *mut Node, child: *mut Node, before: *mut Node) {
    let belongs = !before.is_null() && unsafe { (*before).parent } == parent;
    assert!(
        belongs || !cfg!(feature = "nitro-debug"),
        "The reference node must belong to this parent"
    );
    if !belongs || child == before || unsafe { makes_cycle(parent, child) } {
        return;
    }
    if unsafe { (*child).parent } == parent && unsafe { next_sibling(child) } == before {
        return;
    }
    unsafe { detach(child) };
    let Some(index) = index_of(unsafe { &*parent }, before) else {
        return;
    };
    unsafe { (*parent).children.insert(index, child) };
    unsafe { (*child).parent = parent };
    unsafe { mark_layout_dirty(parent) };
}

/// Takes `child` out of `parent`. Like Yoga, the removed child is dirty, as laid out on its own, as a
/// portal's root may be, it needs a solve; and its frame is gone until it's laid out again. A child that
/// only moves keeps both.
///
/// # Safety
/// As for `mark_dirty`, for `parent` and `child`.
pub unsafe fn remove(parent: *mut Node, child: *mut Node) {
    if unsafe { (*child).parent } != parent {
        return;
    }
    unsafe { detach(child) };
    unsafe { mark_layout_dirty(child) };
    unsafe { (*child).frame = NLFrame::unapplied() };
}

/// Takes `node` out of the tree and frees it. Its children stay alive, unparented: their own views
/// destroy them.
///
/// # Safety
/// As for `mark_dirty`, and `node` must not be used again.
pub unsafe fn destroy(node: *mut Node) {
    unsafe { detach(node) };
    for child in core::mem::take(unsafe { &mut (*node).children }) {
        unsafe { (*child).parent = ptr::null_mut() };
        unsafe { mark_layout_dirty(child) };
    }
    let destroyed = unsafe { Box::from_raw(node) };
    count_static(destroyed.style.position, Position::Relative);
    drop(destroyed);
}

#[cfg(test)]
mod tests {
    use super::{Axis, Measurements};
    use crate::abi::{ConstraintMode, NLSize};

    fn exactly(size: f32) -> Axis {
        Axis {
            size,
            mode: ConstraintMode::Exactly,
        }
    }

    fn at_most(size: f32) -> Axis {
        Axis {
            size,
            mode: ConstraintMode::AtMost,
        }
    }

    fn open() -> Axis {
        Axis {
            size: f32::NAN,
            mode: ConstraintMode::Undefined,
        }
    }

    fn measured(width: Axis, height: Axis, size: NLSize) -> Measurements {
        let mut measurements = Measurements::default();
        measurements.store(width, height, size);
        measurements
    }

    const NATURAL: NLSize = NLSize {
        width: 120.0,
        height: 18.0,
    };

    #[test]
    fn the_same_constraints_get_the_same_answer() {
        let known = measured(at_most(300.0), open(), NATURAL);
        assert_eq!(known.find(at_most(300.0), open()), Some(NATURAL));
        assert_eq!(measured(open(), open(), NATURAL).find(open(), open()), Some(NATURAL));
    }

    #[test]
    fn exactly_the_size_answered_gets_the_same_answer() {
        let known = measured(open(), open(), NATURAL);
        assert_eq!(known.find(exactly(120.0), exactly(18.0)), Some(NATURAL));
        assert_eq!(known.find(exactly(100.0), exactly(18.0)), None);
    }

    #[test]
    fn a_maximum_the_natural_size_fits_gets_the_natural_size() {
        let known = measured(open(), open(), NATURAL);
        assert_eq!(known.find(at_most(200.0), open()), Some(NATURAL));
        assert_eq!(known.find(at_most(120.0), open()), Some(NATURAL));
        assert_eq!(known.find(at_most(100.0), open()), None);
    }

    #[test]
    fn a_tighter_maximum_that_the_answer_still_fits_gets_the_same_answer() {
        let known = measured(at_most(300.0), open(), NATURAL);
        assert_eq!(known.find(at_most(150.0), open()), Some(NATURAL));
        assert_eq!(known.find(at_most(100.0), open()), None);
        // A looser maximum might let the content spread out: it's asked again.
        assert_eq!(known.find(at_most(400.0), open()), None);
    }

    #[test]
    fn an_open_size_is_never_taken_from_a_bounded_answer() {
        let known = measured(at_most(300.0), open(), NATURAL);
        assert_eq!(known.find(open(), open()), None);
    }

    #[test]
    fn eight_answers_are_kept_and_the_oldest_goes_first() {
        let mut known = Measurements::default();
        for width in 1..=9_u8 {
            known.store(
                exactly(f32::from(width)),
                open(),
                NLSize {
                    width: f32::from(width),
                    height: 1.0,
                },
            );
        }
        assert_eq!(known.find(exactly(1.0), open()), None);
        assert!(known.find(exactly(2.0), open()).is_some());
        assert!(known.find(exactly(9.0), open()).is_some());
    }

    #[test]
    fn a_maximum_bounds_a_constraint() {
        assert_eq!(open().within(Some(80.0)), at_most(80.0));
        assert_eq!(at_most(100.0).within(Some(80.0)), at_most(80.0));
        assert_eq!(exactly(100.0).within(Some(80.0)), exactly(80.0));
        assert_eq!(at_most(50.0).within(None), at_most(50.0));
    }
}
