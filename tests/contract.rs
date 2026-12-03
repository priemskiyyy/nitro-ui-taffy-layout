//! The provider through the C functions NitroUI's renderer calls, held to what the Yoga provider does.

use core::ffi::c_void;
use core::ptr;

use nitro_ui_taffy_layout::*;

struct Tree {
    nodes: Vec<NLNodeRef>,
}

impl Tree {
    fn new() -> Self {
        Tree { nodes: Vec::new() }
    }

    fn node(&mut self, scale: f32) -> NLNodeRef {
        let node = NLCreate(scale);
        self.nodes.push(node);
        node
    }

    fn child(&mut self, parent: NLNodeRef) -> NLNodeRef {
        let node = self.node(1.0);
        unsafe { NLAppendChild(parent, node) };
        node
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        for &node in self.nodes.iter().rev() {
            unsafe { NLDestroy(node) };
        }
    }
}

fn frame(node: NLNodeRef) -> (f32, f32, f32, f32) {
    let frame = unsafe { NLGetFrame(node) };
    (frame.x, frame.y, frame.width, frame.height)
}

fn size(node: NLNodeRef, width: f32, height: f32) {
    unsafe {
        NLSetWidth(node, width, NL_POINT);
        NLSetHeight(node, height, NL_POINT);
    }
}

#[test]
fn a_root_fills_the_viewport_and_children_stack_in_a_column() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let first = tree.child(root);
    let second = tree.child(root);
    unsafe {
        NLSetHeight(first, 100.0, NL_POINT);
        NLSetHeight(second, 50.0, NL_POINT);
        NLSolve(root, 390.0, 844.0);
    }
    assert_eq!(frame(root), (0.0, 0.0, 390.0, 844.0));
    assert_eq!(frame(first), (0.0, 0.0, 390.0, 100.0));
    assert_eq!(frame(second), (0.0, 100.0, 390.0, 50.0));
}

#[test]
fn children_do_not_shrink_unless_asked_and_have_no_minimum_size() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let rigid = tree.child(root);
    let shrinking = tree.child(root);
    unsafe {
        NLSetHeight(rigid, 80.0, NL_POINT);
        NLSetHeight(shrinking, 80.0, NL_POINT);
        NLSetFlexShrink(shrinking, 1.0);
        NLSolve(root, 100.0, 100.0);
    }
    assert_eq!(frame(rigid).3, 80.0);
    assert_eq!(frame(shrinking).3, 20.0);
}

#[test]
fn frames_snap_to_the_pixel_grid_as_yoga_snaps_them() {
    let mut tree = Tree::new();
    let root = tree.node(2.0);
    unsafe { NLSetFlexDirection(root, NL_ROW) };
    let thirds: Vec<_> = (0..3)
        .map(|_| {
            let node = tree.node(2.0);
            unsafe {
                NLAppendChild(root, node);
                NLSetFlexGrow(node, 1.0);
            }
            node
        })
        .collect();
    unsafe { NLSolve(root, 100.0, 10.0) };
    // A third is 33.33 points, 66.67 pixels: each edge snaps to its nearest pixel.
    let frames: Vec<_> = thirds.iter().map(|&node| frame(node)).collect();
    assert_eq!(
        frames,
        [(0.0, 0.0, 33.5, 10.0), (33.5, 0.0, 33.0, 10.0), (66.5, 0.0, 33.5, 10.0)]
    );
}

#[test]
fn percentages_resolve_against_the_parent() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let half = tree.child(root);
    unsafe {
        NLSetWidth(half, 50.0, NL_PERCENT);
        NLSetHeight(half, 25.0, NL_PERCENT);
        NLSetPadding(half, NL_LEFT, 10.0, NL_PERCENT);
        NLSetBorder(half, NL_TOP, 2.0);
        NLSolve(root, 200.0, 400.0);
    }
    assert_eq!(frame(half), (0.0, 0.0, 100.0, 100.0));
    // Percentage padding resolves against the parent's width, as in CSS and Yoga.
    let insets = unsafe { NLGetInsets(half) };
    assert_eq!(
        (insets.top, insets.right, insets.bottom, insets.left),
        (2.0, 0.0, 0.0, 20.0)
    );
}

#[derive(Default)]
struct Measured {
    calls: Vec<(f32, NLConstraintMode, f32, NLConstraintMode)>,
}

/// Text that is 100 points wide on one line and 20 tall per line.
unsafe extern "C" fn measure_text(
    context: *mut c_void,
    width: f32,
    width_mode: NLConstraintMode,
    height: f32,
    height_mode: NLConstraintMode,
) -> NLSize {
    let measured = unsafe { &mut *context.cast::<Measured>() };
    measured.calls.push((width, width_mode, height, height_mode));
    let wide = if width_mode == NL_MEASURE_UNDEFINED {
        100.0
    } else {
        width.min(100.0)
    };
    let lines = (100.0 / wide).ceil();
    NLSize {
        width: wide,
        height: 20.0 * lines,
    }
}

#[test]
fn a_view_measures_its_content_within_the_space_it_has() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let text = tree.child(root);
    let mut measured = Measured::default();
    unsafe {
        NLSetAlignItems(root, NL_ALIGN_START);
        NLSetPadding(root, NL_LEFT, 10.0, NL_POINT);
        NLSetMeasureCallback(text, (&raw mut measured).cast(), Some(measure_text));
        NLSolve(root, 60.0, 400.0);
    }
    // Fifty points of room wrap it onto two lines.
    assert_eq!(frame(text), (10.0, 0.0, 50.0, 40.0));
    assert!(
        measured
            .calls
            .iter()
            .all(|&(width, mode, _, _)| mode != NL_MEASURE_EXACTLY || width == 50.0)
    );
    assert!(
        measured
            .calls
            .contains(&(50.0, NL_MEASURE_AT_MOST, f32::NAN, NL_MEASURE_UNDEFINED))
            || {
                measured.calls.iter().any(|&(width, mode, _, height_mode)| {
                    width == 50.0 && mode == NL_MEASURE_AT_MOST && height_mode == NL_MEASURE_UNDEFINED
                })
            }
    );

    // A clean tree in the same viewport isn't laid out again.
    let count = measured.calls.len();
    unsafe { NLSolve(root, 60.0, 400.0) };
    assert_eq!(measured.calls.len(), count);
    // A view whose content changed asks for a new measurement.
    unsafe {
        NLMarkDirty(text);
        NLSolve(root, 60.0, 400.0);
    }
    assert!(measured.calls.len() > count);
}

#[test]
fn a_view_with_a_fixed_size_is_not_measured() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let text = tree.child(root);
    let mut measured = Measured::default();
    unsafe {
        size(text, 30.0, 30.0);
        NLSetMeasureCallback(text, (&raw mut measured).cast(), Some(measure_text));
        NLSolve(root, 60.0, 400.0);
    }
    assert_eq!(measured.calls, []);
    assert_eq!(frame(text), (0.0, 0.0, 30.0, 30.0));
}

#[derive(Default)]
struct Views {
    frames: Vec<(usize, (f32, f32, f32, f32))>,
}

struct View {
    name: usize,
    views: *mut Views,
}

unsafe extern "C" fn receive(context: *mut c_void, x: f32, y: f32, width: f32, height: f32) {
    let view = unsafe { &*context.cast::<View>() };
    unsafe { &mut *view.views }
        .frames
        .push((view.name, (x, y, width, height)));
}

#[test]
fn a_view_is_given_its_frame_only_when_it_changes() {
    let mut tree = Tree::new();
    let mut views = Views::default();
    let root = tree.node(1.0);
    let top = tree.child(root);
    let bottom = tree.child(root);
    let mut named: Vec<View> = (0..3)
        .map(|name| View {
            name,
            views: &raw mut views,
        })
        .collect();
    unsafe {
        NLSetMargin(root, NL_TOP, 10.0, NL_POINT);
        NLSetHeight(top, 100.0, NL_POINT);
        NLSetHeight(bottom, 50.0, NL_POINT);
        for (node, view) in [root, top, bottom].into_iter().zip(named.iter_mut()) {
            NLSetFrameCallback(node, (&raw mut *view).cast(), Some(receive));
        }
        NLSolve(root, 390.0, 844.0);
        NLApplyLayout(root);
    }
    // The root is shown at its own origin, whatever its margin.
    assert_eq!(
        views.frames,
        [
            (0, (0.0, 0.0, 390.0, 834.0)),
            (1, (0.0, 0.0, 390.0, 100.0)),
            (2, (0.0, 100.0, 390.0, 50.0))
        ]
    );

    views.frames.clear();
    unsafe {
        NLSolve(root, 390.0, 844.0);
        NLApplyLayout(root);
    }
    assert_eq!(views.frames, []);

    // Growing the top view moves the bottom one, and leaves the root as it is.
    unsafe {
        NLSetHeight(top, 120.0, NL_POINT);
        NLSolve(root, 390.0, 844.0);
        NLApplyLayout(root);
    }
    assert_eq!(
        views.frames,
        [(1, (0.0, 0.0, 390.0, 120.0)), (2, (0.0, 120.0, 390.0, 50.0))]
    );
}

#[test]
fn a_view_is_given_its_frame_when_only_its_insets_change() {
    let mut tree = Tree::new();
    let mut views = Views::default();
    let root = tree.node(1.0);
    let padded = tree.child(root);
    let mut view = View {
        name: 1,
        views: &raw mut views,
    };
    unsafe {
        size(padded, 50.0, 50.0);
        NLSetPadding(padded, NL_LEFT, 10.0, NL_PERCENT);
        NLSetFrameCallback(padded, (&raw mut view).cast(), Some(receive));
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
        NLSolve(root, 200.0, 100.0);
        NLApplyLayout(root);
    }
    assert_eq!(views.frames, [(1, (0.0, 0.0, 50.0, 50.0)), (1, (0.0, 0.0, 50.0, 50.0))]);
    assert_eq!(unsafe { NLGetInsets(padded) }.left, 20.0);
}

#[test]
fn a_frame_callback_set_after_a_solve_is_still_given_the_frame() {
    let mut tree = Tree::new();
    let mut views = Views::default();
    let root = tree.node(1.0);
    let late = tree.child(root);
    let mut view = View {
        name: 1,
        views: &raw mut views,
    };
    unsafe {
        NLSetHeight(late, 10.0, NL_POINT);
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
        NLSetFrameCallback(late, (&raw mut view).cast(), Some(receive));
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
    }
    assert_eq!(views.frames, [(1, (0.0, 0.0, 100.0, 10.0))]);
}

#[test]
fn dirt_spreads_to_the_ancestors_and_a_solve_clears_it() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let middle = tree.child(root);
    let leaf = tree.child(middle);
    assert!(unsafe { NLIsDirty(leaf) });
    unsafe { NLSolve(root, 100.0, 100.0) };
    assert!(![root, middle, leaf].iter().any(|&node| unsafe { NLIsDirty(node) }));
    // Setting a value a node already has changes nothing.
    unsafe { NLSetFlexGrow(leaf, 0.0) };
    assert!(!unsafe { NLIsDirty(root) });
    unsafe { NLSetFlexGrow(leaf, 1.0) };
    assert!([root, middle, leaf].iter().all(|&node| unsafe { NLIsDirty(node) }));
}

#[test]
fn children_are_appended_inserted_moved_and_removed() {
    let mut tree = Tree::new();
    let parent = tree.node(1.0);
    let other = tree.node(1.0);
    let [a, b, c] = [tree.node(1.0), tree.node(1.0), tree.node(1.0)];
    let order = |parent: NLNodeRef| {
        let mut found = Vec::new();
        let mut child = unsafe { NLFirstChild(parent) };
        while !child.is_null() {
            found.push(child);
            child = unsafe { NLNextSibling(child) };
        }
        found
    };
    unsafe {
        NLAppendChild(parent, a);
        NLAppendChild(parent, c);
        NLInsertBefore(parent, b, c);
    }
    assert_eq!(order(parent), [a, b, c]);
    // Already in place, or a reference that isn't a child: nothing happens.
    unsafe {
        NLInsertBefore(parent, b, c);
        NLInsertBefore(parent, a, other);
    }
    assert_eq!(order(parent), [a, b, c]);
    unsafe { NLInsertBefore(parent, c, a) };
    assert_eq!(order(parent), [c, a, b]);
    // Appending a child elsewhere moves it.
    unsafe { NLAppendChild(other, a) };
    assert_eq!((order(parent), order(other)), (vec![c, b], vec![a]));
    assert_eq!(unsafe { NLParent(a) }, other);
    unsafe {
        NLRemoveChild(parent, a);
        NLRemoveChild(parent, b);
    }
    assert_eq!((order(parent), unsafe { NLChildCount(other) }), (vec![c], 1));
    assert_eq!(unsafe { NLParent(b) }, ptr::null_mut());
    assert_eq!(unsafe { NLNextSibling(b) }, ptr::null_mut());
}

#[test]
fn destroying_a_parent_leaves_its_children_to_their_views() {
    let parent = NLCreate(1.0);
    let child = NLCreate(1.0);
    unsafe {
        NLAppendChild(parent, child);
        NLDestroy(parent);
        assert_eq!(NLParent(child), ptr::null_mut());
        NLSolve(child, 10.0, 10.0);
        assert_eq!(frame(child), (0.0, 0.0, 10.0, 10.0));
        NLDestroy(child);
    }
}

#[test]
fn a_hidden_view_takes_no_space() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let hidden = tree.child(root);
    let shown = tree.child(root);
    unsafe {
        NLSetHeight(hidden, 40.0, NL_POINT);
        NLSetHeight(shown, 40.0, NL_POINT);
        NLSetHidden(hidden, true);
        NLSolve(root, 100.0, 100.0);
    }
    assert_eq!(frame(hidden), (0.0, 0.0, 0.0, 0.0));
    assert_eq!(frame(shown), (0.0, 0.0, 100.0, 40.0));
}

#[test]
fn an_absolute_view_is_placed_in_its_parent_by_its_insets() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let box_ = tree.child(root);
    let badge = tree.child(box_);
    unsafe {
        NLSetMargin(box_, NL_TOP, 30.0, NL_POINT);
        size(box_, 100.0, 100.0);
        NLSetPositionType(badge, NL_ABSOLUTE);
        NLSetInset(badge, NL_RIGHT, 5.0, NL_POINT);
        NLSetInset(badge, NL_TOP, 5.0, NL_POINT);
        size(badge, 20.0, 20.0);
        NLSolve(root, 390.0, 844.0);
    }
    assert_eq!(frame(badge), (75.0, 5.0, 20.0, 20.0));
}

#[test]
fn an_absolute_view_in_a_static_parent_is_placed_in_the_nearest_positioned_ancestor() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let positioned = tree.child(root);
    let static_ = tree.child(positioned);
    let badge = tree.child(static_);
    unsafe {
        size(positioned, 200.0, 200.0);
        NLSetPositionType(static_, NL_STATIC);
        NLSetMargin(static_, NL_LEFT, 40.0, NL_POINT);
        NLSetMargin(static_, NL_TOP, 40.0, NL_POINT);
        size(static_, 100.0, 100.0);
        NLSetPositionType(badge, NL_ABSOLUTE);
        NLSetInset(badge, NL_LEFT, 0.0, NL_POINT);
        NLSetInset(badge, NL_TOP, 0.0, NL_POINT);
        size(badge, 10.0, 10.0);
        NLSolve(root, 390.0, 844.0);
    }
    // At the positioned ancestor's corner, which is 40 points up and left of its static parent.
    assert_eq!(frame(badge), (-40.0, -40.0, 10.0, 10.0));
}

#[test]
fn an_intrinsic_root_is_sized_by_its_content() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let child = tree.child(root);
    unsafe {
        size(child, 120.0, 30.0);
        NLSolve(root, f32::NAN, f32::NAN);
    }
    assert_eq!(frame(root), (0.0, 0.0, 120.0, 30.0));
    unsafe { NLSolve(root, 300.0, f32::NAN) };
    assert_eq!(frame(root), (0.0, 0.0, 300.0, 30.0));
}

#[test]
fn rows_wrap_justify_and_gap() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    unsafe {
        NLSetFlexDirection(root, NL_ROW);
        NLSetFlexWrap(root, NL_WRAP);
        NLSetJustifyContent(root, NL_JUSTIFY_SPACE_BETWEEN);
        NLSetColumnGap(root, 10.0, NL_POINT);
        NLSetRowGap(root, 5.0, NL_POINT);
    }
    let tiles: Vec<_> = (0..3)
        .map(|_| {
            let tile = tree.child(root);
            size(tile, 40.0, 40.0);
            tile
        })
        .collect();
    unsafe { NLSolve(root, 100.0, 200.0) };
    let frames: Vec<_> = tiles.iter().map(|&tile| frame(tile)).collect();
    assert_eq!(
        frames,
        [(0.0, 0.0, 40.0, 40.0), (60.0, 0.0, 40.0, 40.0), (0.0, 45.0, 40.0, 40.0)]
    );
}

#[test]
fn text_is_snapped_so_it_is_never_cut_off() {
    let mut tree = Tree::new();
    let root = tree.node(3.0);
    let mut measured = Measured::default();
    let text = tree.node(3.0);
    unsafe {
        NLSetPadding(root, NL_LEFT, 0.25, NL_POINT);
        NLSetPadding(root, NL_TOP, 0.25, NL_POINT);
        NLSetAlignItems(root, NL_ALIGN_START);
        NLSetMeasureCallback(text, (&raw mut measured).cast(), Some(measure_text));
        NLSetWidth(text, 50.1, NL_POINT);
        NLAppendChild(root, text);
        NLSolve(root, 390.0, 844.0);
    }
    // A quarter point in is three quarters of a pixel: a view would round its start up, text rounds it
    // down. Its end, at 50.35 points, rounds up to the next pixel, so all of it shows.
    let (x, y, width, _) = frame(text);
    assert_eq!((x, y), (0.0, 0.0));
    assert!((width - 50.666_67).abs() < 0.001, "{width}");
}
