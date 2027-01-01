//! # Track::Model::Reachability::Fn: returns the operations an earlier domain shadows or may shadow.

/// Returns the operations an earlier domain shadows or may shadow.
pub fn Fn(Domains: &[Domain::ModelDomain]) -> Vec<ModelReachability> {
	let mut Out: Vec<ModelReachability> = Vec::new();

	for (Index, Each) in Domains.iter().enumerate() {
		for Operation in &Each.Operation {
			match Earlier(Domains, Index, Operation) {
				Some((By, State)) => {
					Out.push(ModelReachability {
						By,

						Domain: Each.Name.clone(),

						Operation: Operation.clone(),

						State,
					});
				},

				None => {},
			}
		}
	}

	Out
}

use crate::Track::{
	Model::Domain,
	Predicate::{Evaluate, Evaluation::PredicateEvaluation as Evaluation},
};
use super::{Earlier::Fn as Earlier, Struct::ModelReachability};
