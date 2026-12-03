//! Changes that arrive while a tree is being laid out.
//!
//! A view's measure callback runs inside a solve, and its frame callback inside an apply. Either can
//! call back into the provider. Reading a node then is fine. Changing one is not: Taffy is walking the
//! tree and holds its nodes' styles, and the apply is walking the children. So a change made while a
//! solve or an apply runs waits for it to finish, and then happens in the order it was made.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

type Change = Box<dyn FnOnce()>;

thread_local! {
    static PASSES: Cell<u32> = const { Cell::new(0) };
    static WAITING: RefCell<VecDeque<Change>> = const { RefCell::new(VecDeque::new()) };
}

/// Makes `change` now, or when the solve or apply that is running ends.
pub fn later(change: impl FnOnce() + 'static) {
    if PASSES.get() == 0 {
        change();
        return;
    }
    WAITING.with_borrow_mut(|waiting| waiting.push_back(Box::new(change)));
}

/// Runs a solve or an apply. Passes can nest: a frame callback may lay out another tree.
pub fn pass<T>(run: impl FnOnce() -> T) -> T {
    PASSES.set(PASSES.get() + 1);
    let result = run();
    PASSES.set(PASSES.get() - 1);
    if PASSES.get() == 0 {
        catch_up();
    }
    result
}

fn catch_up() {
    while let Some(change) = WAITING.with_borrow_mut(VecDeque::pop_front) {
        change();
    }
}
