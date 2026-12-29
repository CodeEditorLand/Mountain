//! # LibraryMountain::Test::Wiring: `$executeCommand` wiring graph test
//!
//! ## Contract
//!
//! - `Graph_Folds_And_Is_Acyclic`: asserts `Wiring::Topology::Graph::Fn` folds,
//!   validates, carries a matching digest, declares the 9 expected nodes and 15
//!   expected edges, has the `Surface_Generated` guard as its only root and the
//!   four generated tables plus the contract as its leaves.
//! - `Graph_Declares_Expected_Nodes_And_Edges`: asserts the tile, RPC
//!   family/dispatch, generated RPC table, generated surface contract and
//!   `Surface_Generated` nodes and the `Uses`/`Requires`/`Binds`/`Guards` edges
//!   between them.
//! - `Graph_Is_Deterministic`: asserts two folds have the same nodes, edges and
//!   digest, that folding reversed inputs gives the same digest, and that
//!   canonical text round-trips through `Connective::Parse`.
//! - `Impact_Query_Reports_Dependents`: asserts `Wiring::Topology::Impact::Fn`
//!   returns the node and its transitive dependents, sorted, with the guard
//!   impacting every node and an absent node impacting nothing.
//! - `Generated_Tables_Ground_The_Declaration`: asserts the generated
//!   `Generated::RPC` handler, method and dispatch rows for
//!   `MainThreadCommandsShape/$executeCommand` exist and that the wiring
//!   constants match the tile constants.
//! - `MUST` fail when the graph gains a cycle, loses a node or edge, folds
//!   non-deterministically, or disagrees with the generated rows (mechanism:
//!   `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Checks the declaration only; it does not execute the RPC chain.
//! - Requires `Surface_Generated`, the gate of the chain it declares.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Wiring/Graph.rs"]
pub mod Graph;

#[path = "Wiring/Support.rs"]
mod Support;
