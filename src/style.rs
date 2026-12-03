use taffy::{
    AlignContent, AlignItems, Dimension, Display, FlexDirection, FlexWrap, JustifyContent, LengthPercentage,
    LengthPercentageAuto, Overflow, Point, Position, Rect, Size, Style,
};

use crate::abi::{
    NL_ABSOLUTE, NL_ALIGN_BASELINE, NL_ALIGN_CENTER, NL_ALIGN_END, NL_ALIGN_START, NL_ALIGN_STRETCH, NL_BOTTOM,
    NL_COLUMN_REVERSE, NL_JUSTIFY_CENTER, NL_JUSTIFY_END, NL_JUSTIFY_SPACE_AROUND, NL_JUSTIFY_SPACE_BETWEEN,
    NL_JUSTIFY_SPACE_EVENLY, NL_LEFT, NL_OVERFLOW_HIDDEN, NL_OVERFLOW_SCROLL, NL_PERCENT, NL_POINT, NL_RIGHT, NL_ROW,
    NL_ROW_REVERSE, NL_STATIC, NL_TOP, NL_WRAP, NL_WRAP_REVERSE, NLAlignment, NLEdge, NLFlexDirection, NLFlexWrap,
    NLJustification, NLLengthUnit, NLOverflow, NLPositionType,
};
use crate::node::{Node, mark_dirty};

/// The style a new node starts with: React Native's, which Yoga and Starlight start from too.
///
/// Taffy starts from CSS's instead, so a node here starts as a column that doesn't shrink, whose lines
/// pack at the start, that is a containing block for absolute children, and that has no automatic
/// minimum size: Yoga has none, and a flex item would otherwise refuse to shrink below its content.
pub fn initial_style() -> Style {
    Style {
        display: Display::Flex,
        position: Position::Relative,
        flex_direction: FlexDirection::Column,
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

/// Sets one field of a node's style, and marks the node dirty if it changed.
fn update<T: PartialEq>(node: &mut Node, field: impl FnOnce(&mut Style) -> &mut T, value: T) {
    let slot = field(&mut node.style);
    if *slot == value {
        return;
    }
    *slot = value;
    unsafe { mark_dirty(node) };
}

// NitroUI's percentages are out of 100; Taffy's are fractions.
fn percent(value: f32) -> f32 {
    value / 100.0
}

/// A size: NaN is auto.
pub fn dimension(value: f32, unit: NLLengthUnit) -> Dimension {
    if value.is_nan() {
        return Dimension::auto();
    }
    if unit == NL_PERCENT {
        return Dimension::percent(percent(value));
    }
    Dimension::length(value)
}

/// An inset or margin: NaN is auto.
pub fn length_or_auto(value: f32, unit: NLLengthUnit) -> LengthPercentageAuto {
    if value.is_nan() {
        return LengthPercentageAuto::auto();
    }
    if unit == NL_PERCENT {
        return LengthPercentageAuto::percent(percent(value));
    }
    LengthPercentageAuto::length(value)
}

/// Padding, a border or a gap: anything but a finite, positive length is none.
pub fn length(value: f32, unit: NLLengthUnit) -> LengthPercentage {
    if !(value.is_finite() && value > 0.0) {
        return LengthPercentage::length(0.0);
    }
    if unit == NL_PERCENT {
        return LengthPercentage::percent(percent(value));
    }
    LengthPercentage::length(value)
}

/// A minimum: NaN clears it, which here means none at all.
fn minimum(value: f32, unit: NLLengthUnit) -> LengthPercentageAuto {
    if value.is_nan() {
        return LengthPercentageAuto::length(0.0);
    }
    length_or_auto(value, unit)
}

fn factor(value: f32) -> f32 {
    if value.is_finite() { value } else { 0.0 }
}

fn edge<T>(rect: &mut Rect<T>, edge: NLEdge) -> Option<&mut T> {
    match edge {
        NL_LEFT => Some(&mut rect.left),
        NL_RIGHT => Some(&mut rect.right),
        NL_TOP => Some(&mut rect.top),
        NL_BOTTOM => Some(&mut rect.bottom),
        _ => None,
    }
}

fn set_edge<T: PartialEq + Copy>(node: &mut Node, field: impl Fn(&mut Style) -> &mut Rect<T>, side: NLEdge, value: T) {
    let Some(&mut current) = edge(field(&mut node.style), side) else {
        return;
    };
    if current == value {
        return;
    }
    if let Some(slot) = edge(field(&mut node.style), side) {
        *slot = value;
    }
    unsafe { mark_dirty(node) };
}

fn alignment(value: NLAlignment) -> Option<AlignItems> {
    match value {
        NL_ALIGN_STRETCH => Some(AlignItems::STRETCH),
        NL_ALIGN_START => Some(AlignItems::FLEX_START),
        NL_ALIGN_END => Some(AlignItems::FLEX_END),
        NL_ALIGN_CENTER => Some(AlignItems::CENTER),
        NL_ALIGN_BASELINE => Some(AlignItems::BASELINE),
        _ => None,
    }
}

pub fn set_width(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.size.width, dimension(value, unit));
}

pub fn set_height(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.size.height, dimension(value, unit));
}

pub fn set_aspect_ratio(node: &mut Node, ratio: f32) {
    let ratio = (ratio.is_finite() && ratio > 0.0).then_some(ratio);
    update(node, |style| &mut style.aspect_ratio, ratio);
}

pub fn set_min_width(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.min_size.width, minimum(value, unit));
}

pub fn set_max_width(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.max_size.width, length_or_auto(value, unit));
}

pub fn set_min_height(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.min_size.height, minimum(value, unit));
}

pub fn set_max_height(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.max_size.height, length_or_auto(value, unit));
}

pub fn set_flex_grow(node: &mut Node, value: f32) {
    update(node, |style| &mut style.flex_grow, factor(value));
}

pub fn set_flex_shrink(node: &mut Node, value: f32) {
    update(node, |style| &mut style.flex_shrink, factor(value));
}

pub fn set_flex_basis(node: &mut Node, points: f32) {
    update(node, |style| &mut style.flex_basis, dimension(points, NL_POINT));
}

pub fn set_flex_direction(node: &mut Node, direction: NLFlexDirection) {
    let direction = match direction {
        NL_ROW => FlexDirection::Row,
        NL_ROW_REVERSE => FlexDirection::RowReverse,
        NL_COLUMN_REVERSE => FlexDirection::ColumnReverse,
        _ => FlexDirection::Column,
    };
    update(node, |style| &mut style.flex_direction, direction);
}

pub fn set_flex_wrap(node: &mut Node, wrap: NLFlexWrap) {
    let wrap = match wrap {
        NL_WRAP => FlexWrap::Wrap,
        NL_WRAP_REVERSE => FlexWrap::WrapReverse,
        _ => FlexWrap::NoWrap,
    };
    update(node, |style| &mut style.flex_wrap, wrap);
}

pub fn set_row_gap(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.gap.height, length(value, unit));
}

pub fn set_column_gap(node: &mut Node, value: f32, unit: NLLengthUnit) {
    update(node, |style| &mut style.gap.width, length(value, unit));
}

pub fn set_justify_content(node: &mut Node, justification: NLJustification) {
    let justification = match justification {
        NL_JUSTIFY_CENTER => JustifyContent::CENTER,
        NL_JUSTIFY_END => JustifyContent::FLEX_END,
        NL_JUSTIFY_SPACE_BETWEEN => JustifyContent::SPACE_BETWEEN,
        NL_JUSTIFY_SPACE_AROUND => JustifyContent::SPACE_AROUND,
        NL_JUSTIFY_SPACE_EVENLY => JustifyContent::SPACE_EVENLY,
        _ => JustifyContent::FLEX_START,
    };
    update(node, |style| &mut style.justify_content, justification);
}

pub fn set_align_items(node: &mut Node, value: NLAlignment) {
    // Auto isn't an alignment for items: like Yoga, they stretch.
    let alignment = alignment(value).unwrap_or(AlignItems::STRETCH);
    update(node, |style| &mut style.align_items, alignment);
}

pub fn set_align_self(node: &mut Node, value: NLAlignment) {
    update(node, |style| &mut style.align_self, alignment(value));
}

pub fn set_position_type(node: &mut Node, value: NLPositionType) {
    let position = match value {
        NL_ABSOLUTE => Position::Absolute,
        NL_STATIC => Position::Static,
        _ => Position::Relative,
    };
    update(node, |style| &mut style.position, position);
}

pub fn set_hidden(node: &mut Node, hidden: bool) {
    let display = if hidden { Display::None } else { Display::Flex };
    update(node, |style| &mut style.display, display);
}

pub fn set_overflow(node: &mut Node, value: NLOverflow) {
    let overflow = match value {
        NL_OVERFLOW_HIDDEN => Overflow::Hidden,
        NL_OVERFLOW_SCROLL => Overflow::Scroll,
        _ => Overflow::Visible,
    };
    update(
        node,
        |style| &mut style.overflow,
        Point {
            x: overflow,
            y: overflow,
        },
    );
}

pub fn set_inset(node: &mut Node, side: NLEdge, value: f32, unit: NLLengthUnit) {
    set_edge(node, |style| &mut style.inset, side, length_or_auto(value, unit));
}

pub fn set_margin(node: &mut Node, side: NLEdge, value: f32, unit: NLLengthUnit) {
    set_edge(node, |style| &mut style.margin, side, length_or_auto(value, unit));
}

pub fn set_padding(node: &mut Node, side: NLEdge, value: f32, unit: NLLengthUnit) {
    set_edge(node, |style| &mut style.padding, side, length(value, unit));
}

pub fn set_border(node: &mut Node, side: NLEdge, points: f32) {
    set_edge(node, |style| &mut style.border, side, length(points, NL_POINT));
}
