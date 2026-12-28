//! # LibraryMountain::Command::LanguageFeature::Support::Validation: request validation
//!
//! ## Contract
//!
//! - `ValidateLanguageFeatureRequest(request_type, uri, position) -> Result<(),
//!   String>`: requires a non-empty `uri` and a `position` JSON value whose
//!   `line` and `character` fields are present and `u64` numbers.
//! - Refuses an empty `uri`, a missing or non-`u64` `line`, and a missing or
//!   non-`u64` `character` with an error string naming `request_type`
//!   (mechanism: `Result` with `match` and `M!` guards).
//!
//! ## Limits
//!
//! - Does not parse the URI or check that the position lies inside the
//!   document.
//! - Does not reject extra fields on `position`; a non-object value is reported
//!   as a missing `line`.

/// Validates a language-feature request: a non-empty `uri` and a `position`
/// whose `line` and `character` fields are `u64` numbers.
///
/// # Errors
///
/// Returns an error string naming `request_type` when `uri` is empty, or
/// `line` or `character` is missing or not a `u64`.
pub(in crate::Command::LanguageFeature) fn ValidateLanguageFeatureRequest(
	request_type:&str,

	uri:&str,

	position:&serde_json::Value,
) -> Result<(), String> {

	if uri.is_empty() {
		return Err(format!("Empty URI for {} request", request_type));
	}

	match M!(position |> Key("line")) {
		Some(line) => {
			M!(Guard(
				line.is_u64(),

				format!("Invalid line position for {} request", request_type)
			));
		},

		None => {
			return Err(format!(
				"Missing line position for {} request",

				request_type
			));
		},
	}

	match M!(position |> Key("character")) {
		Some(character) => {
			M!(Guard(
				character.is_u64(),

				format!(
					"Invalid character position for {} request",

					request_type
				)
			));
		},

		None => {
			return Err(format!(
				"Missing character position for {} request",

				request_type
			));
		},
	}

	Ok(())
}

use serde_json;
