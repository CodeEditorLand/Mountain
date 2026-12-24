//! # Track::Model::Reachability::Fn: returns the operations an earlier domain shadows or may shadow.

/// Returns the operations an earlier domain shadows or may shadow.
pub fn Fn(Domains:&[Domain::Struct]) -> Vec<Struct> {
	let mut Out:Vec<Struct> = Vec::new();

	for (Index, Each) in Domains.iter().enumerate() {
		for Operation in &Each.Operation {
			match Earlier(Domains, Index, Operation) {
				Some((By, State)) => {
					Out.push(Struct {
						By,

						Domain:Each.Name.clone(),

						Operation:Operation.clone(),

						State,
					});
				},

				None => {},
			}
		}
	}

	Out
}

use crate::Track::Model::Domain;
use crate::Track::Predicate::Evaluate;
use crate::Track::Predicate::Evaluation::Type as Evaluation;
use super::Earlier::Fn as Earlier;
use super::Struct::Struct;
