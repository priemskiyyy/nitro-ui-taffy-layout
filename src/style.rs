//! NitroUI's styles as Taffy styles.

use taffy::{
    AlignContent, AlignItems, Dimension, Display, FlexDirection as TaffyDirection, FlexWrap as TaffyWrap,
    JustifyContent, LengthPercentage, LengthPercentageAuto, Overflow as TaffyOverflow, Point, Position, Rect, Size,
    Style,
};

use crate::abi::{Alignment, Edge, FlexDirection, FlexWrap, Justification, LengthUnit, Overflow, PositionType};
use crate::node::{Node, count_static, mark_dirty};

/// The style a new node starts with: React Native's, which Yoga and Starlight start from too.
///
/// Taffy starts from CSS's instead, so a node here starts as a column that doesn't shrink, whose lines
/// pack at the start, that is a containing block for absolute children, and that has no automatic
/// minimum size: Yoga has none, and a flex item would otherwise refuse to shrink below its content.
#[must_use]
pub fn initial_style() -> Style {
    Style {
        display: Display::Flex,
        position: Position::Relative,
        flex_direction: TaffyDirection::Column,
        flex_shrink: 0.0,
        align_content: AlignContent::FLEX_START,
        min_size: NO_MINIMUM,
        ..Style::DEFAULT
    }
}

const NO_MINIMUM: Size<LengthPercentageAuto> = Size {
    width: LengthPercentageAuto::length(0.0),
    height: LengthPercentageAuto::length(0.0),
};

/// Sets one field of a node's style, and marks the node dirty if that changed it.
///
/// # Safety
/// `node` must be live, and no solve or apply may be running.
unsafe fn update<T: PartialEq>(node: *mut Node, field: impl FnOnce(&mut Style) -> &mut T, value: T) {
    let slot = field(unsafe { &mut (*node).style });
    if *slot == value {
        return;
    }
    *slot = value;
    unsafe { mark_dirty(node) };
}

// NitroUI's percentages are out of 100; Taffy's are fractions.
fn fraction(percent: f32) -> f32 {
    percent / 100.0
}

/// A size: NaN is auto.
fn dimension(value: f32, unit: LengthUnit) -> Dimension {
    if value.is_nan() {
        return Dimension::auto();
    }
    match unit {
        LengthUnit::Point => Dimension::length(value),
        LengthUnit::Percent => Dimension::percent(fraction(value)),
    }
}

/// An inset, margin or maximum: NaN is auto.
fn length_or_auto(value: f32, unit: LengthUnit) -> LengthPercentageAuto {
    if value.is_nan() {
        return LengthPercentageAuto::auto();
    }
    match unit {
        LengthUnit::Point => LengthPercentageAuto::length(value),
        LengthUnit::Percent => LengthPercentageAuto::percent(fraction(value)),
    }
}

/// Padding, a border or a gap: anything but a finite, positive length is none.
fn length(value: f32, unit: LengthUnit) -> LengthPercentage {
    if !value.is_finite() || value <= 0.0 {
        return LengthPercentage::length(0.0);
    }
    match unit {
        LengthUnit::Point => LengthPercentage::length(value),
        LengthUnit::Percent => LengthPercentage::percent(fraction(value)),
    }
}

/// A minimum: NaN clears it, which here means none at all.
fn minimum(value: f32, unit: LengthUnit) -> LengthPercentageAuto {
    if value.is_nan() {
        return LengthPercentageAuto::length(0.0);
    }
    length_or_auto(value, unit)
}

/// A grow or shrink factor: anything not finite is none.
fn factor(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    value
}

fn side<T>(rect: &mut Rect<T>, edge: Edge) -> &mut T {
    match edge {
        Edge::Left => &mut rect.left,
        Edge::Right => &mut rect.right,
        Edge::Top => &mut rect.top,
        Edge::Bottom => &mut rect.bottom,
    }
}

/// An item's own alignment. Yoga keeps auto, which then doesn't stretch an item, so it aligns it at
/// the start.
fn alignment(value: Alignment) -> AlignItems {
    match value {
        Alignment::Auto | Alignment::Start => AlignItems::FLEX_START,
        Alignment::Stretch => AlignItems::STRETCH,
        Alignment::End => AlignItems::FLEX_END,
        Alignment::Center => AlignItems::CENTER,
        Alignment::Baseline => AlignItems::BASELINE,
    }
}

/// # Safety
/// `node` must be live, and no solve or apply may be running. The same holds for every setter here.
pub unsafe fn set_width(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.size.width, dimension(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_height(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.size.height, dimension(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_aspect_ratio(node: *mut Node, ratio: f32) {
    let ratio = (ratio.is_finite() && ratio > 0.0).then_some(ratio);
    unsafe { update(node, |style| &mut style.aspect_ratio, ratio) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_min_width(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.min_size.width, minimum(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_max_width(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.max_size.width, length_or_auto(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_min_height(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.min_size.height, minimum(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_max_height(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.max_size.height, length_or_auto(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_flex_grow(node: *mut Node, value: f32) {
    unsafe { update(node, |style| &mut style.flex_grow, factor(value)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_flex_shrink(node: *mut Node, value: f32) {
    unsafe { update(node, |style| &mut style.flex_shrink, factor(value)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_flex_basis(node: *mut Node, points: f32) {
    unsafe {
        update(
            node,
            |style| &mut style.flex_basis,
            dimension(points, LengthUnit::Point),
        );
    };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_flex_direction(node: *mut Node, direction: FlexDirection) {
    let direction = match direction {
        FlexDirection::Column => TaffyDirection::Column,
        FlexDirection::Row => TaffyDirection::Row,
        FlexDirection::RowReverse => TaffyDirection::RowReverse,
        FlexDirection::ColumnReverse => TaffyDirection::ColumnReverse,
    };
    unsafe { update(node, |style| &mut style.flex_direction, direction) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_flex_wrap(node: *mut Node, wrap: FlexWrap) {
    let wrap = match wrap {
        FlexWrap::NoWrap => TaffyWrap::NoWrap,
        FlexWrap::Wrap => TaffyWrap::Wrap,
        FlexWrap::WrapReverse => TaffyWrap::WrapReverse,
    };
    unsafe { update(node, |style| &mut style.flex_wrap, wrap) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_row_gap(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.gap.height, length(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_column_gap(node: *mut Node, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| &mut style.gap.width, length(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_justify_content(node: *mut Node, justification: Justification) {
    let justification = match justification {
        Justification::Start => JustifyContent::FLEX_START,
        Justification::Center => JustifyContent::CENTER,
        Justification::End => JustifyContent::FLEX_END,
        Justification::SpaceBetween => JustifyContent::SPACE_BETWEEN,
        Justification::SpaceAround => JustifyContent::SPACE_AROUND,
        Justification::SpaceEvenly => JustifyContent::SPACE_EVENLY,
    };
    unsafe { update(node, |style| &mut style.justify_content, justification) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_align_items(node: *mut Node, value: Alignment) {
    unsafe { update(node, |style| &mut style.align_items, alignment(value)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_align_self(node: *mut Node, value: Alignment) {
    // An item's own auto alignment defers to its container's.
    let own = match value {
        Alignment::Auto => None,
        Alignment::Stretch | Alignment::Start | Alignment::End | Alignment::Center | Alignment::Baseline => {
            Some(alignment(value))
        }
    };
    unsafe { update(node, |style| &mut style.align_self, own) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_position_type(node: *mut Node, value: PositionType) {
    let position = match value {
        PositionType::Absolute => Position::Absolute,
        PositionType::Relative => Position::Relative,
        PositionType::Static => Position::Static,
    };
    count_static(unsafe { (*node).style.position }, position);
    unsafe { update(node, |style| &mut style.position, position) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_hidden(node: *mut Node, hidden: bool) {
    let display = if hidden { Display::None } else { Display::Flex };
    unsafe { update(node, |style| &mut style.display, display) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_overflow(node: *mut Node, value: Overflow) {
    let overflow = match value {
        Overflow::Visible => TaffyOverflow::Visible,
        Overflow::Hidden => TaffyOverflow::Hidden,
        Overflow::Scroll => TaffyOverflow::Scroll,
    };
    unsafe {
        update(
            node,
            |style| &mut style.overflow,
            Point {
                x: overflow,
                y: overflow,
            },
        );
    };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_inset(node: *mut Node, edge: Edge, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| side(&mut style.inset, edge), length_or_auto(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_margin(node: *mut Node, edge: Edge, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| side(&mut style.margin, edge), length_or_auto(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_padding(node: *mut Node, edge: Edge, value: f32, unit: LengthUnit) {
    unsafe { update(node, |style| side(&mut style.padding, edge), length(value, unit)) };
}

/// # Safety
/// See `set_width`.
pub unsafe fn set_border(node: *mut Node, edge: Edge, points: f32) {
    unsafe {
        update(
            node,
            |style| side(&mut style.border, edge),
            length(points, LengthUnit::Point),
        );
    };
}
