//! # Track::Pipeline::Generate::Form: one predicate as a Rust value.

/// One predicate as a compact Rust value expression.
pub(crate) fn Fn(Value:&Predicate) -> String {
	let Path = "crate::Track::Predicate::Enum";

	match Value {
		Predicate::Exact(Text) => {
			format!("{Path}::Exact(String::from({}))", Rust_Str(Text))
		},

		Predicate::Prefix(Text) => {
			format!("{Path}::Prefix(String::from({}))", Rust_Str(Text))
		},

		Predicate::Suffix(Text) => {
			format!("{Path}::Suffix(String::from({}))", Rust_Str(Text))
		},

		Predicate::All(Each) => {
			let Each:Vec<String> = Each.iter().map(Fn).collect();

			format!("{Path}::All(vec![{}])", Each.join(","))
		},

		Predicate::Any(Each) => {
			let Each:Vec<String> = Each.iter().map(Fn).collect();

			format!("{Path}::Any(vec![{}])", Each.join(","))
		},

		Predicate::Not(One) => {
			format!("{Path}::Not(Box::new({}))", Fn(One))
		},

		Predicate::Unsupported(Text) => {
			format!("{Path}::Unsupported(String::from({}))", Rust_Str(Text))
		},
	}
}

fn Rust_Str(Text:&str) -> String { format!("{Text:?}") }

use crate::Track::Predicate::Enum::TrackPredicateType as Predicate;
