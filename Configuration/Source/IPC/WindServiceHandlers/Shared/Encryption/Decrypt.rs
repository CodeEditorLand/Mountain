//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Decrypt: `encryption:decrypt` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: base64-decodes `Arguments[0]`,
//!   splits the 12-byte nonce, opens the AES-256-GCM blob and answers the
//!   plaintext string.
//! - `MUST` answer `""` for empty input.
//! - Refuses bad base64, a blob under 28 bytes, an invalid key and a failed
//!   open with formatted error strings (mechanism: `Result` via `map_err`),
//!   matching upstream `EncryptionMainService.decrypt` throwing on malformed
//!   or corrupt values so callers can distinguish a corrupt secret from an
//!   empty one.
//! - Refuses key-derivation failure with `"encryption:decrypt unavailable -
//!   ..."` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Non-UTF-8 plaintext is decoded lossily rather than rejected.
//! - Empty input still answers `""` as Mountain's sentinel; upstream throws
//!   on an empty encrypted string because it is not a JSON blob.

/// Decrypts the base64 AES-256-GCM value at `Arguments[0]` and answers the
/// plaintext; empty input answers `""`.
///
/// # Errors
///
/// Returns an error string when the value is malformed or cannot be opened, or
/// when the machine key cannot be derived.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Ciphertext = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Ciphertext.is_empty() {
		return Ok(json!(""));
	}

	let Blob = B64.decode(&Ciphertext).map_err(|Error| {
		dev_log!(
			"encryption",

			"warn: encryption:decrypt invalid base64: {}",

			Error
		);

		format!("encryption:decrypt invalid base64: {Error}")
	})?;

	// Minimum: 12 (nonce) + 16 (GCM tag) = 28 bytes
	if Blob.len() < 28 {
		dev_log!(
			"encryption",

			"warn: encryption:decrypt blob too short ({} bytes)",

			Blob.len()
		);

		return Err(format!(
			"encryption:decrypt blob too short ({} bytes)",

			Blob.len()
		));
	}

	let KeyBytes = DeriveKey()
		.map_err(|E| format!("encryption:decrypt unavailable - {E}"))?;

	let Key = LessSafeKey::new(
		UnboundKey::new(&AES_256_GCM, &KeyBytes)
			.map_err(|Error| format!("encryption:decrypt invalid key: {Error:?}"))?,
	);

	let NonceVal = Nonce::assume_unique_for_key({
		let Eliminated:[u8; 12] = Blob[..12]
			.try_into()
			.map_err(|_| String::from("encryption:decrypt invalid nonce"))?;

		Eliminated
	});

	let mut Data = Blob[12..].to_vec();

	match Key.open_in_place(NonceVal, Aad::empty(), &mut Data) {
		Ok(Plaintext) => {
			let S = String::from_utf8_lossy(Plaintext).into_owned();

			dev_log!("encryption", "encryption:decrypt ok ({} bytes)", S.len());

			Ok(json!(S))
		},

		Err(Error) => {
			dev_log!(
				"encryption",

				"warn: encryption:decrypt open_in_place failed (wrong key or \
				 corrupt): {:?}",
				Error
			);

			Err(String::from("encryption:decrypt failed to open"))
		},
	}
}

use base64::{Engine, engine::general_purpose::STANDARD as B64};

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};

use serde_json::{Value, json};

use crate::dev_log;

use super::Key::Dispatch::Fn::Fn as DeriveKey;
