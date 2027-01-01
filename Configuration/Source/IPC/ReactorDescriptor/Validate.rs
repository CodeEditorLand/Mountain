//! # ReactorDescriptor::Validate: compile-time descriptor row invariants
//!
//! ## Contract
//!
//! - `Non_Empty`, `Bytes_Equal`, `Bytes_Less`, `Dotted_Wire_Equals` are the
//!   shared byte-wise string predicates for const descriptor validation.
//! - `Capability_Valid(Channel, Capability)`: the capability id equals the
//!   channel wire with `:` spelled as `.`.
//! - `Args_Valid(Args)`: non-empty unique names, positional sources numbered in
//!   declaration order, non-empty named/field keys at the argument's own index,
//!   and no required argument after an optional one.
//!
//! ## Limits
//!
//! - Pure `const fn` checks over descriptor metadata; no handler behavior or
//!   argument decoding is validated here.

use super::{ArgSource, ArgSpec};

/// Whether `Text` is non-empty.
pub const fn Non_Empty(Text: &str) -> bool { Text.len() > 0 }

/// Whether `Left` and `Right` are byte-identical.
pub const fn Bytes_Equal(Left: &str, Right: &str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	if Left.len() != Right.len() {
		return false;
	}

	let mut Index = 0;

	while Index < Left.len() {
		if Left[Index] != Right[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether `Left` is byte-wise less than `Right`, the same order as
/// `str::cmp` for UTF-8 text.
pub const fn Bytes_Less(Left: &str, Right: &str) -> bool {
	let Left = Left.as_bytes();

	let Right = Right.as_bytes();

	let Shared = match Left.len() < Right.len() {
		true => Left.len(),

		false => Right.len(),
	};

	let mut Index = 0;

	while Index < Shared {
		if Left[Index] != Right[Index] {
			return Left[Index] < Right[Index];
		}

		Index += 1;
	}

	Left.len() < Right.len()
}

/// Whether `Capability` equals the channel wire with `:` spelled as `.`.
pub const fn Dotted_Wire_Equals(Wire: &str, Capability: &str) -> bool {
	let Wire = Wire.as_bytes();

	let Capability = Capability.as_bytes();

	if Wire.len() != Capability.len() {
		return false;
	}

	let mut Index = 0;

	while Index < Wire.len() {
		if (match Wire[Index] {
			b':' => b'.',

			Other => Other,
		}) != Capability[Index]
		{
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether `Capability` follows the domain capability naming policy for
/// `Channel`: `<namespace>.<verb>`, the channel wire with `:` spelled as `.`.
pub const fn Capability_Valid(
	Channel: Common::IPC::Channel::Enum,

	Capability: &str,
) -> bool {
	Dotted_Wire_Equals(Channel.AsStr(), Capability)
}

/// Whether the declared argument specs satisfy the table's structural policy.
pub const fn Args_Valid(Args: &[ArgSpec::ArgumentSpec]) -> bool {
	let mut Index = 0;

	let mut Optional_Seen = false;

	while Index < Args.len() {
		let Argument = &Args[Index];

		if !Non_Empty(Argument.name) {
			return false;
		}

		let mut Earlier = 0;

		while Earlier < Index {
			if Bytes_Equal(Args[Earlier].name, Argument.name) {
				return false;
			}

			Earlier += 1;
		}

		match Argument.source {
			ArgSource::ArgumentSource::Positional(Position) => {
				if Position != Index {
					return false;
				}
			},

			ArgSource::ArgumentSource::Named(Key) => {
				if !Non_Empty(Key) {
					return false;
				}
			},

			ArgSource::ArgumentSource::Field { index, key } => {
				if index != Index || !Non_Empty(key) {
					return false;
				}
			},
		}

		if Argument.required {
			if Optional_Seen {
				return false;
			}
		} else {
			Optional_Seen = true;
		}

		Index += 1;
	}

	true
}
