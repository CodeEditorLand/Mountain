//! # Mountain::Command::LanguageFeature::Validation
//!
//! ## What this is
//!
//! Validates language-feature request parameters: non-empty URI and integer
//! `line`/`character` fields on the position object.
//!
//! ## What it refuses
//!
//! - Empty URI, missing or non-integer line/character: error strings naming the
//!   request type.

use serde_json;

/// Validates language feature request parameters.
pub(super) fn validate_language_feature_request(
	request_type:&str,

	uri:&str,

	position:&serde_json::Value,
) -> Result<(), String> {
	if uri.is_empty() {
		return Err(format!("Empty URI for {} request", request_type));
	}

	// Validate position format
	match M!(position |> Key("line")) {
		Some(line) => {
			if !line.is_u64() {
				return Err(format!(
					"Invalid line position for {} request",
					request_type
				));
			}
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
			if !character.is_u64() {
				return Err(format!(
					"Invalid character position for {} request",
					request_type
				));
			}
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
