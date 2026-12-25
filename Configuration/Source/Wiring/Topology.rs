//! # LibraryMountain::Wiring::Topology: wiring graph nodes, edges, fold and impact
//!
//! ## Contract
//!
//! - `Nodes::Fn()` and `Connections::Fn()` return the declared rows;
//!   `Graph::Fn()` folds them through `Connective::Fold` (dedup, sorted,
//!   acyclic, digest) and validates every endpoint.
//! - `Impact::Fn(Graph, Node)` returns the node and every node that
//!   transitively depends on it, sorted by canonical key; a `Guards` edge makes
//!   the guarded node depend on the guard, every other edge makes the source
//!   depend on the destination, and an absent node has no impact.
//!
//! ## Limits
//!
//! - Prototype only: the graph is a checked-in declaration, not an interpreter,
//!   and no runtime code reads it.
//! - Nothing at this level: declaration file; the children own each step.

pub mod Connections;

pub mod Graph;

pub mod Impact;

pub mod Nodes;
