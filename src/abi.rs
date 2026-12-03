//! The C functions of nitro-ui-layout's `Layout.h`, which NitroUI's renderer calls.
//!
//! `NLNodeFromHandle` and `NLNullNode` come from nitro-ui-layout's common library, and the rest are
//! here. A node is created by its view, which passes it back until it destroys it, so these trust the
//! pointers they're given, as the Yoga and Starlight providers do.

#![allow(non_snake_case)]

use core::ffi::{c_int, c_void};
use core::ptr;

use crate::node::{Node, detach, index_of, mark_dirty, mark_pending};
use crate::{frames, style};

pub type NLNodeRef = *mut Node;

pub type NLConstraintMode = c_int;
pub const NL_MEASURE_UNDEFINED: NLConstraintMode = 0;
pub const NL_MEASURE_EXACTLY: NLConstraintMode = 1;
pub const NL_MEASURE_AT_MOST: NLConstraintMode = 2;

pub type NLLengthUnit = c_int;
pub const NL_POINT: NLLengthUnit = 0;
pub const NL_PERCENT: NLLengthUnit = 1;

pub type NLEdge = c_int;
pub const NL_LEFT: NLEdge = 0;
pub const NL_RIGHT: NLEdge = 1;
pub const NL_TOP: NLEdge = 2;
pub const NL_BOTTOM: NLEdge = 3;

pub type NLFlexDirection = c_int;
pub const NL_COLUMN: NLFlexDirection = 0;
pub const NL_ROW: NLFlexDirection = 1;
pub const NL_ROW_REVERSE: NLFlexDirection = 2;
pub const NL_COLUMN_REVERSE: NLFlexDirection = 3;

pub type NLFlexWrap = c_int;
pub const NL_NO_WRAP: NLFlexWrap = 0;
pub const NL_WRAP: NLFlexWrap = 1;
pub const NL_WRAP_REVERSE: NLFlexWrap = 2;

pub type NLAlignment = c_int;
pub const NL_ALIGN_AUTO: NLAlignment = 0;
pub const NL_ALIGN_STRETCH: NLAlignment = 1;
pub const NL_ALIGN_START: NLAlignment = 2;
pub const NL_ALIGN_END: NLAlignment = 3;
pub const NL_ALIGN_CENTER: NLAlignment = 4;
pub const NL_ALIGN_BASELINE: NLAlignment = 5;

pub type NLJustification = c_int;
pub const NL_JUSTIFY_START: NLJustification = 0;
pub const NL_JUSTIFY_CENTER: NLJustification = 1;
pub const NL_JUSTIFY_END: NLJustification = 2;
pub const NL_JUSTIFY_SPACE_BETWEEN: NLJustification = 3;
pub const NL_JUSTIFY_SPACE_AROUND: NLJustification = 4;
pub const NL_JUSTIFY_SPACE_EVENLY: NLJustification = 5;

pub type NLPositionType = c_int;
pub const NL_ABSOLUTE: NLPositionType = 0;
pub const NL_RELATIVE: NLPositionType = 1;
pub const NL_STATIC: NLPositionType = 2;

pub type NLOverflow = c_int;
pub const NL_OVERFLOW_VISIBLE: NLOverflow = 0;
pub const NL_OVERFLOW_HIDDEN: NLOverflow = 1;
pub const NL_OVERFLOW_SCROLL: NLOverflow = 2;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NLSize {
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NLFrame {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl NLFrame {
    /// A frame no view was given: NaN never equals a solved frame.
    #[must_use]
    pub const fn unapplied() -> Self {
        NLFrame {
            x: 0.0,
            y: 0.0,
            width: f32::NAN,
            height: f32::NAN,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NLInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

pub type MeasureCallback =
    Option<unsafe extern "C" fn(*mut c_void, f32, NLConstraintMode, f32, NLConstraintMode) -> NLSize>;
pub type FrameCallback = Option<unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32)>;

fn node<'a>(node: NLNodeRef) -> &'a mut Node {
    unsafe { &mut *node }
}

#[unsafe(no_mangle)]
pub extern "C" fn NLCreate(pixels_per_point: f32) -> NLNodeRef {
    Box::into_raw(Box::new(Node::new(pixels_per_point)))
}

/// # Safety
/// `target` must be a live node. Its children stay alive: their own views destroy them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLDestroy(target: NLNodeRef) {
    unsafe { detach(target) };
    for child in core::mem::take(&mut node(target).children) {
        node(child).parent = ptr::null_mut();
        unsafe { mark_dirty(child) };
    }
    drop(unsafe { Box::from_raw(target) });
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetScale(target: NLNodeRef, pixels_per_point: f32) {
    let changed = node(target);
    if changed.scale == pixels_per_point {
        return;
    }
    changed.scale = pixels_per_point;
    unsafe { mark_dirty(target) };
}

/// # Safety
/// `target` must be a live node, and `callback` must accept `context` while the node lives.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetMeasureCallback(target: NLNodeRef, context: *mut c_void, callback: MeasureCallback) {
    let measured = node(target);
    measured.measure_context = context;
    measured.measure = callback;
    unsafe { mark_dirty(target) };
}

/// # Safety
/// `target` must be a live node, and `callback` must accept `context` while the node lives.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetFrameCallback(target: NLNodeRef, context: *mut c_void, callback: FrameCallback) {
    let framed = node(target);
    if framed.frame_context == context && same_callback(framed.on_frame, callback) {
        return;
    }
    framed.frame_context = context;
    framed.on_frame = callback;
    framed.applied = NLFrame::unapplied();
    if callback.is_some() {
        unsafe { mark_pending(target) };
    }
}

// The same function can have two addresses, so this may miss and give the view its frame again.
fn same_callback(current: FrameCallback, next: FrameCallback) -> bool {
    match (current, next) {
        (Some(current), Some(next)) => core::ptr::fn_addr_eq(current, next),
        (None, None) => true,
        _ => false,
    }
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLMarkDirty(target: NLNodeRef) {
    unsafe { mark_dirty(target) };
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLIsDirty(target: NLNodeRef) -> bool {
    node(target).dirty
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLGetInsets(target: NLNodeRef) -> NLInsets {
    node(target).insets
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLGetFrame(target: NLNodeRef) -> NLFrame {
    node(target).frame
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLParent(target: NLNodeRef) -> NLNodeRef {
    node(target).parent
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLFirstChild(target: NLNodeRef) -> NLNodeRef {
    node(target).children.first().copied().unwrap_or(ptr::null_mut())
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLNextSibling(target: NLNodeRef) -> NLNodeRef {
    let parent = node(target).parent;
    if parent.is_null() {
        return ptr::null_mut();
    }
    let siblings = &node(parent).children;
    let Some(index) = index_of(node(parent), target) else {
        return ptr::null_mut();
    };
    siblings.get(index + 1).copied().unwrap_or(ptr::null_mut())
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLChildCount(target: NLNodeRef) -> usize {
    node(target).children.len()
}

/// # Safety
/// `parent` and `child` must be live nodes, and `child` must not be an ancestor of `parent`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLAppendChild(parent: NLNodeRef, child: NLNodeRef) {
    if node(parent).children.last() == Some(&child) {
        return;
    }
    unsafe { detach(child) };
    node(parent).children.push(child);
    node(child).parent = parent;
    unsafe { mark_dirty(parent) };
}

/// # Safety
/// `parent` and `child` must be live nodes, `child` must not be an ancestor of `parent`, and
/// `before` must be a live node or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLInsertBefore(parent: NLNodeRef, child: NLNodeRef, before: NLNodeRef) {
    let belongs = !before.is_null() && node(before).parent == parent;
    #[cfg(feature = "nitro-debug")]
    assert!(belongs, "The reference node must belong to this parent");
    if !belongs || child == before {
        return;
    }
    if node(child).parent == parent && unsafe { NLNextSibling(child) } == before {
        return;
    }
    unsafe { detach(child) };
    let Some(index) = index_of(node(parent), before) else {
        return;
    };
    node(parent).children.insert(index, child);
    node(child).parent = parent;
    unsafe { mark_dirty(parent) };
}

/// # Safety
/// `parent` and `child` must be live nodes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLRemoveChild(parent: NLNodeRef, child: NLNodeRef) {
    if node(child).parent != parent {
        return;
    }
    unsafe { detach(child) };
}

/// # Safety
/// `root` and every node under it must be live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSolve(root: NLNodeRef, width: f32, height: f32) {
    unsafe { frames::solve(root, width, height) };
}

/// # Safety
/// `root` and every node under it must be live, and each frame callback must accept its context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLApplyLayout(root: NLNodeRef) {
    unsafe { frames::apply(root) };
}

macro_rules! setters {
    ($($name:ident => $set:ident ($($arg:ident: $ty:ty),*);)*) => {$(
        /// # Safety
        /// `target` must be a live node.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(target: NLNodeRef, $($arg: $ty),*) {
            style::$set(node(target), $($arg),*);
        }
    )*};
}

setters! {
    NLSetWidth => set_width(value: f32, unit: NLLengthUnit);
    NLSetHeight => set_height(value: f32, unit: NLLengthUnit);
    NLSetAspectRatio => set_aspect_ratio(ratio: f32);
    NLSetMinWidth => set_min_width(value: f32, unit: NLLengthUnit);
    NLSetMaxWidth => set_max_width(value: f32, unit: NLLengthUnit);
    NLSetMinHeight => set_min_height(value: f32, unit: NLLengthUnit);
    NLSetMaxHeight => set_max_height(value: f32, unit: NLLengthUnit);
    NLSetFlexGrow => set_flex_grow(value: f32);
    NLSetFlexShrink => set_flex_shrink(value: f32);
    NLSetFlexBasis => set_flex_basis(points: f32);
    NLSetFlexDirection => set_flex_direction(direction: NLFlexDirection);
    NLSetFlexWrap => set_flex_wrap(wrap: NLFlexWrap);
    NLSetRowGap => set_row_gap(value: f32, unit: NLLengthUnit);
    NLSetColumnGap => set_column_gap(value: f32, unit: NLLengthUnit);
    NLSetJustifyContent => set_justify_content(justification: NLJustification);
    NLSetAlignItems => set_align_items(alignment: NLAlignment);
    NLSetAlignSelf => set_align_self(alignment: NLAlignment);
    NLSetPositionType => set_position_type(position: NLPositionType);
    NLSetHidden => set_hidden(hidden: bool);
    NLSetOverflow => set_overflow(overflow: NLOverflow);
    NLSetInset => set_inset(edge: NLEdge, value: f32, unit: NLLengthUnit);
    NLSetMargin => set_margin(edge: NLEdge, value: f32, unit: NLLengthUnit);
    NLSetPadding => set_padding(edge: NLEdge, value: f32, unit: NLLengthUnit);
    NLSetBorder => set_border(edge: NLEdge, points: f32);
}
