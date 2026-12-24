//! # LibraryMountain::Wiring::Node: wiring graph node constructors
//!
//! ## Contract
//!
//! - `Tile::Fn`, `Family::Fn`, `Dispatcher::Fn`, `Gap_Table::Fn`,
//!   `Handler_Table::Fn`, `Method_Table::Fn`, `Dispatch_Table::Fn`,
//!   `Contract::Fn` and `Gate::Fn`: the nine typed nodes of the
//!   `$executeCommand` wiring graph.
//!
//! ## Categories
//!
//! - `Core` groups the node constructors `Contract`, `Family`, `Gate` and
//!   `Tile`.
//! - `Table` groups the node constructors `Dispatch_Table`, `Dispatcher`,
//!   `Gap_Table`, `Handler_Table` and `Method_Table`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Node::<Child>`) remains valid.
//!
//! ## Limits
//!
//! - Node names use `.` separators because `Node::Check` refuses `:` and `|`.
//! - Nothing at this level: declaration file; the children own each node.

pub mod Core;

pub mod Table;

pub use Core::*;

pub use Table::*;
