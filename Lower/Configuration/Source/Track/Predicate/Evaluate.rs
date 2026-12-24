//! # Track::Predicate::Evaluate: one predicate against one method name

use super::Enum::Type as Predicate;
use super::Evaluation::Type as Evaluation;

/// Evaluate one form against one method name.
pub fn Fn(Form:&Predicate, Method:&str) -> Evaluation {
	Hosted::Predicate::Evaluate::Fn(Form, Method)
}
