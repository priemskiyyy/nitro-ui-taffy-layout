//! The C functions of nitro-ui-layout's `Layout.h`, which NitroUI's renderer calls.
//!
//! `NLNodeFromHandle` and `NLNullNode` come from nitro-ui-layout's common library, and the rest are
//! here. A node is created by its view, which passes it back until it destroys it, so these trust the
//! pointers they're given, as the Yoga and Starlight providers do. NitroUI's enums arrive as C
//! integers and are read into Rust enums here, once: a value the header doesn't define changes nothing.
//! A change made while a solve or apply runs waits for it to end (see `later.rs`).

#![allow(non_snake_case)]

use core::ffi::{c_int, c_void};

use crate::later::{later, pass};
use crate::node::{self, Node};
use crate::{frames, style};

pub type NLNodeRef = *mut Node;

macro_rules! c_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$variant_doc:meta])* $variant:ident = $value:literal => $raw:ident),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($(#[$variant_doc])* $variant = $value),*
        }

        impl $name {
            /// The value NitroUI's header gives this number, if it gives it one.
            #[must_use]
            pub fn from_raw(raw: c_int) -> Option<Self> {
                match raw {
                    $($value => Some(Self::$variant),)*
                    _ => None,
                }
            }
        }

        $(pub const $raw: c_int = $name::$variant as c_int;)*
    };
}

c_enum! {
    /// How a measurement is constrained in one axis.
    ConstraintMode {
        Undefined = 0 => NL_MEASURE_UNDEFINED,
        Exactly = 1 => NL_MEASURE_EXACTLY,
        AtMost = 2 => NL_MEASURE_AT_MOST,
    }
}

c_enum! {
    /// Points, or a percentage out of 100.
    LengthUnit {
        Point = 0 => NL_POINT,
        Percent = 1 => NL_PERCENT,
    }
}

c_enum! {
    Edge {
        Left = 0 => NL_LEFT,
        Right = 1 => NL_RIGHT,
        Top = 2 => NL_TOP,
        Bottom = 3 => NL_BOTTOM,
    }
}

c_enum! {
    FlexDirection {
        Column = 0 => NL_COLUMN,
        Row = 1 => NL_ROW,
        RowReverse = 2 => NL_ROW_REVERSE,
        ColumnReverse = 3 => NL_COLUMN_REVERSE,
    }
}

c_enum! {
    FlexWrap {
        NoWrap = 0 => NL_NO_WRAP,
        Wrap = 1 => NL_WRAP,
        WrapReverse = 2 => NL_WRAP_REVERSE,
    }
}

c_enum! {
    Alignment {
        Auto = 0 => NL_ALIGN_AUTO,
        Stretch = 1 => NL_ALIGN_STRETCH,
        Start = 2 => NL_ALIGN_START,
        End = 3 => NL_ALIGN_END,
        Center = 4 => NL_ALIGN_CENTER,
        Baseline = 5 => NL_ALIGN_BASELINE,
    }
}

c_enum! {
    Justification {
        Start = 0 => NL_JUSTIFY_START,
        Center = 1 => NL_JUSTIFY_CENTER,
        End = 2 => NL_JUSTIFY_END,
        SpaceBetween = 3 => NL_JUSTIFY_SPACE_BETWEEN,
        SpaceAround = 4 => NL_JUSTIFY_SPACE_AROUND,
        SpaceEvenly = 5 => NL_JUSTIFY_SPACE_EVENLY,
    }
}

c_enum! {
    PositionType {
        Absolute = 0 => NL_ABSOLUTE,
        Relative = 1 => NL_RELATIVE,
        Static = 2 => NL_STATIC,
    }
}

c_enum! {
    Overflow {
        Visible = 0 => NL_OVERFLOW_VISIBLE,
        Hidden = 1 => NL_OVERFLOW_HIDDEN,
        Scroll = 2 => NL_OVERFLOW_SCROLL,
    }
}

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

/// How a view measures its content: its context, then the width and height it may take, each with how
/// it's constrained.
pub type Measure = unsafe extern "C" fn(*mut c_void, f32, c_int, f32, c_int) -> NLSize;
/// How a view is given its frame: its context, then x, y, width and height.
pub type ShowFrame = unsafe extern "C" fn(*mut c_void, f32, f32, f32, f32);
pub type MeasureCallback = Option<Measure>;
pub type FrameCallback = Option<ShowFrame>;

/// A node to read. Nothing changes a node while a reader holds it: changes made from callbacks wait.
fn read<'a>(node: NLNodeRef) -> &'a Node {
    unsafe { &*node }
}

#[unsafe(no_mangle)]
pub extern "C" fn NLCreate(pixels_per_point: f32) -> NLNodeRef {
    Box::into_raw(Box::new(Node::new(pixels_per_point)))
}

/// # Safety
/// `target` must be a live node. Its children stay alive: their own views destroy them.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLDestroy(target: NLNodeRef) {
    later(move || unsafe { node::destroy(target) });
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetScale(target: NLNodeRef, pixels_per_point: f32) {
    later(move || unsafe { node::set_scale(target, pixels_per_point) });
}

/// # Safety
/// `target` must be a live node, and `callback` must accept `context` while the node lives.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetMeasureCallback(target: NLNodeRef, context: *mut c_void, callback: MeasureCallback) {
    later(move || unsafe { node::set_measure(target, context, callback) });
}

/// # Safety
/// `target` must be a live node, and `callback` must accept `context` while the node lives.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSetFrameCallback(target: NLNodeRef, context: *mut c_void, callback: FrameCallback) {
    later(move || unsafe { node::set_on_frame(target, context, callback) });
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLMarkDirty(target: NLNodeRef) {
    later(move || unsafe { node::mark_dirty(target) });
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLIsDirty(target: NLNodeRef) -> bool {
    read(target).dirty
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLGetInsets(target: NLNodeRef) -> NLInsets {
    read(target).insets
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLGetFrame(target: NLNodeRef) -> NLFrame {
    read(target).frame
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLParent(target: NLNodeRef) -> NLNodeRef {
    read(target).parent
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLFirstChild(target: NLNodeRef) -> NLNodeRef {
    read(target).children.first().copied().unwrap_or(core::ptr::null_mut())
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLNextSibling(target: NLNodeRef) -> NLNodeRef {
    unsafe { node::next_sibling(target) }
}

/// # Safety
/// `target` must be a live node.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLChildCount(target: NLNodeRef) -> usize {
    read(target).children.len()
}

/// # Safety
/// `parent` and `child` must be live nodes, and `child` must not be `parent` or one of its ancestors.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLAppendChild(parent: NLNodeRef, child: NLNodeRef) {
    later(move || unsafe { node::append(parent, child) });
}

/// # Safety
/// `parent` and `child` must be live nodes, `child` must not be `parent` or one of its ancestors, and
/// `before` must be a live node or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLInsertBefore(parent: NLNodeRef, child: NLNodeRef, before: NLNodeRef) {
    later(move || unsafe { node::insert_before(parent, child, before) });
}

/// # Safety
/// `parent` and `child` must be live nodes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLRemoveChild(parent: NLNodeRef, child: NLNodeRef) {
    later(move || unsafe { node::remove(parent, child) });
}

/// # Safety
/// `root` and every node under it must be live, and each measure callback must accept its context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLSolve(root: NLNodeRef, width: f32, height: f32) {
    pass(|| unsafe { frames::solve(root, width, height) });
}

/// # Safety
/// `root` and every node under it must be live, and each frame callback must accept its context.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn NLApplyLayout(root: NLNodeRef) {
    pass(|| unsafe { frames::apply(root) });
}

// A style setter: reads its enums, and changes the node now or once the running pass ends.
macro_rules! setters {
    ($($name:ident($($arg:ident: $raw:ty => $kind:ty),*) => $set:ident;)*) => {$(
        /// # Safety
        /// `target` must be a live node.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(target: NLNodeRef, $($arg: $raw),*) {
            $(let Some($arg) = <$kind>::read($arg) else { return };)*
            later(move || unsafe { style::$set(target, $($arg),*) });
        }
    )*};
}

/// A setter's argument as the setter takes it.
trait Read<Raw>: Sized {
    fn read(raw: Raw) -> Option<Self>;
}

impl Read<f32> for f32 {
    fn read(raw: f32) -> Option<f32> {
        Some(raw)
    }
}

impl Read<bool> for bool {
    fn read(raw: bool) -> Option<bool> {
        Some(raw)
    }
}

macro_rules! read_enums {
    ($($kind:ident),*) => {$(
        impl Read<c_int> for $kind {
            fn read(raw: c_int) -> Option<$kind> {
                $kind::from_raw(raw)
            }
        }
    )*};
}

read_enums!(
    LengthUnit,
    Edge,
    FlexDirection,
    FlexWrap,
    Alignment,
    Justification,
    PositionType,
    Overflow
);

setters! {
    NLSetWidth(value: f32 => f32, unit: c_int => LengthUnit) => set_width;
    NLSetHeight(value: f32 => f32, unit: c_int => LengthUnit) => set_height;
    NLSetAspectRatio(ratio: f32 => f32) => set_aspect_ratio;
    NLSetMinWidth(value: f32 => f32, unit: c_int => LengthUnit) => set_min_width;
    NLSetMaxWidth(value: f32 => f32, unit: c_int => LengthUnit) => set_max_width;
    NLSetMinHeight(value: f32 => f32, unit: c_int => LengthUnit) => set_min_height;
    NLSetMaxHeight(value: f32 => f32, unit: c_int => LengthUnit) => set_max_height;
    NLSetFlexGrow(value: f32 => f32) => set_flex_grow;
    NLSetFlexShrink(value: f32 => f32) => set_flex_shrink;
    NLSetFlexBasis(points: f32 => f32) => set_flex_basis;
    NLSetFlexDirection(direction: c_int => FlexDirection) => set_flex_direction;
    NLSetFlexWrap(wrap: c_int => FlexWrap) => set_flex_wrap;
    NLSetRowGap(value: f32 => f32, unit: c_int => LengthUnit) => set_row_gap;
    NLSetColumnGap(value: f32 => f32, unit: c_int => LengthUnit) => set_column_gap;
    NLSetJustifyContent(justification: c_int => Justification) => set_justify_content;
    NLSetAlignItems(alignment: c_int => Alignment) => set_align_items;
    NLSetAlignSelf(alignment: c_int => Alignment) => set_align_self;
    NLSetPositionType(position: c_int => PositionType) => set_position_type;
    NLSetHidden(hidden: bool => bool) => set_hidden;
    NLSetOverflow(overflow: c_int => Overflow) => set_overflow;
    NLSetInset(edge: c_int => Edge, value: f32 => f32, unit: c_int => LengthUnit) => set_inset;
    NLSetMargin(edge: c_int => Edge, value: f32 => f32, unit: c_int => LengthUnit) => set_margin;
    NLSetPadding(edge: c_int => Edge, value: f32 => f32, unit: c_int => LengthUnit) => set_padding;
    NLSetBorder(edge: c_int => Edge, points: f32 => f32) => set_border;
}
