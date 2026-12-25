//! # LibraryMountain::Wiring::Constants::Graph: wiring graph node names
//!
//! ## Contract
//!
//! - `Family::Const`, `Dispatch::Const`, `Gaps::Const`, `Handlers::Const`,
//!   `Methods::Const`, `Dispatch_Table::Const`, `Contract::Const` and
//!   `Gate::Const`: the node names of the wiring graph.
//! - `MUST` keep node names using `.` separators because `Node::Check` refuses
//!   `:` and `|`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each constant.

pub mod Contract;

pub mod Dispatch;

pub mod Dispatch_Table;

pub mod Family;

pub mod Gate;

pub mod Gaps;

pub mod Handlers;

pub mod Methods;
