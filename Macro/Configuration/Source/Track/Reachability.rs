//! # Track::Reachability: can an implemented operation actually be reached
//!
//! ## What this is
//!
//! For every operation a domain implements, whether an earlier domain in the
//! dispatch chain claims it and refuses to hand it on.
//!
//! ## Why it exists
//!
//! Precedence is the semantics: the first domain whose predicate accepts a
//! method wins. So an arm in a later domain is dead when an earlier domain
//! claims the same method and cannot decline - and the arm looks perfectly
//! reachable when the module is read on its own. That is the defect class this
//! record exists for, and it cannot be found from one file.
//!
//! ## What it refuses
//!
//! - A verdict from an unreadable claim: an earlier domain whose predicate is
//!   `Unknown` for the operation and which does not decline leaves the answer
//!   `Unresolved`, not "reachable".
//! - A guess about a declining domain: a domain that may decline can always
//!   hand the method on, so it never shadows.
//! - A clean bill of health: only the non-reachable answers are recorded, so an
//!   empty list means "no shadowing was found", never "everything was proven".

use super::{Domain, Evaluate, Evaluation};

/// One operation whose reachability is not the default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The domain that implements the operation.
	pub Domain:String,

	/// The operation.
	pub Operation:String,

	/// `Shadowed` or `Unresolved`.
	pub State:String,

	/// The earlier domain responsible.
	pub By:String,
}

/// The operations that an earlier domain prevents, or may prevent.
pub fn Fn(Domains:&[Domain::Struct]) -> Vec<Struct> {
	let mut Out:Vec<Struct> = Vec::new();

	for (Index, Each) in Domains.iter().enumerate() {
		for Operation in &Each.Operation {
			match Earlier(Domains, Index, Operation) {
				Some((By, State)) => {
					Out.push(Struct {
						Domain:Each.Name.clone(),

						Operation:Operation.clone(),

						State,

						By,
					});
				},

				None => {},
			}
		}
	}

	Out
}

/// The first earlier domain that claims an operation, with the answer.
fn Earlier(
	Domains:&[Domain::Struct],

	Index:usize,

	Operation:&str,
) -> Option<(String, String)> {
	for Each in Domains.iter().take(Index) {
		match Evaluate::Fn(&Each.Predicate, Operation) {
			// A declining domain can always hand the method on.
			Evaluation::Enum::True => {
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

			Evaluation::Enum::Unknown => {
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

			Evaluation::Enum::False => {},
		}
	}

	None
}
