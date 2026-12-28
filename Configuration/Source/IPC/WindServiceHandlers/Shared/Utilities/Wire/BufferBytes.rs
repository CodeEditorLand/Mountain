//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Wire::BufferBytes: file content bytes
//!
//! ## Contract
//!
//! - `Fn(Content:&Value) -> Result<Vec<u8>, String>`: decodes a file-write
//!   payload into bytes: a plain string (UTF-8), an array of byte numbers, `{
//!   buffer: [u8...] }` or `{ buffer: "<base64>" }`; falls back to the JSON
//!   serialisation of an object without `buffer`; refuses anything else with
//!   `"File content must be a string or VSBuffer"`.
//!
//! ## Limits
//!
//! - Does not stream; the whole payload is materialised in memory.
//!
//! Because: the native `file:write` handler and the Shim `NativeBus`
//! `file:write` handler accept the same wire shapes from VS Code; one decoder
//! keeps the accepted shapes in one place.

/// Decode a file-write payload into bytes.
///
/// # Errors
///
/// Returns a message when the payload is neither a string, a byte array nor a
/// `{ buffer }` object.
pub fn Fn(Content:&Value) -> Result<Vec<u8>, String> {

	if let Some(S) = Content.as_str() {
		return Ok(S.as_bytes().to_vec());
	}

	if let Some(Arr) = Content.as_array() {
		return Ok(Arr
			.iter()
			.filter_map(|V| V.as_u64().map(|N| N as u8))
			.collect());
	}

	if let Some(Obj) = Content.as_object() {
		return match Obj.get("buffer") {
			Some(Buffer) => {
				match Buffer.as_array() {
					Some(Arr) => {
						Ok(Arr
							.iter()
							.filter_map(|V| V.as_u64().map(|N| N as u8))
							.collect())
					},

					None => {
						match Buffer.as_str() {
							Some(S) => {
								Ok(base64::engine::general_purpose::STANDARD
									.decode(S)
									.unwrap_or_else(|_| S.as_bytes().to_vec()))
							},

							None => {
								Err("Unsupported buffer format".to_string())
							},
						}
					},
				}
			},

			None => {
				Ok(serde_json::to_string(Content)
					.unwrap_or_default()
					.into_bytes())
			},
		};
	}

	Err("File content must be a string or VSBuffer".to_string())
}

use base64::Engine as _;

use serde_json::Value;
