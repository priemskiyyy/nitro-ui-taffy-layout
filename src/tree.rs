use taffy::{AvailableSpace, Layout, MaybeResolve, SizingMode};
use taffy::{
    CacheTree, Display, LayoutContainingBlock, LayoutFlexboxContainer, LayoutInput, LayoutOutput, LayoutPartialTree,
    NodeId, RunMode, Size, Style, TraversePartialTree, TraverseTree, compute_cached_layout, compute_flexbox_layout,
    compute_hidden_layout, compute_leaf_layout, compute_oof_layout,
};

use crate::abi::{NL_MEASURE_AT_MOST, NL_MEASURE_EXACTLY, NL_MEASURE_UNDEFINED, NLConstraintMode};
use crate::node::{Axis, Node};

/// Taffy's view of NitroUI's nodes. A node's id is its address, so Taffy walks the views' own nodes
/// with no second tree to keep in step.
pub struct Tree;

pub fn id(node: *mut Node) -> NodeId {
    NodeId::from(node as usize)
}

fn address(id: NodeId) -> *mut Node {
    usize::from(id) as *mut Node
}

// Taffy's borrows of the tree stand for borrows of its nodes: while it holds a node's style through
// `&self`, it can't call a `&mut self` method that would change a node.
fn node(id: NodeId) -> &'static Node {
    unsafe { &*address(id) }
}

fn node_mut(id: NodeId) -> &'static mut Node {
    unsafe { &mut *address(id) }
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
        ChildIter(node(parent).children.iter())
    }

    fn child_count(&self, parent: NodeId) -> usize {
        node(parent).children.len()
    }

    fn get_child_id(&self, parent: NodeId, index: usize) -> NodeId {
        id(node(parent).children[index])
    }
}

impl TraverseTree for Tree {}

impl LayoutPartialTree for Tree {
    type CoreContainerStyle<'a> = &'a Style;
    type CustomIdent = String;

    fn get_core_container_style(&self, id: NodeId) -> &Style {
        &node(id).style
    }

    fn set_unrounded_layout(&mut self, id: NodeId, layout: &Layout) {
        node_mut(id).unrounded = *layout;
    }

    fn compute_child_layout(&mut self, id: NodeId, inputs: LayoutInput) -> LayoutOutput {
        // An ancestor is hidden, so this node is too, whatever its own display.
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return compute_hidden_layout(self, id);
        }
        compute_cached_layout(self, id, inputs, |tree, id, inputs| {
            let laid_out = node(id);
            let mut output = if laid_out.style.display == Display::None {
                compute_hidden_layout(tree, id)
            } else if laid_out.children.is_empty() {
                measure(node_mut(id), inputs)
            } else {
                compute_flexbox_layout(tree, id, inputs)
            };
            // Lay out the absolute boxes this node is the containing block of. Only a full layout
            // pass places them, so a cached result already includes them.
            if inputs.run_mode == RunMode::PerformLayout {
                compute_oof_layout(tree, id, &mut output);
            }
            output
        })
    }
}

impl CacheTree for Tree {
    fn cache_get(&self, id: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        node(id).cache.get(input)
    }

    fn cache_store(&mut self, id: NodeId, input: &LayoutInput, output: LayoutOutput) {
        node_mut(id).cache.store(input, output);
    }

    fn cache_clear(&mut self, id: NodeId) {
        node_mut(id).cache.clear();
    }
}

impl LayoutFlexboxContainer for Tree {
    type FlexboxContainerStyle<'a> = &'a Style;
    type FlexboxItemStyle<'a> = &'a Style;

    fn get_flexbox_container_style(&self, id: NodeId) -> &Style {
        &node(id).style
    }

    fn get_flexbox_child_style(&self, id: NodeId) -> &Style {
        &node(id).style
    }
}

impl LayoutContainingBlock for Tree {
    type OofItemStyle<'a> = &'a Style;

    fn get_oof_item_style(&self, id: NodeId) -> &Style {
        &node(id).style
    }

    // Taffy records the absolute boxes each containing block placed, for walks that visit them
    // through it. Frames here are found from each node's parent instead (see frames.rs), so the
    // lists aren't kept, and nothing can point at a node that has since been destroyed.
    fn clear_hoisted_children(&mut self, _: NodeId) {}

    fn add_hoisted_children(&mut self, _: NodeId, _: &[NodeId]) {}
}

/// Lays out a node with no children: its view measures it, if it can.
fn measure(node: &mut Node, inputs: LayoutInput) -> LayoutOutput {
    // Taffy measures a leaf even when its size is already decided, for a scrollable overflow
    // rectangle NitroUI doesn't read. Like Yoga, a view isn't asked then.
    let decided = match inputs.sizing_mode {
        SizingMode::ContentSize => inputs.known_dimensions,
        SizingMode::InherentSize => inputs.known_dimensions.or(node
            .style
            .size
            .maybe_resolve(inputs.parent_size, |_, _| 0.0)
            .maybe_apply_aspect_ratio(node.style.aspect_ratio)),
    };
    let measures = node.measure.is_some() && (decided.width.is_none() || decided.height.is_none());
    let Node {
        style,
        measure,
        measure_context,
        measurements,
        ..
    } = node;
    compute_leaf_layout(
        inputs,
        &*style,
        |_, _| 0.0,
        |known, available| {
            let Some(measure) = measure.filter(|_| measures) else {
                return Size::ZERO;
            };
            if let (Some(width), Some(height)) = (known.width, known.height) {
                return Size { width, height };
            }
            let (width, width_mode) = constraint(known.width, available.width);
            let (height, height_mode) = constraint(known.height, available.height);
            let size = measurements.get_or(
                Axis {
                    size: width,
                    mode: width_mode,
                },
                Axis {
                    size: height,
                    mode: height_mode,
                },
                || unsafe { measure(*measure_context, width, width_mode, height, height_mode) },
            );
            Size {
                width: size.width,
                height: size.height,
            }
        },
    )
}

/// A measurement's constraint in one axis, as Yoga words it. Yoga never asks for a min-content size,
/// so neither does a view: one is measured as its natural size, like a max-content one.
fn constraint(known: Option<f32>, available: AvailableSpace) -> (f32, NLConstraintMode) {
    if let Some(size) = known {
        return (size, NL_MEASURE_EXACTLY);
    }
    match available {
        AvailableSpace::Definite(size) => (size, NL_MEASURE_AT_MOST),
        AvailableSpace::MinContent | AvailableSpace::MaxContent => (f32::NAN, NL_MEASURE_UNDEFINED),
    }
}
