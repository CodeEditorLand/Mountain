//! # Protocol::Source::Priority: the method lanes, read from their table
//!
//! ## Contract
//!
//! - `Fn::Fn(Root) -> Result<Vec<Struct::SourcePriorityRow>, Vec<String>>`:
//!   reads `ResolveMethodPriority.rs` under `Root`, finds its `Fn`, and pairs
//!   each string literal of every arm in the outer `match` with the lane the
//!   arm body returns.
//! - `MUST` read only the arms of the outer match; the `_ => Normal` fallback
//!   names no literal and so produces no row.
//! - Refuses a missing `Fn`, a missing outer `match`, and a table with no
//!   explicit lane by returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not compare the lanes with the methods Track dispatches.
//! - An arm whose body is not a path, or a block ending in a path, is skipped
//!   rather than reported.

pub mod Source;

pub mod Struct;

pub mod Fn;
