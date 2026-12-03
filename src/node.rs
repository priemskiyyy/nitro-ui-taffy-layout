use core::ffi::c_void;
use core::ptr;

use taffy::{Cache, Layout, Point, Style};

use crate::abi::{
    FrameCallback, MeasureCallback, NL_MEASURE_AT_MOST, NL_MEASURE_EXACTLY, NL_MEASURE_UNDEFINED, NLConstraintMode,
    NLFrame, NLInsets, NLSize,
};
use crate::style::initial_style;

/// The layout node a native view owns. A parent borrows its children: each node belongs to its own
/// view, which destroys it.
pub struct Node {
    pub style: Style,
    pub parent: *mut Node,
    pub children: Vec<*mut Node>,
    pub cache: Cache,
    /// The layout Taffy computed, relative to the node's containing block.
    pub unrounded: Layout,
    /// Where the last solve placed the node, in its root's coordinates, before snapping.
    pub origin: Point<f64>,
    /// Pixels per point: frames snap to this grid.
    pub scale: f32,
    /// The snapped frame, relative to the parent.
    pub frame: NLFrame,
    /// Padding plus border, from the last solve.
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
    /// The view's recent measurements, so it isn't asked the same thing twice.
    pub measurements: Measurements,
    pub on_frame: FrameCallback,
    pub frame_context: *mut c_void,
    /// The viewport of the last solve this node was the root of, as bits so NaN compares equal.
    pub viewport: Option<(u32, u32)>,
}

impl Node {
    pub fn new(scale: f32) -> Self {
        Node {
            style: initial_style(),
            parent: ptr::null_mut(),
            children: Vec::new(),
            cache: Cache::new(),
            unrounded: Layout::new(),
            origin: Point { x: 0.0, y: 0.0 },
            scale,
            frame: NLFrame::default(),
            insets: NLInsets::default(),
            applied: NLFrame::unapplied(),
            applied_insets: NLInsets::default(),
            pending: false,
            dirty: true,
            measure: None,
            measure_context: ptr::null_mut(),
            measurements: Measurements::default(),
            on_frame: None,
            frame_context: ptr::null_mut(),
            viewport: None,
        }
    }
}

/// A measurement: the constraints a view was given in each axis, and the size it answered.
#[derive(Clone, Copy)]
struct Measurement {
    width: Axis,
    height: Axis,
    size: NLSize,
}

/// One axis of a measurement's constraints.
#[derive(Clone, Copy)]
pub struct Axis {
    pub size: f32,
    pub mode: NLConstraintMode,
}

/// A view's last eight measurements, as many as Yoga keeps, reused as Yoga reuses them. Taffy asks a
/// view about its size in several passes, and many of those questions have an answer it already gave.
#[derive(Default)]
pub struct Measurements {
    entries: [Option<Measurement>; 8],
    next: usize,
}

impl Measurements {
    /// The size the view answered for constraints these must have the same answer as, or a new answer
    /// from `measure`.
    pub fn get_or(&mut self, width: Axis, height: Axis, measure: impl FnOnce() -> NLSize) -> NLSize {
        let found = self.entries.iter().flatten().find(|entry| {
            still_holds(width, entry.width, entry.size.width) && still_holds(height, entry.height, entry.size.height)
        });
        if let Some(entry) = found {
            return entry.size;
        }
        let size = measure();
        self.entries[self.next] = Some(Measurement { width, height, size });
        self.next = (self.next + 1) % self.entries.len();
        size
    }

    pub fn clear(&mut self) {
        *self = Measurements::default();
    }
}

fn near(a: f32, b: f32) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() < 0.0001
}

/// Whether a view that answered `answered` for `asked` must answer the same for `wanted`, by the rules
/// of Yoga's `canUseCachedMeasurement`: the same constraint; exactly the size it answered; at most a
/// size its natural size fits in; or a tighter maximum that its answer to a looser one still fits.
fn still_holds(wanted: Axis, asked: Axis, answered: f32) -> bool {
    let same = wanted.mode == asked.mode && near(wanted.size, asked.size);
    let exactly_its_answer = wanted.mode == NL_MEASURE_EXACTLY && near(wanted.size, answered);
    let natural_fits = wanted.mode == NL_MEASURE_AT_MOST
        && asked.mode == NL_MEASURE_UNDEFINED
        && (wanted.size >= answered || near(wanted.size, answered));
    let tighter_fits = wanted.mode == NL_MEASURE_AT_MOST
        && asked.mode == NL_MEASURE_AT_MOST
        && !asked.size.is_nan()
        && !wanted.size.is_nan()
        && !answered.is_nan()
        && asked.size > wanted.size
        && (answered <= wanted.size || near(wanted.size, answered));
    same || exactly_its_answer || natural_fits || tighter_fits
}

/// Clears the cached layouts of `node` and its ancestors, so the next solve lays them out again. The
/// node's own measurements go too: its view may have changed what it shows.
///
/// # Safety
/// `node` and its ancestors must be live nodes.
pub unsafe fn mark_dirty(node: *mut Node) {
    unsafe { &mut *node }.measurements.clear();
    let mut current = node;
    while !current.is_null() {
        let node = unsafe { &mut *current };
        node.cache.clear();
        if node.dirty {
            // Its ancestors were marked with it.
            return;
        }
        node.dirty = true;
        current = node.parent;
    }
}

/// Marks `node` and its ancestors as having frames to apply.
///
/// # Safety
/// `node` and its ancestors must be live nodes.
pub unsafe fn mark_pending(node: *mut Node) {
    let mut current = node;
    while !current.is_null() {
        let node = unsafe { &mut *current };
        if node.pending {
            return;
        }
        node.pending = true;
        current = node.parent;
    }
}

/// The index of `child` among `parent`'s children.
/// Where `child` is among `parent`'s children. The search starts at the end: views are torn down from
/// the last one, as React unmounts them.
pub fn index_of(parent: &Node, child: *mut Node) -> Option<usize> {
    parent.children.iter().rposition(|&each| each == child)
}

/// Takes `child` out of its parent, if it has one.
///
/// # Safety
/// `child` and its ancestors must be live nodes.
pub unsafe fn detach(child: *mut Node) {
    let parent = unsafe { (*child).parent };
    if parent.is_null() {
        return;
    }
    let owner = unsafe { &mut *parent };
    if let Some(index) = index_of(owner, child) {
        owner.children.remove(index);
    }
    unsafe {
        (*child).parent = ptr::null_mut();
        mark_dirty(parent);
        mark_dirty(child);
    }
}
