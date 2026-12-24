//! # Track::Syntax::Find: the outer `match MethodName` of a block
//!
//! ## Contract
//!
//! - `Fn::Fn(Statements) -> Option<&syn::ExprMatch>`: the first top-level
//!   `match` statement in a block whose subject is the `MethodName` binding.
//! - Refuses a block with no such match by returning `None` (mechanism:
//!   `Option`); it does not fall back to the first match.
//! - `MUST NOT` read an inner match or a match on another subject (mechanism:
//!   the top-level statement scan and `IsMethod::Fn`).
//!
//! ## Limits
//!
//! - Reads top-level statements only; a match nested inside an expression is
//!   not found.

pub mod Fn;

pub mod IsMethod;
