//! # Track::Model::Reachability::Earlier: the first earlier domain that claims an operation without declining.

use crate::Track::Model::Domain;
use crate::Track::Predicate::Evaluate;
use crate::Track::Predicate::Evaluation::Type as Evaluation;

/// The first earlier domain that claims an operation without declining, with
/// its state.
pub(crate) fn Fn(
	Domains:&[Domain::Struct],

	Index:usize,

	Operation:&str,
) -> Option<(String, String)> {
	for Each in Domains.iter().take(Index) {
		match Evaluate::Fn(&Each.Predicate, Operation) {
			// A declining domain can always hand the method on.
			Evaluation::True => {
				match Each.Declining {
					true => {},

					false => {
						return Some((
							Each.Name.clone(),
							String::from("Shadowed"),
						));
					},
				}
			},

			Evaluation::Unknown => {
				match Each.Declining {
					true => {},

					false => {
						return Some((
							Each.Name.clone(),
							String::from("Unresolved"),
						));
					},
				}
			},

			Evaluation::False => {},
		}
	}

	None
}
