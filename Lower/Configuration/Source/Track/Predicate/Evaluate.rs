//! # Track::Predicate::Evaluate: one predicate against one method name

/// Evaluate one form against one method name.
pub fn Fn(Form: &Predicate, Method: &str) -> Evaluation {
	Hosted::Predicate::Evaluate::Fn(Form, Method)
}

use super::{
	Enum::TrackPredicateType as Predicate,
	Evaluation::PredicateEvaluation as Evaluation,
};
