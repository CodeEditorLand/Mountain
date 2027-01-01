//! # Track::Predicate::Exact::Collect: collect the string literals one form mentions.

/// Collect the string literals one form mentions, wherever they sit.
///
/// Implementation detail: `Collect` is private and used by `Fn` alone.
pub(crate) fn Fn(Form: &Predicate, Names: &mut Vec<String>) {
	match Form {
		Predicate::Exact(Text) => {
			match Names.iter().any(|Each| Each == Text) {
				true => {},

				false => Names.push(Text.clone()),
			}
		},

		Predicate::All(Each) | Predicate::Any(Each) => {
			for One in Each {
				Fn(One, Names);
			}
		},

		Predicate::Not(One) => Fn(One, Names),

		Predicate::Prefix(_) | Predicate::Suffix(_) => {},

		Predicate::Unsupported(_) => {},
	}
}

use super::super::Enum::TrackPredicateType as Predicate;
