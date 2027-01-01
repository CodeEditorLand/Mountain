//! # Track::Predicate::Forms::Claim::ClaimForm: the predicate one EffectClaims lookup states for Domain.

/// The predicate one `EffectClaims` lookup states for `Domain`.
///
/// `ExactOnly` is the `Claims` lookup, which the generated table defines as the
/// exact methods only; `Matches` reads every row kind.
pub(crate) fn Fn(Domain: &str, Table: &Table, ExactOnly: bool) -> Predicate {
	let Some(Rows) = Table.get(Domain) else {
		return Predicate::Any(Vec::new());
	};

	let mut Forms: Vec<Predicate> = Vec::new();

	for (Method, Kind) in Rows {
		if ExactOnly && Kind.as_str() != "Exact" {
			continue;
		}

		match Kind.as_str() {
			"Exact" => Forms.push(Predicate::Exact(Method.clone())),

			"Prefix" => Forms.push(Predicate::Prefix(Method.clone())),

			"Suffix" => Forms.push(Predicate::Suffix(Method.clone())),

			"Gate" => {
				return Predicate::Unsupported(format!(
					"EffectClaims::Gate({Domain})"
				));
			},

			Other => {
				return Predicate::Unsupported(format!(
					"EffectClaims::{Other}({Domain})"
				));
			},
		}
	}

	Predicate::Any(Forms)
}

use crate::Track::Declaration::Claims::Table::ClaimsTable as Table;
use super::super::super::Enum::TrackPredicateType as Predicate;
