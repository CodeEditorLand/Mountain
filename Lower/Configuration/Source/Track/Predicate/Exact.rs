//! # Track::Predicate::Exact: the method names a predicate provably accepts
//!
//! ## Contract
//!
//! - `Fn::Fn(Form) -> Vec<String>`: the string literals the form mentions, kept
//!   only when `Evaluate::Fn(Form, Name)` is `True`.
//! - `MUST NOT` report a name under a negation or in a rejecting branch
//!   (mechanism: the `Evaluate` filter).
//! - A `Prefix` or `Suffix` contributes no candidate (mechanism: `Collect`).
//! - A duplicated literal is kept once, at its first occurrence (mechanism:
//!   `Collect`).
//!
//! ## Limits
//!
//! - The list is the finite candidates that survived evaluation, not the
//!   predicate's denotation; a prefix's accepted set is never listed.

pub mod Fn;

pub mod Collect;
