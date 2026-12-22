//! # Track::Evaluate: one predicate against one method name
//!
//! ## Contract
//!
//! - `Fn(Form, Method) -> Evaluation::Enum`: delegates to
//!   `Hosted::Predicate::Evaluate::Fn`.
//! - `MUST` answer `Unknown` for `Unsupported` and for any form that touches an
//!   unreadable part without a decided answer.
//!
//! ## Limits
//!
//! - Does not resolve a runtime condition; anything outside the predicate
//!   grammar is `Unknown`.

use super::{Evaluation, Predicate};

/// Evaluate one form against one method name.
pub fn Fn(Form:&Predicate::Enum, Method:&str) -> Evaluation::Enum {

	Hosted::Predicate::Evaluate::Fn(Form, Method)
}
