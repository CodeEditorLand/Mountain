//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Values::VerifyChatBinaryParts: chat binary envelope guard

/// Verifies the binary envelope of chat messages and response parts before
/// Mountain stores or forwards them.
///
/// The Cocoon `Relay` encodes every `VSBuffer` as `{ "buffer": "<base64>" }`
/// and may wrap a list in a `buffers` array of base64 strings. This guard walks
/// the value and requires each such string to decode as standard base64, so a
/// malformed envelope is refused at the Mountain boundary with the JSON path
/// of the bad buffer instead of reaching the ext-host revival walk. Plain
/// values without buffer markers pass unchanged.
pub(in super::super) fn Fn(Raw:&Value, Path:&str) -> Result<(), String> {

	match Raw {
		Value::Array(Items) => {
			for (Index, Item) in Items.iter().enumerate() {
				Fn(Item, &format!("{}[{}]", Path, Index))?;
			}
		},

		Value::Object(Object) => {
			if let Some(Value::String(Encoded)) = Object.get("buffer") {
				STANDARD.decode(Encoded).map_err(|Error| {
					format!("{}: invalid base64 buffer: {}", Path, Error)
				})?;
			}

			if let Some(Value::Array(Buffers)) = Object.get("buffers") {
				for (Index, Buffer) in Buffers.iter().enumerate() {
					if let Value::String(Encoded) = Buffer {
						STANDARD.decode(Encoded).map_err(|Error| {
							format!(
								"{}[{}]: invalid base64 buffer: {}",

								Path, Index, Error
							)
						})?;
					}
				}
			}

			for (Key, Field) in Object {
				Fn(Field, &format!("{}.{}", Path, Key))?;
			}
		},

		_ => {},
	}

	Ok(())
}

use base64::{Engine as _, engine::general_purpose::STANDARD};

use serde_json::Value;
