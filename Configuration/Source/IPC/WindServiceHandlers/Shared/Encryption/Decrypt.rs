//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Decrypt: `encryption:decrypt` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: base64-decodes `Arguments[0]`,
//!   splits the 12-byte nonce, opens the AES-256-GCM blob and answers the
//!   plaintext string.
//! - `MUST` answer `""` for empty input, bad base64, a blob under 28 bytes, an
//!   invalid key or a failed open.
//! - Refuses key-derivation failure with `"encryption:decrypt unavailable -
//!   ..."` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Non-UTF-8 plaintext is decoded lossily rather than rejected.
//! - Callers cannot distinguish a corrupt blob from an empty secret.

/// Decrypts the base64 AES-256-GCM value at `Arguments[0]` and answers the
/// plaintext, or `""` when it cannot be opened.
///
/// # Errors
///
/// Returns an error string when the machine key cannot be derived.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Ciphertext = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Ciphertext.is_empty() {
		return Ok(json!(""));
	}

	let Blob = M!(Take_Ok(B64.decode(&Ciphertext), B, _, {
		dev_log!(
			"encryption",

			"warn: encryption:decrypt invalid base64 - returning empty"
		);

		return Ok(json!(""));
	}));

	// Minimum: 12 (nonce) + 16 (GCM tag) = 28 bytes
	if Blob.len() < 28 {
		dev_log!(
			"encryption",

			"warn: encryption:decrypt blob too short ({} bytes)",

			Blob.len()
		);

		return Ok(json!(""));
	}

	let KeyBytes = DeriveKey()
		.map_err(|E| format!("encryption:decrypt unavailable - {E}"))?;

	let Key = LessSafeKey::new(M!(Take_Ok_Or(
		UnboundKey::new(&AES_256_GCM, &KeyBytes),

		K,

		_,

		return Ok(json!(""))
	)));

	let NonceVal = Nonce::assume_unique_for_key({
		let Eliminated:[u8; 12] = M!(Take_Ok_Or(
			Blob[..12].try_into(),

			Bytes,

			_,

			return Ok(json!(""))
		));

		Eliminated
	});

	let mut Data = Blob[12..].to_vec();

	match Key.open_in_place(NonceVal, Aad::empty(), &mut Data) {
		Ok(Plaintext) => {
			let S = String::from_utf8_lossy(Plaintext).into_owned();

			dev_log!("encryption", "encryption:decrypt ok ({} bytes)", S.len());

			Ok(json!(S))
		},

		Err(_) => {
			dev_log!(
				"encryption",

				"warn: encryption:decrypt open_in_place failed (wrong key or \
				 corrupt)"
			);

			Ok(json!(""))
		},
	}
}

use base64::{Engine, engine::general_purpose::STANDARD as B64};

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};

use serde_json::{Value, json};

use crate::dev_log;

use super::Key::Dispatch::Fn::Fn as DeriveKey;
