//! # Track::Reachability: can an implemented operation actually be reached
//!
//! ## Contract
//!
//! - `Struct`: one operation whose reachability is not the default - its
//!   domain, operation, state (`Shadowed` or `Unresolved`), and the earlier
//!   domain responsible (`By`).
//! - `Fn(Domains) -> Vec<Struct>`: for every operation of every domain, reports
//!   the earlier non-declining domain that claims it: `True` yields `Shadowed`,
//!   `Unknown` yields `Unresolved`, and `False` is skipped.
//! - `MUST` stop at the first earlier domain that claims the operation without
//!   declining (mechanism: `Earlier` returns on the first match).
//! - `MUST NOT` let a declining domain shadow: a domain with `Declining` true
//!   is skipped even when its predicate is `True` or `Unknown` (mechanism:
//!   `match Each.Declining`).
//! - Refuses to call an unreadable claim reachable: an earlier `Unknown`
//!   predicate that does not decline yields `Unresolved`, not omission
//!   (mechanism: `match` on `Evaluation::Enum`).
//! - `MUST` report only non-reachable answers: an empty list means no shadowing
//!   was found, never that every arm was proven reachable (mechanism: `Fn`
//!   pushes only on `Some` from `Earlier`).
//!
//! ## Limits
//!
//! - Does not resolve a runtime condition; a predicate `Evaluate` cannot decide
//!   is reported `Unresolved`.
//! - Nothing else at this level: `Derive` turns the rows into findings.
//!
//! Implementation detail: `Earlier` is private and used by `Fn` alone.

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

/// The first earlier domain that claims an operation without declining, with
/// its state.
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
