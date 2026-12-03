//! Taffy's view of NitroUI's nodes. A node's id is its address, so Taffy walks the views' own nodes
//! with no second tree to keep in step.
//!
//! Everything here runs inside a solve, while Taffy holds the styles of the nodes it's laying out.
//! Nodes are reached through raw pointers one field at a time, and nothing is held while a view's
//! measure callback runs: the view may read its node then.

use taffy::{
    AlignItems, AlignSelf, AvailableSpace, CacheTree, Dimension, Display, FlexDirection, Layout, LayoutContainingBlock,
    LayoutFlexboxContainer, LayoutInput, LayoutOutput, LayoutPartialTree, MaybeMath, MaybeResolve, NodeId, Overflow,
    Position, ResolveOrZero, RunMode, Size, SizingMode, Style, TraversePartialTree, TraverseTree,
    compute_cached_layout, compute_flexbox_layout, compute_hidden_layout, compute_leaf_layout, compute_oof_layout,
};

use crate::abi::{ConstraintMode, Measure, NLInsets, NLSize};
use crate::node::{Axis, Node};

/// The tree under the node a solve lays out.
pub struct Tree {
    pub root: *mut Node,
    /// The alignments of children that aren't stretched while their container is sized, to put back
    /// when it's done: a stack, as containers inside it are sized meanwhile.
    pub unstretched: Vec<(*mut Node, Option<AlignSelf>)>,
}

impl Tree {
    #[must_use]
    pub fn new(root: *mut Node) -> Tree {
        Tree {
            root,
            unstretched: Vec::new(),
        }
    }
}

#[must_use]
pub fn id(node: *mut Node) -> NodeId {
    NodeId::from(node.expose_provenance())
}

// Taffy's ids are integers, so a node's address goes through one and back.
fn address(id: NodeId) -> *mut Node {
    core::ptr::with_exposed_provenance_mut(usize::from(id))
}

// A node's style, children and cache, borrowed for as long as Taffy borrows the tree: while it holds
// one, it can't call a method that changes a node.
fn style(tree: &Tree, id: NodeId) -> &Style {
    let _ = tree;
    unsafe { &(*address(id)).style }
}

fn children(tree: &Tree, id: NodeId) -> &[*mut Node] {
    let _ = tree;
    unsafe { &(*address(id)).children }
}

pub struct ChildIter<'a>(core::slice::Iter<'a, *mut Node>);

impl Iterator for ChildIter<'_> {
    type Item = NodeId;

    fn next(&mut self) -> Option<NodeId> {
        self.0.next().map(|&child| id(child))
    }
}

impl TraversePartialTree for Tree {
    type ChildIter<'a> = ChildIter<'a>;

    fn child_ids(&self, parent: NodeId) -> ChildIter<'_> {
        ChildIter(children(self, parent).iter())
    }

    fn child_count(&self, parent: NodeId) -> usize {
        children(self, parent).len()
    }

    fn get_child_id(&self, parent: NodeId, index: usize) -> NodeId {
        id(children(self, parent)[index])
    }
}

impl TraverseTree for Tree {}

impl LayoutPartialTree for Tree {
    type CoreContainerStyle<'a> = &'a Style;
    type CustomIdent = String;

    fn get_core_container_style(&self, id: NodeId) -> &Style {
        style(self, id)
    }

    // Keeps only what frames are made of: Taffy's layout has more, which nothing here reads. A node
    // whose layout didn't change isn't touched, so snapping can skip it.
    fn set_unrounded_layout(&mut self, id: NodeId, layout: &Layout) {
        let node = address(id);
        let laid_out = unsafe { &mut *node };
        let insets = NLInsets {
            top: layout.padding.top + layout.border.top,
            right: layout.padding.right + layout.border.right,
            bottom: layout.padding.bottom + layout.border.bottom,
            left: layout.padding.left + layout.border.left,
        };
        if laid_out.location == layout.location && laid_out.size == layout.size && laid_out.insets == insets {
            return;
        }
        laid_out.location = layout.location;
        laid_out.size = layout.size;
        laid_out.insets = insets;
        unsafe { touch(node) };
    }

    fn compute_child_layout(&mut self, id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        // An ancestor is hidden, so this node is too, whatever its own display.
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return compute_hidden_layout(self, id);
        }
        let inputs = unsafe { fit_content(self.root, address(id), inputs) };
        compute_cached_layout(self, id, inputs, |tree, id, inputs| {
            let mut output = lay_out(tree, id, inputs);
            // Lay out the absolute boxes this node is the containing block of. Only a full layout
            // pass places them, so a cached result already includes them.
            if inputs.run_mode == RunMode::PerformLayout {
                compute_oof_layout(tree, id, &mut output);
            }
            output
        })
    }
}

/// Runs the layout algorithm a node calls for.
fn lay_out(tree: &mut Tree, id: NodeId, inputs: LayoutInput) -> LayoutOutput {
    if style(tree, id).display == Display::None {
        return compute_hidden_layout(tree, id);
    }
    let node = address(id);
    if children(tree, id).is_empty() {
        let owner = unsafe { owner_size(tree.root, node, inputs) };
        return unsafe { measure(node, inputs, owner) };
    }
    // Taffy lays out this node's children only from here, so they find its room while they need it.
    unsafe { (*node).room = inner_room(style(tree, id), inputs) };
    // Only this node's flexbox reads its children's bases and alignments, and nothing holds a style
    // while they're changed.
    let flexible = unsafe { single_flex_child(node, inputs) }.map(|child| {
        let basis = unsafe { core::mem::replace(&mut (*child).style.flex_basis, Dimension::length(0.0)) };
        (child, basis)
    });
    let stretched_from = tree.unstretched.len();
    unsafe { fit_instead_of_stretching(tree, node, inputs) };
    let output = compute_flexbox_layout(tree, id, inputs);
    for (child, alignment) in tree.unstretched.drain(stretched_from..) {
        unsafe { (*child).style.align_self = alignment };
    }
    if let Some((child, basis)) = flexible {
        unsafe { (*child).style.flex_basis = basis };
    }
    output
}

fn is_row(direction: FlexDirection) -> bool {
    matches!(direction, FlexDirection::Row | FlexDirection::RowReverse)
}

/// A container's sizes along and across its main axis, where they're decided: by its parent, or by
/// its own style.
fn decided(container: &Node, inputs: LayoutInput) -> (Option<f32>, Option<f32>) {
    let styled = container.style.size.maybe_resolve(inputs.parent_size, |_, _| 0.0);
    let decided = inputs.known_dimensions.or(styled);
    if is_row(container.style.flex_direction) {
        return (decided.width, decided.height);
    }
    (decided.height, decided.width)
}

/// While a container is sized from its content and its cross size is still open, Yoga doesn't stretch
/// its children to the room it has: it measures them within it (`computeFlexBasisForChild` stretches
/// a child only when the container's cross size is exact). Taffy stretches them, and so asks a text
/// for its height at a width it won't have, before asking for the width it wants. So while Taffy sizes
/// such a container, its stretched children are aligned to the start instead. Sizing never places an
/// item, and the pass that lays the container out stretches them as before.
///
/// # Safety
/// `node` and its children must be live, and nothing may hold their styles.
unsafe fn fit_instead_of_stretching(tree: &mut Tree, node: *mut Node, inputs: LayoutInput) {
    if inputs.run_mode != RunMode::ComputeSize {
        return;
    }
    let container = unsafe { &*node };
    let (_, cross) = decided(container, inputs);
    if cross.is_some() {
        return;
    }
    for &child in &container.children {
        let own = unsafe { (*child).style.align_self };
        // An item's own alignment, or else its container's. Flexbox's normal alignment stretches.
        let alignment = own.unwrap_or(container.style.align_items);
        if alignment != AlignItems::STRETCH && alignment != AlignItems::NORMAL {
            continue;
        }
        tree.unstretched.push((child, own));
        unsafe { (*child).style.align_self = Some(AlignSelf::FLEX_START) };
    }
}

/// The child Yoga's `computeFlexBasisForChildren` gives a flex basis of zero without measuring it.
///
/// When a container's main size is decided and exactly one of its children can both grow and shrink,
/// that child takes all the space the others leave, whatever its content: so Yoga doesn't ask its
/// content how big it is. Taffy would, and a text inside it would be measured for nothing. The child
/// is picked as Yoga picks it, which looks at every child, hidden and absolute ones too.
///
/// # Safety
/// `node` and its children must be live, and nothing may hold their styles.
unsafe fn single_flex_child(node: *mut Node, inputs: LayoutInput) -> Option<*mut Node> {
    let container = unsafe { &*node };
    let (Some(_), _) = decided(container, inputs) else {
        return None;
    };
    let mut single = None;
    for &child in &container.children {
        let style = unsafe { &(*child).style };
        if single.is_some()
            && style.position != Position::Absolute
            && (style.flex_grow != 0.0 || style.flex_shrink != 0.0)
        {
            // A second flexible child: the space is shared, so each one's content counts.
            return None;
        }
        if single.is_none() && style.flex_grow > 0.0 && style.flex_shrink > 0.0 {
            single = Some(child);
        }
    }
    single
}

/// The content box a container lays its children out in, as Yoga's `availableInnerWidth` and
/// `availableInnerHeight` give it: its size if that's decided, or else the room it has, less its
/// padding and border, and no more than its maximum allows.
fn inner_room(style: &Style, inputs: LayoutInput) -> Size<Option<f32>> {
    let parent_size = inputs.parent_size;
    let insets = (style.padding.resolve_or_zero(parent_size.width, |_, _| 0.0)
        + style.border.resolve_or_zero(parent_size.width, |_, _| 0.0))
    .sum_axes();
    let maximum = style.max_size.maybe_resolve(parent_size, |_, _| 0.0);
    let outer = inputs.known_dimensions.or(inputs.available_space.into_options());
    Size {
        width: outer
            .width
            .maybe_min(maximum.width)
            .map(|width| (width - insets.width).max(0.0)),
        height: outer
            .height
            .maybe_min(maximum.height)
            .map(|height| (height - insets.height).max(0.0)),
    }
}

/// What a node's percentages resolve against, as Yoga resolves them: the room its container lays it
/// out in. Taffy leaves a container's size open while it sizes it from its children, and a percentage
/// of an open size is nothing; in Yoga it's a percentage of the room the container has. The node a
/// solve lays out has no container in it, so it takes Taffy's sizes.
///
/// # Safety
/// `node` and its parent must be live, and its parent laying it out unless `node` is `root`.
unsafe fn owner_size(root: *mut Node, node: *mut Node, inputs: LayoutInput) -> Size<Option<f32>> {
    let parent = unsafe { (*node).parent };
    if node == root || parent.is_null() {
        return inputs.parent_size;
    }
    unsafe { (*parent).room }
}

/// Marks a node, and the ancestors that weren't marked yet, as given a layout in this solve. An
/// absolute box can be laid out by an ancestor further up than its parent, so the mark goes all the
/// way up rather than stopping at the parent.
///
/// # Safety
/// `node` and its ancestors must be live.
unsafe fn touch(node: *mut Node) {
    let mut current = node;
    while !current.is_null() && !unsafe { (*current).touched } {
        unsafe { (*current).touched = true };
        current = unsafe { (*current).parent };
    }
}

impl CacheTree for Tree {
    fn cache_get(&self, id: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        let node = address(id);
        unsafe { (*node).cache.get(&cache_key(&(*node).style, input)) }
    }

    fn cache_store(&mut self, id: NodeId, input: &LayoutInput, output: LayoutOutput) {
        let node = address(id);
        unsafe { (*node).cache.store(&cache_key(&(*node).style, input), output) };
    }

    fn cache_clear(&mut self, id: NodeId) {
        unsafe { (*address(id)).cache.clear() };
    }
}

/// What a node's layout is cached by. Taffy keeps a layout for the size of the node's parent too, but
/// a node whose size is decided lays out the same in a parent of any height, unless its own height is
/// a percentage of it: a list in a scroller keeps its layout while the scroller grows and shrinks,
/// where Taffy would lay out every item of it again. Yoga's cache doesn't look at the parent either.
fn cache_key(style: &Style, input: &LayoutInput) -> LayoutInput {
    let decided = input.run_mode == RunMode::PerformLayout
        && input.known_dimensions.width.is_some()
        && input.known_dimensions.height.is_some();
    let of_parent = |length: Dimension| !length.is_auto() && length.maybe_resolve(None, |_, _| 0.0).is_none();
    let heights = [
        style.size.height,
        style.min_size.height.into(),
        style.max_size.height.into(),
    ];
    if !decided || heights.into_iter().any(of_parent) {
        return *input;
    }
    LayoutInput {
        parent_size: Size {
            height: None,
            ..input.parent_size
        },
        ..*input
    }
}

impl LayoutFlexboxContainer for Tree {
    type FlexboxContainerStyle<'a> = &'a Style;
    type FlexboxItemStyle<'a> = &'a Style;

    fn get_flexbox_container_style(&self, id: NodeId) -> &Style {
        style(self, id)
    }

    fn get_flexbox_child_style(&self, id: NodeId) -> &Style {
        style(self, id)
    }
}

impl LayoutContainingBlock for Tree {
    type OofItemStyle<'a> = &'a Style;

    fn get_oof_item_style(&self, id: NodeId) -> &Style {
        style(self, id)
    }

    // Taffy records the absolute boxes each containing block placed, for walks that visit them
    // through it. Frames here are found from each node's parent instead (see frames.rs), so the
    // lists aren't kept, and nothing can point at a node that has since been destroyed.
    fn clear_hoisted_children(&mut self, _: NodeId) {}

    fn add_hoisted_children(&mut self, _: NodeId, _: &[NodeId]) {}
}

/// Bounds the open sizes Taffy asks a node's content for, as Yoga bounds them.
///
/// To size an item from its content, CSS measures the content with no limit and then clamps the box,
/// so a box whose text wraps keeps the width the text would have unwrapped. Yoga measures the content
/// within the room it has: never more than its own maximum size, and never more than its parent, unless
/// the parent scrolls that way. A chat bubble that wraps its text hugs the lines in Yoga, and Starlight
/// does the same, so here an open size Taffy asks about is given that room.
///
/// Where its parent gives it no room, because the parent scrolls that way or has no size there yet,
/// Yoga measures the content at its full size, and so does this. Taffy would offer the parent's space,
/// which changes as the parent does: a list in a scroller would be measured again, every item of it,
/// each time the scroller's height changed, while Yoga's measurement stays the same and is reused.
///
/// # Safety
/// `node` and its parent must be live, and its parent laying it out unless `node` is `root`.
unsafe fn fit_content(root: *mut Node, node: *mut Node, inputs: LayoutInput) -> LayoutInput {
    if inputs.run_mode != RunMode::ComputeSize || inputs.sizing_mode != SizingMode::ContentSize {
        return inputs;
    }
    let style = unsafe { &(*node).style };
    if style.position.is_out_of_flow() {
        return inputs;
    }
    let owner = unsafe { owner_size(root, node, inputs) };
    let parent = unsafe { (*node).parent.as_ref() }
        .filter(|_| node != root)
        .map(|parent| &parent.style);
    let most = room(style, parent, owner);
    let contained = parent.is_some();
    LayoutInput {
        available_space: Size {
            width: bounded(
                inputs.available_space.width,
                inputs.known_dimensions.width,
                most.width,
                contained,
            ),
            height: bounded(
                inputs.available_space.height,
                inputs.known_dimensions.height,
                most.height,
                contained,
            ),
        },
        ..inputs
    }
}

/// The most room a node can take in each axis, as Yoga's `computeFlexBasisForChild` gives it: no more
/// than its maximum, and no more than its container's room, unless the container scrolls that way. It's
/// a border box, as the space Taffy gives a node leaves out its margins.
fn room(style: &Style, parent: Option<&Style>, owner: Size<Option<f32>>) -> Size<Option<f32>> {
    let maximum = style.max_size.maybe_resolve(owner, |_, _| 0.0);
    let margin = style.margin.resolve_or_zero(owner.width, |_, _| 0.0);
    let scrolls = |overflow: Overflow, along: bool| overflow == Overflow::Scroll && along;
    let row = |style: &Style| is_row(style.flex_direction);
    let parent_room = Size {
        width: parent
            .filter(|parent| !scrolls(parent.overflow.x, row(parent)))
            .and(owner.width)
            .map(|width| (width - margin.left - margin.right).max(0.0)),
        height: parent
            .filter(|parent| !scrolls(parent.overflow.y, !row(parent)))
            .and(owner.height)
            .map(|height| (height - margin.top - margin.bottom).max(0.0)),
    };
    Size {
        width: maximum.width.maybe_min(parent_room.width).or(parent_room.width),
        height: maximum.height.maybe_min(parent_room.height).or(parent_room.height),
    }
}

/// The space a node is measured in along an axis: within `room` if it has some, and at its full size
/// if it's `contained` in a parent that gives it none. A size that's `known` isn't measured.
fn bounded(space: AvailableSpace, known: Option<f32>, room: Option<f32>, contained: bool) -> AvailableSpace {
    if known.is_some() {
        return space;
    }
    match (room, space) {
        (Some(room), AvailableSpace::Definite(size)) => AvailableSpace::Definite(size.min(room)),
        (Some(room), AvailableSpace::MinContent | AvailableSpace::MaxContent) => AvailableSpace::Definite(room),
        (None, AvailableSpace::Definite(_)) if contained => AvailableSpace::MaxContent,
        (None, space) => space,
    }
}

/// Lays out a node with no children: its view measures it, if it can.
///
/// # Safety
/// `node` must be live, and so must the context its measure callback takes.
unsafe fn measure(node: *mut Node, inputs: LayoutInput, owner: Size<Option<f32>>) -> LayoutOutput {
    let style = unsafe { &(*node).style };
    let callback = unsafe { (*node).measure };
    let context = unsafe { (*node).measure_context };
    // Taffy measures a leaf even when its size is already decided, for a scrollable overflow
    // rectangle NitroUI doesn't read. Like Yoga, a view isn't asked then.
    let decided = match inputs.sizing_mode {
        SizingMode::ContentSize => inputs.known_dimensions,
        SizingMode::InherentSize => inputs.known_dimensions.or(style
            .size
            .maybe_resolve(inputs.parent_size, |_, _| 0.0)
            .maybe_apply_aspect_ratio(style.aspect_ratio)),
    };
    let asks = callback.filter(|_| decided.width.is_none() || decided.height.is_none());
    let limit = content_limit(style, owner);
    compute_leaf_layout(
        inputs,
        style,
        |_, _| 0.0,
        |known, available| {
            let Some(callback) = asks else { return Size::ZERO };
            if let (Some(width), Some(height)) = (known.width, known.height) {
                return Size { width, height };
            }
            let width = constraint(known.width, available.width).within(limit.width);
            let height = constraint(known.height, available.height).within(limit.height);
            let size = unsafe { answer(node, width, height, callback, context) };
            Size {
                width: size.width,
                height: size.height,
            }
        },
    )
}

/// The view's answer for these constraints: one it already gave, or a new one.
///
/// # Safety
/// `node` must be live, and `callback` must accept `context`.
unsafe fn answer(
    node: *mut Node,
    width: Axis,
    height: Axis,
    callback: Measure,
    context: *mut core::ffi::c_void,
) -> NLSize {
    if let Some(size) = unsafe { (*node).measurements.as_deref() }.and_then(|known| known.find(width, height)) {
        return size;
    }
    let size = unsafe {
        callback(
            context,
            width.size,
            width.mode as core::ffi::c_int,
            height.size,
            height.mode as core::ffi::c_int,
        )
    };
    unsafe {
        (*node)
            .measurements
            .get_or_insert_with(Box::default)
            .store(width, height, size);
    };
    size
}

/// The largest content box a node's maximum size allows, in each axis it sets one.
fn content_limit(style: &Style, owner: Size<Option<f32>>) -> Size<Option<f32>> {
    let maximum = style.max_size.maybe_resolve(owner, |_, _| 0.0);
    let padding = style.padding.resolve_or_zero(owner.width, |_, _| 0.0);
    let border = style.border.resolve_or_zero(owner.width, |_, _| 0.0);
    let insets = (padding + border).sum_axes();
    Size {
        width: maximum.width.map(|width| (width - insets.width).max(0.0)),
        height: maximum.height.map(|height| (height - insets.height).max(0.0)),
    }
}

/// A measurement's constraint in one axis, as Yoga words it. Yoga never asks for a min-content size,
/// so neither does a view: one is measured as its natural size, like a max-content one.
fn constraint(known: Option<f32>, available: AvailableSpace) -> Axis {
    if let Some(size) = known {
        return Axis {
            size,
            mode: ConstraintMode::Exactly,
        };
    }
    match available {
        AvailableSpace::Definite(size) => Axis {
            size,
            mode: ConstraintMode::AtMost,
        },
        AvailableSpace::MinContent | AvailableSpace::MaxContent => Axis {
            size: f32::NAN,
            mode: ConstraintMode::Undefined,
        },
    }
}
