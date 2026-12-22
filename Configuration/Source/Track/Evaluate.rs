//! # LibraryMountain::Track::Evaluate: one derived predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(&Predicate::Enum, &str) -> Evaluation::Enum`: delegates to
//!   `Hosted::Predicate::Evaluate::Fn`.
//! - `MUST` answer `Unknown` for `Unsupported` for every method.
//!
//! ## Limits
//!
//! - Does not interpret `Unsupported`; it is never a prefix and never a
//!   rejection.

use super::{Evaluation, Predicate};

/// Evaluate one form against one method name.
pub fn Fn(Form:&Predicate::Enum, Method:&str) -> Evaluation::Enum {

	Hosted::Predicate::Evaluate::Fn(Form, Method)
}
