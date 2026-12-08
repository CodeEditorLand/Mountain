//! # Track::Function: one named function in a file
//!
//! ## What this is
//!
//! The first `fn` whose identifier matches the requested name.
//!
//! ## Why it exists
//!
//! `Matches` and `CreateEffect` are the two functions every domain module
//! exports, and `Fn` is the dispatcher's entry. The names are fixed by the
//! `Try!` macro, so the reader looks them up by name rather than by position.
//!
//! ## What it refuses
//!
//! - A positional guess: a module with the functions in a different order reads
//!   the same.
//! - A hidden miss: the caller reports the missing name; this function only
//!   answers `None`.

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
