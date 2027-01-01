//! # CreateEffectForRequest::LanguageFeatures::Support::Shapes::JSONOf: provider-outcome serialiser
//!
//! ## Contract
//!
//! - `Fn<T:Serialize>(Result<Option<T>, Common::Error::Common::ErrorCommon>) ->
//!   Result<Value, String>`: `Ok(None)` becomes `null`, `Err` becomes the
//!   effect error string.
//!
//! ## Limits
//!
//! - Serialisation failures are converted to the error string.

/// Serialises a provider outcome: `Ok(None)` becomes `null`, `Err` becomes the
/// effect error string.
pub fn Fn<T: Serialize>(
	Outcome: Result<Option<T>, Common::Error::Common::ErrorCommon>,
) -> Result<Value, String> {
	match Outcome {
		Ok(Some(Value_)) => {
			serde_json::to_value(Value_).map_err(|Error| Error.to_string())
		},

		Ok(None) => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"LanguageFeatures:NoValue",
				),
			)
		},

		Err(Error) => Err(Error.to_string()),
	}
}

use serde::Serialize;
use serde_json::Value;
