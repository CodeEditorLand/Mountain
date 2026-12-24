//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Checksum: checksum channel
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

pub mod Digest;

pub mod Route;

#[cfg(test)]
mod Test {

	#[test]
	fn Checksum_Returns_Sha256_Hex() {
		assert_eq!(
			Digest("abc"),
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		);

		assert_eq!(
			Route("checksum:checksum", &[json!("abc")])
				.expect("checksum arm")
				.expect("checksum ok"),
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

	use serde_json::json;

	use super::{
	Digest::Fn as Digest,
	Route::Fn as Route,
};
}
