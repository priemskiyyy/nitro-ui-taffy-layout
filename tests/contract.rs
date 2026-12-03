//! The provider through the C functions NitroUI's renderer calls, held to what the Yoga provider does.

use core::ffi::{c_int, c_void};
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
    calls: Vec<(f32, c_int, f32, c_int)>,
}

/// Text that is 100 points wide on one line and 20 tall per line.
unsafe extern "C" fn measure_text(
    context: *mut c_void,
    width: f32,
    width_mode: c_int,
    height: f32,
    height_mode: c_int,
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
    // Like Yoga, a column that doesn't scroll measures its children within its height too.
    assert!(
        measured
            .calls
            .contains(&(50.0, NL_MEASURE_AT_MOST, 400.0, NL_MEASURE_AT_MOST))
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
fn a_view_in_a_scroller_is_measured_at_its_full_height() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let text = tree.child(root);
    let mut measured = Measured::default();
    unsafe {
        NLSetOverflow(root, NL_OVERFLOW_SCROLL);
        NLSetAlignItems(root, NL_ALIGN_START);
        NLSetMeasureCallback(text, (&raw mut measured).cast(), Some(measure_text));
        NLSolve(root, 50.0, 30.0);
    }
    // Like Yoga, a column that scrolls leaves its children's heights open, and they overflow it. An
    // open size is NaN, as Yoga gives it.
    assert!(measured.calls.iter().all(|&(width, width_mode, height, height_mode)| {
        width == 50.0 && width_mode == NL_MEASURE_AT_MOST && height.is_nan() && height_mode == NL_MEASURE_UNDEFINED
    }));
    assert_eq!(frame(text), (0.0, 0.0, 50.0, 40.0));
}

#[test]
fn a_list_in_a_scroller_keeps_its_place_as_the_scroller_grows_and_shrinks() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let header = tree.child(root);
    let scroller = tree.child(root);
    let list = tree.child(scroller);
    let tiles: Vec<_> = (0..8).map(|_| tree.child(list)).collect();
    unsafe {
        NLSetHeight(header, 56.0, NL_POINT);
        NLSetFlexGrow(scroller, 1.0);
        NLSetOverflow(scroller, NL_OVERFLOW_SCROLL);
        NLSetFlexDirection(list, NL_ROW);
        NLSetFlexWrap(list, NL_WRAP);
        for &tile in &tiles {
            size(tile, 100.0, 100.0);
        }
        NLSolve(root, 390.0, 844.0);
    }
    for height in [80.0, 30.0, 56.0] {
        unsafe {
            NLSetHeight(header, height, NL_POINT);
            NLSolve(root, 390.0, 844.0);
        }
        assert_eq!(frame(scroller), (0.0, height, 390.0, 844.0 - height));
        // Three tiles to a row, and the list as tall as its rows, wherever the scroller is.
        assert_eq!(frame(list), (0.0, 0.0, 390.0, 300.0));
        assert_eq!(frame(tiles[7]), (100.0, 200.0, 100.0, 100.0));
    }
    // A list whose height is a share of the scroller's follows it.
    unsafe {
        NLSetHeight(list, 50.0, NL_PERCENT);
        NLSetHeight(header, 44.0, NL_POINT);
        NLSolve(root, 390.0, 844.0);
    }
    assert_eq!(frame(list), (0.0, 0.0, 390.0, 400.0));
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

/// The frames views were given, in order. The views write to it while the test reads it, so it's a
/// cell they share.
/// A view's name, and the frame it was given.
type Given = (usize, (f32, f32, f32, f32));

#[derive(Default)]
struct Views {
    frames: core::cell::RefCell<Vec<Given>>,
}

impl Views {
    fn given(&self) -> Vec<Given> {
        self.frames.take()
    }
}

struct View {
    name: usize,
    views: *const Views,
}

unsafe extern "C" fn receive(context: *mut c_void, x: f32, y: f32, width: f32, height: f32) {
    let view = unsafe { &*context.cast::<View>() };
    let views = unsafe { &*view.views };
    views.frames.borrow_mut().push((view.name, (x, y, width, height)));
}

#[test]
fn a_view_is_given_its_frame_only_when_it_changes() {
    let mut tree = Tree::new();
    let views = Views::default();
    let root = tree.node(1.0);
    let top = tree.child(root);
    let bottom = tree.child(root);
    let mut named: Vec<View> = (0..3)
        .map(|name| View {
            name,
            views: &raw const views,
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
        views.given(),
        [
            (0, (0.0, 0.0, 390.0, 834.0)),
            (1, (0.0, 0.0, 390.0, 100.0)),
            (2, (0.0, 100.0, 390.0, 50.0))
        ]
    );

    views.given();
    unsafe {
        NLSolve(root, 390.0, 844.0);
        NLApplyLayout(root);
    }
    assert_eq!(views.given(), []);

    // Growing the top view moves the bottom one, and leaves the root as it is.
    unsafe {
        NLSetHeight(top, 120.0, NL_POINT);
        NLSolve(root, 390.0, 844.0);
        NLApplyLayout(root);
    }
    assert_eq!(
        views.given(),
        [(1, (0.0, 0.0, 390.0, 120.0)), (2, (0.0, 120.0, 390.0, 50.0))]
    );
}

#[test]
fn a_view_is_given_its_frame_when_only_its_insets_change() {
    let mut tree = Tree::new();
    let views = Views::default();
    let root = tree.node(1.0);
    let padded = tree.child(root);
    let mut view = View {
        name: 1,
        views: &raw const views,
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
    assert_eq!(
        views.given(),
        [(1, (0.0, 0.0, 50.0, 50.0)), (1, (0.0, 0.0, 50.0, 50.0))]
    );
    assert_eq!(unsafe { NLGetInsets(padded) }.left, 20.0);
}

#[test]
fn a_frame_callback_set_after_a_solve_is_still_given_the_frame() {
    let mut tree = Tree::new();
    let views = Views::default();
    let root = tree.node(1.0);
    let late = tree.child(root);
    let mut view = View {
        name: 1,
        views: &raw const views,
    };
    unsafe {
        NLSetHeight(late, 10.0, NL_POINT);
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
        NLSetFrameCallback(late, (&raw mut view).cast(), Some(receive));
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
    }
    assert_eq!(views.given(), [(1, (0.0, 0.0, 100.0, 10.0))]);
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

/// A node's children, walked as the renderer walks them.
fn order(parent: NLNodeRef) -> Vec<NLNodeRef> {
    let mut found = Vec::new();
    let mut child = unsafe { NLFirstChild(parent) };
    while !child.is_null() {
        found.push(child);
        child = unsafe { NLNextSibling(child) };
    }
    found
}

#[test]
fn children_are_appended_inserted_moved_and_removed() {
    let mut tree = Tree::new();
    let parent = tree.node(1.0);
    let other = tree.node(1.0);
    let [a, b, c] = [tree.node(1.0), tree.node(1.0), tree.node(1.0)];
    unsafe {
        NLAppendChild(parent, a);
        NLAppendChild(parent, c);
        NLInsertBefore(parent, b, c);
    }
    assert_eq!(order(parent), [a, b, c]);
    // Already in place: nothing happens.
    unsafe { NLInsertBefore(parent, b, c) };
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

// A NITRO_DEBUG build stops the program here instead, as the Yoga and Starlight providers' do.
#[cfg(not(feature = "nitro-debug"))]
#[test]
fn inserting_before_a_node_that_is_not_a_child_does_nothing() {
    let mut tree = Tree::new();
    let parent = tree.node(1.0);
    let stranger = tree.node(1.0);
    let [a, b] = [tree.child(parent), tree.child(parent)];
    unsafe {
        NLInsertBefore(parent, b, stranger);
        NLInsertBefore(parent, b, ptr::null_mut());
    }
    assert_eq!(order(parent), [a, b]);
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

/// Text of twelve words, each 60 points wide, on lines 18 points tall. It wraps within the width it may
/// take, and its width is its longest line.
unsafe extern "C" fn measure_words(_: *mut c_void, width: f32, width_mode: c_int, _: f32, _: c_int) -> NLSize {
    let room = if width_mode == NL_MEASURE_UNDEFINED {
        f32::INFINITY
    } else {
        width
    };
    let per_line = (room / 60.0).floor().clamp(1.0, 12.0);
    let longest = if width_mode == NL_MEASURE_EXACTLY {
        width
    } else {
        per_line * 60.0
    };
    NLSize {
        width: longest,
        height: (12.0 / per_line).ceil() * 18.0,
    }
}

#[test]
fn a_bubble_hugs_the_lines_its_text_wraps_onto() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let line = tree.child(root);
    let bubble = tree.child(line);
    let text = tree.child(bubble);
    unsafe {
        NLSetFlexDirection(line, NL_ROW);
        NLSetJustifyContent(line, NL_JUSTIFY_END);
        NLSetMaxWidth(bubble, 75.0, NL_PERCENT);
        NLSetFlexShrink(bubble, 1.0);
        NLSetPadding(bubble, NL_LEFT, 12.0, NL_POINT);
        NLSetPadding(bubble, NL_RIGHT, 12.0, NL_POINT);
        NLSetMeasureCallback(text, ptr::null_mut(), Some(measure_words));
        NLSolve(root, 366.0, 800.0);
    }
    // 75% of 366 leaves 250.5 points for the text: four words a line, 240 points. CSS would keep the
    // bubble at its maximum width; Yoga, and so NitroUI, fits it to the lines.
    assert_eq!(frame(bubble), (102.0, 0.0, 264.0, 54.0));
    assert_eq!(frame(text), (12.0, 0.0, 240.0, 54.0));
}

/// A view whose content is 50 by 20 points, unless it's told its width.
unsafe extern "C" fn measure_badge(_: *mut c_void, width: f32, width_mode: c_int, _: f32, _: c_int) -> NLSize {
    let wide = if width_mode == NL_MEASURE_EXACTLY { width } else { 50.0 };
    NLSize {
        width: wide,
        height: 20.0,
    }
}

#[test]
fn auto_alignment_does_not_stretch_children() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let auto = tree.child(root);
    unsafe {
        NLSetMeasureCallback(auto, ptr::null_mut(), Some(measure_badge));
        NLSetAlignItems(root, NL_ALIGN_AUTO);
        NLSolve(root, 400.0, 400.0);
    }
    // Yoga keeps auto, and only a resolved stretch stretches.
    assert_eq!(frame(auto), (0.0, 0.0, 50.0, 20.0));
    unsafe {
        NLSetAlignItems(root, NL_ALIGN_STRETCH);
        NLSolve(root, 400.0, 400.0);
    }
    assert_eq!(frame(auto), (0.0, 0.0, 400.0, 20.0));
}

/// A view that, measured for the first time, reads its node and then makes itself 300 points wide.
unsafe extern "C" fn grow_while_measured(context: *mut c_void, _: f32, _: c_int, _: f32, _: c_int) -> NLSize {
    let node: NLNodeRef = context.cast();
    unsafe {
        // Reading its own node while it's measured is fine.
        let _ = (NLGetInsets(node), NLGetFrame(node), NLIsDirty(node), NLParent(node));
        if NLGetFrame(node).width.is_nan() {
            NLSetWidth(node, 300.0, NL_POINT);
        }
    }
    NLSize {
        width: 50.0,
        height: 10.0,
    }
}

#[test]
fn a_change_made_while_measuring_waits_for_the_solve_and_is_not_lost() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let leaf = tree.child(root);
    unsafe {
        NLSetAlignItems(root, NL_ALIGN_START);
        NLSetMeasureCallback(leaf, leaf.cast(), Some(grow_while_measured));
        NLSolve(root, 400.0, 400.0);
    }
    assert_eq!(frame(leaf).2, 50.0);
    // The change was made once the solve ended, so the tree needs another.
    assert!(unsafe { NLIsDirty(leaf) && NLIsDirty(root) });
    unsafe { NLSolve(root, 400.0, 400.0) };
    assert_eq!(frame(leaf).2, 300.0);
}

/// The views given frames, by address, in the order they were given them.
static GIVEN: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

/// A view that records it was given a frame, and leaves its parent and destroys itself the first time.
unsafe extern "C" fn leave_when_shown(context: *mut c_void, _: f32, _: f32, _: f32, _: f32) {
    let node: NLNodeRef = context.cast();
    unsafe {
        GIVEN.lock().unwrap().push(node as usize);
        NLRemoveChild(NLParent(node), node);
        NLDestroy(node);
    }
}

unsafe extern "C" fn record_shown(context: *mut c_void, _: f32, _: f32, _: f32, _: f32) {
    GIVEN.lock().unwrap().push(context as usize);
}

#[test]
fn a_view_can_destroy_itself_when_given_its_frame() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let leaving = NLCreate(1.0);
    let after = tree.node(1.0);
    unsafe {
        NLAppendChild(root, leaving);
        NLAppendChild(root, after);
        NLSetHeight(leaving, 10.0, NL_POINT);
        NLSetHeight(after, 10.0, NL_POINT);
        NLSetFrameCallback(leaving, leaving.cast(), Some(leave_when_shown));
        NLSetFrameCallback(after, after.cast(), Some(record_shown));
        NLSolve(root, 100.0, 100.0);
        NLApplyLayout(root);
    }
    // The view after it still got its frame in the same apply, and the removal happened after it.
    assert_eq!(*GIVEN.lock().unwrap(), [leaving as usize, after as usize]);
    assert_eq!(unsafe { NLChildCount(root) }, 1);
    assert!(unsafe { NLIsDirty(root) });
    unsafe { NLSolve(root, 100.0, 100.0) };
    assert_eq!(frame(after), (0.0, 0.0, 100.0, 10.0));
}

#[test]
fn a_subtree_that_moves_snaps_again_where_it_lands() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let spacer = tree.child(root);
    let group = tree.child(root);
    let leaf = tree.child(group);
    unsafe {
        NLSetHeight(spacer, 0.0, NL_POINT);
        NLSetHeight(leaf, 10.4, NL_POINT);
        NLSolve(root, 100.0, 100.0);
    }
    // From 0 to 10.4, it snaps to 0 and 10.
    assert_eq!(frame(leaf).3, 10.0);
    unsafe {
        NLSetHeight(spacer, 0.3, NL_POINT);
        NLSolve(root, 100.0, 100.0);
    }
    // Its group's layout is the same, so Taffy keeps it, but the leaf now runs from 0.3 to 10.7: 0 to 11.
    assert_eq!(frame(leaf).3, 11.0);
}

#[test]
fn a_subtree_that_moves_by_whole_pixels_keeps_its_frames_and_lands_right_after() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let spacer = tree.child(root);
    let group = tree.child(root);
    let leaf = tree.child(group);
    unsafe { NLSetHeight(leaf, 10.4, NL_POINT) };
    // Where the leaf starts, and the height it snaps to there: 10.4 points from a whole pixel is 10,
    // and from 0.3 past one it runs to 0.7 past the tenth, so 11.
    for (offset, height) in [
        (0.0, 10.0),
        (1.0, 10.0),
        (1.3, 11.0),
        (2.3, 11.0),
        (2.0, 10.0),
        (5.0, 10.0),
    ] {
        unsafe {
            NLSetHeight(spacer, offset, NL_POINT);
            NLSolve(root, 100.0, 100.0);
        }
        assert_eq!(
            frame(leaf),
            (0.0, 0.0, 100.0, height),
            "with the leaf {offset} points down"
        );
        assert_eq!(frame(group).1, offset.round());
    }
}

#[test]
fn an_absolute_view_under_a_static_parent_moves_with_its_containing_block() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let group = tree.child(root);
    let wrapper = tree.child(group);
    let badge = tree.child(wrapper);
    unsafe {
        NLSetPositionType(wrapper, NL_STATIC);
        NLSetMargin(wrapper, NL_TOP, 10.0, NL_POINT);
        NLSetPositionType(badge, NL_ABSOLUTE);
        NLSetInset(badge, NL_TOP, 0.0, NL_POINT);
        size(badge, 5.0, 5.0);
        NLSolve(root, 100.0, 100.0);
    }
    // The badge is placed in the group, so it sits 10 points above its own parent.
    assert_eq!(frame(badge).1, -10.0);
    unsafe {
        NLSetMargin(wrapper, NL_TOP, 13.0, NL_POINT);
        NLSolve(root, 100.0, 100.0);
    }
    // Its parent moved by whole pixels and it didn't: its frame changes all the same.
    assert_eq!(frame(badge).1, -13.0);
    unsafe { NLSetPositionType(wrapper, NL_RELATIVE) };
}

#[test]
fn a_change_that_moves_nothing_still_leaves_the_tree_clean() {
    let mut tree = Tree::new();
    let root = tree.node(1.0);
    let leaf = tree.child(root);
    unsafe {
        size(leaf, 10.0, 10.0);
        NLSolve(root, 100.0, 100.0);
        NLSetOverflow(leaf, NL_OVERFLOW_HIDDEN);
        assert!(NLIsDirty(leaf) && NLIsDirty(root));
        NLSolve(root, 100.0, 100.0);
        assert!(!NLIsDirty(leaf) && !NLIsDirty(root));
    }
}
