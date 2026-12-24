//! # Track::Syntax::Patterns: the string literals a pattern names

//!
//! ## Contract
//!
//! - `Fn(Pattern) -> Vec<String>`: the string literals one pattern names,
//!   including every case of an or-pattern and unwrapping parentheses.
//! - `MUST` return nothing for a binding, a wildcard or a non-string literal
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Only literal, or and paren patterns contribute; a range, a guard or a
//!   binding is empty rather than a placeholder.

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
