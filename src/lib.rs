//! NitroUI's layout contract, implemented with [Taffy](https://github.com/DioxusLabs/taffy).
//!
//! NitroUI's renderer drives layout through the C functions declared in nitro-ui-layout's
//! `Layout.h`. This crate implements them. Each native view owns a node, Taffy's flexbox lays the
//! tree out, and the frames it computes are snapped to the screen's pixels the way Yoga snaps them,
//! then handed to the views whose frames changed. Where CSS and Yoga disagree, NitroUI's apps are
//! written for Yoga, so Yoga's behaviour wins (see `tree.rs` and `style.rs`).

mod abi;
mod frames;
mod later;
mod node;
mod style;
mod tree;

pub use abi::*;
