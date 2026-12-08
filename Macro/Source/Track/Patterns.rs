//! # Track::Patterns: the string literals a pattern names
//!
//! ## What this is
//!
//! The literals of one pattern, including every case of an or-pattern and
//! unwrapping parentheses.
//!
//! ## Why it exists
//!
//! A match arm can claim several methods at once - `"a" | "b" => ...` - and the
//! derivation needs each name separately, because a claim and a handler are
//! compared one method at a time.
//!
//! ## What it refuses
//!
//! - A binding pattern read as a name: only string literals are returned, so a
//!   `Some(Value)` or a wildcard contributes nothing.
//! - A guess: a non-literal pattern is empty, not a placeholder.

/// The string literals one pattern names.
pub fn Fn(Pattern:&syn::Pat) -> Vec<String> {
	match Pattern {
		syn::Pat::Lit(Each) => {
			match &Each.lit {
				syn::Lit::Str(Value) => vec![Value.value()],

				_ => Vec::new(),
			}
		},

		syn::Pat::Or(Each) => Each.cases.iter().flat_map(Fn).collect(),

		syn::Pat::Paren(Each) => Fn(&Each.pat),

		_ => Vec::new(),
	}
}
