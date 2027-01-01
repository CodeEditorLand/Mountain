//! # Track::Predicate::Exact::Fn: the method names a form provably accepts.

/// The method names a form provably accepts.
pub fn Fn(Form: &Predicate) -> Vec<String> {
	let mut Candidates: Vec<String> = Vec::new();

	Collect(Form, &mut Candidates);

	Candidates
		.into_iter()
		.filter(|Name| Evaluate::Fn(Form, Name) == Evaluation::True)
		.collect()
}

use super::{
	super::{
		Enum::TrackPredicateType as Predicate,
		Evaluate,
		Evaluation::PredicateEvaluation as Evaluation,
	},
	Collect::Fn as Collect,
};
