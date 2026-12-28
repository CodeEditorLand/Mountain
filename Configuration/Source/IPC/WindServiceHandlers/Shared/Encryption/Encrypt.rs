//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Encrypt: `encryption:encrypt` handler
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: encrypts the string at
//!   `Arguments[0]` with AES-256-GCM and answers base64 `<12-byte
//!   nonce><ciphertext+tag>`.
//! - `MUST` answer `""` for empty input.
//! - Refuses key derivation, key construction, RNG and seal failures with
//!   formatted error strings (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - A fresh random nonce is used per call; ciphertext is not deterministic.
//! - Does not authenticate associated data (AAD is empty).

/// Encrypts the plaintext at `Arguments[0]` and answers a base64
/// nonce-prefixed AES-256-GCM blob, or `""` for empty input.
///
/// # Errors
///
/// Returns an error string when the key cannot be derived, the key cannot be
/// created, the RNG fails or sealing fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Plaintext = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if Plaintext.is_empty() {
		return Ok(json!(""));
	}

	let KeyBytes = DeriveKey()
		.map_err(|E| format!("encryption:encrypt unavailable - {E}"))?;

	let Key = LessSafeKey::new(
		UnboundKey::new(&AES_256_GCM, &KeyBytes)
			.map_err(|E| format!("encrypt key: {E:?}"))?,
	);

	let mut NonceBytes = [0u8; 12];

	SystemRandom::new()
		.fill(&mut NonceBytes)
		.map_err(|E| format!("encrypt rng: {E:?}"))?;

	let NonceVal = Nonce::assume_unique_for_key(NonceBytes);

	let mut Data = Plaintext.into_bytes();

	Key.seal_in_place_append_tag(NonceVal, Aad::empty(), &mut Data)
		.map_err(|E| format!("encrypt seal: {E:?}"))?;

	let mut Out = NonceBytes.to_vec();

	Out.extend_from_slice(&Data);

	dev_log!(
		"encryption",

		"encryption:encrypt {} bytes → {} bytes",

		Out.len() - 12 - 16,

		Out.len()
	);

	Ok(json!(B64.encode(&Out)))
}

use base64::{Engine, engine::general_purpose::STANDARD as B64};

use ring::{
	aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey},
	rand::{SecureRandom, SystemRandom},
};

use serde_json::{Value, json};

use crate::dev_log;

use super::Key::Dispatch::Fn::Fn as DeriveKey;
