//! # Track::Predicate: the closed grammar a domain's `Matches` can state
//!
//! ## Contract
//!
//! - `Enum::TrackPredicateType`: aliases `Hosted::Predicate::Enum` (`Exact`,
//!   `Prefix`, `Suffix`, `All`, `Any`, `Not`, `Unsupported`).
//! - `Evaluation::PredicateEvaluation`: aliases
//!   `Hosted::Predicate::Evaluation::TrackEvaluation`.
//! - `MUST` keep `All` and `Any` structure, because `(A && B)` and `(A || B)`
//!   accept different sets.
//! - `MUST NOT` offer an accepting default: `Unsupported` evaluates to
//!   `Unknown`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Forms` produces the form, and
//!   `Evaluate` and `Enumeration` interpret it.

pub mod Enum;

pub mod Evaluation;

pub mod Evaluate;

pub mod Enumeration;

pub mod Extraction;

pub mod Exact;

pub mod Forms;

pub mod Matches;
