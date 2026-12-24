//! # Track::Syntax::Function: one named function in a file

//!
//! ## Contract
//!
//! - `Fn(Source, Name) -> Option<&syn::ItemFn>`: the first top-level `fn` in
//!   the file whose identifier is `Name`.
//! - Refuses a missing name by returning `None` (mechanism: `Option`).
//! - `MUST` look the function up by name, not by position.
//! - Domain leaves name their entry points `Fn` (`Matches::Fn`,
//!   `CreateEffect::Fn`); the reader stays name-agnostic.
//!
//! ## Limits
//!
//! - Free functions only: an impl method is not found (mechanism: scans
//!   `syn::Item::Fn`).

/// One named function in a file.
pub fn Fn<'a>(Source:&'a syn::File, Name:&str) -> Option<&'a syn::ItemFn> {
	for Each in &Source.items {
		let syn::Item::Fn(Value) = Each else {
			continue;
		};

		match Value.sig.ident.to_string() == Name {
			true => return Some(Value),

			false => {},
		}
	}

	None
}
