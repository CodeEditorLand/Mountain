//! # Track::Syntax::Order: the `Try!` sequence, in source order
//!
//! ## Contract
//!
//! - `Fn::Fn(Source) -> Result<Vec<Step::ModelStepRow>, Vec<String>>`: every `Try!`
//!   and `TryDeclining!` invocation in the dispatcher's `Fn`, in source order,
//!   with its decline flag.
//! - `MUST` descend into top-level `if` and block bodies, so a step guarded by
//!   a claim lookup (for example the generated `EffectClaims::Domain` check for
//!   `SCM`) is still a step in dispatch order (mechanism: `Collect` and
//!   `CollectExpr`).
//! - Refuses a macro body that is not a single identifier, a dispatcher with no
//!   `Fn`, and a dispatcher with no step, by returning `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Reads the top-level statements of `Fn`, plus the bodies of top-level `if`
//!   and block expressions; a step nested in any other expression is not seen.
//! - Recognises a bare `Try!`/`TryDeclining!` path only; a qualified path is
//!   skipped.
//!
//! Implementation detail: `Collect` and `CollectExpr` are private and used by
//! `Fn` alone.

pub mod Fn;

pub mod Collect;

pub mod CollectExpr;
