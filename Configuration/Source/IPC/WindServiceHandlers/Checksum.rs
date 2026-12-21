//! # Mountain::IPC::WindServiceHandlers::Checksum: checksum channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `checksum:checksum` with the lowercase hex SHA-256 of the string argument
//!   (`Err("checksum: argument 0 must be a string")` otherwise); unknown
//!   `checksum:*` commands return `None`.
//! - `Digest(Text) -> String`: lowercase hex SHA-256 (inline-tested against the
//!   FIPS 180-4 `"abc"` vector).
//!
//! ## Limits
//!
//! - Hashes UTF-8 bytes of the string argument only; object/array arguments are
//!   refused, not serialised.
//! - Does not stream large inputs: the whole argument is in memory already.

use serde_json::Value;
use sha2::{Digest as _, Sha256};

/// Lowercase hex SHA-256 of `Text`.
pub fn Digest(Text:&str) -> String {
	hex::encode(Sha256::digest(Text.as_bytes()))
}

/// Dispatches one `checksum:*` command, or `None` for an unknown command.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	if Command != "checksum:checksum" {
		return None;
	}

	Some(
		super::Arguments::Text(Arguments, 0, "checksum")
			.map(|Text| Value::String(Digest(&Text))),
	)
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn Checksum_Returns_Sha256_Hex() {
		assert_eq!(
			Digest("abc"),
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		);

		let Value_ = Route("checksum:checksum", &[json!("abc")])
			.expect("checksum arm")
			.expect("checksum ok");

		assert_eq!(
			Value_,
			json!(
				"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
			)
		);

		assert!(
			Route("checksum:checksum", &[json!(42)])
				.expect("checksum arm")
				.is_err()
		);

		assert!(Route("checksum:unknown", &[]).is_none());
	}
}
