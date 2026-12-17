//! # Mountain::IPC::WindServiceHandlers::Encryption::Decrypt
//!
//! ## What this is
//!
//! Wire method `encryption:decrypt(value) -> string`: reverses
//! `encryption:encrypt` — base64-decodes, splits the 12-byte nonce, decrypts
//! AES-256-GCM and returns the plaintext.
//!
//! ## What it refuses
//!
//! - Empty input, bad base64, blobs under 28 bytes, key/open failures: empty
//!   string so the workbench treats a corrupt blob as "no stored secret".

use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use serde_json::{Value, json};

use crate::dev_log;
use super::Key::Fn as DeriveKey;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Ciphertext = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Ciphertext.is_empty() {
		return Ok(json!(""));
	}

	let Blob = match B64.decode(&Ciphertext) {
		Ok(B) => B,

		Err(_) => {
			dev_log!(
				"encryption",
				"warn: encryption:decrypt invalid base64 - returning empty"
			);

			return Ok(json!(""));
		},
	};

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

	let UnboundK = match UnboundKey::new(&AES_256_GCM, &KeyBytes) {
		Ok(K) => K,

		Err(_) => return Ok(json!("")),
	};

	let Key = LessSafeKey::new(UnboundK);

	let NonceBytes:[u8; 12] = match Blob[..12].try_into() {
		Ok(Bytes) => Bytes,

		Err(_) => return Ok(json!("")),
	};

	let NonceVal = Nonce::assume_unique_for_key(NonceBytes);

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
