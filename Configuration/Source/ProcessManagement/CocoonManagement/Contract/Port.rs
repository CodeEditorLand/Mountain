//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::Port: compile-time port parser
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Default>) -> u16`: parses a prewarmed `Network*Port` string
//!   into a `u16` at compile time, falling back to `Default` when absent,
//!   empty, non-numeric or above `u16::MAX`.
//!
//! ## Limits
//!
//! - Compile-time only (`const fn`); never reads the runtime environment.

/// Parses a prewarmed `Network*Port` string into a `u16` at compile time,
/// falling back to `Default` when absent, empty, non-numeric or above
/// `u16::MAX`.
pub(in super::super::super) const fn Fn(Value:Option<&str>, Default:u16) -> u16 {
	let Text = M!(Take_Some_Or(Value, Text, return Default));

	let Bytes = Text.as_bytes();

	if Bytes.is_empty() {
		return Default;
	}

	let mut Total:u32 = 0;

	let mut Index = 0;

	while Index < Bytes.len() {
		let Byte = Bytes[Index];

		if Byte < b'0' || Byte > b'9' {
			return Default;
		}

		Total = Total * 10 + (Byte - b'0') as u32;

		if Total > u16::MAX as u32 {
			return Default;
		}

		Index += 1;
	}

	Total as u16
}
