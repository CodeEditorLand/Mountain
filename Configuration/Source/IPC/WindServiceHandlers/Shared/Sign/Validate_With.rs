//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Sign::Validate_With: verify a signature
//!

use super::Constant_Time_Equal;
use super::Sign_With;

/// Verifies `Signature` against `Value` under `Key`, in either argument order.
pub fn Fn(Key:&[u8], Value:&str, Signature:&str) -> bool {
	if Constant_Time_Equal::Fn(
		Sign_With::Fn(Key, Value).as_bytes(),
		Signature.as_bytes(),
	) {
		return true;
	}

	let Swapped = Sign_With::Fn(Key, Signature);

	Constant_Time_Equal::Fn(Swapped.as_bytes(), Value.as_bytes())
}
