//! # Track::Predicate::Enum: the closed grammar a domain's `Matches` can state

//! ## Contract
//!
//! - `TrackPredicateType`: aliases `Hosted::Predicate::Enum` (`Exact`, `Prefix`, `Suffix`,
//!   `All`, `Any`, `Not`, `Unsupported`).
//! - `MUST` keep `All` and `Any` structure, because `(A && B)` and `(A || B)`
//!   accept different sets.
//! - `MUST NOT` offer an accepting default: `Unsupported` evaluates to
//!   `Unknown`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Forms` produces the form, and
//!   `Evaluate` and `Enumeration` interpret it.

/// One form a domain's `Matches` accepts.
pub type TrackPredicateType = Hosted::Predicate::HostedPredicateEnum;
