//! # LibraryMountain::Wiring::Node::Table: table and dispatch node constructors
//!
//! Router for the table node children; each child owns its contract.

#[path = "Dispatch_Table.rs"]
pub mod Dispatch_Table;

#[path = "Dispatcher.rs"]
pub mod Dispatcher;

#[path = "Gap_Table.rs"]
pub mod Gap_Table;

#[path = "Handler_Table.rs"]
pub mod Handler_Table;

#[path = "Method_Table.rs"]
pub mod Method_Table;
