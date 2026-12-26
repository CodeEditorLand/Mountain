//! # LibraryMountain::Binary::Host::DeepLink::Register::IsScheme: scheme name predicate
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: true when the value starts with an ASCII letter and
//!   continues with ASCII alphanumerics or `+`, `-`, `.`.
//!
//! ## Limits
//!
//! - Grammar check only; does not verify OS support.

/// Whether `Value` is a valid URI scheme name.
pub(super) fn Fn(Value:&str) -> bool {

	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() => {},

		_ => return false,
	}

	Chars.all(|Each| {
		Each.is_ascii_alphanumeric() || matches!(Each, '+' | '-' | '.')
	})
}
