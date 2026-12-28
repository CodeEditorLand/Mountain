//! # CreateEffectForRequest::Diagnostics::URI::URIComponentsOf: tagged URI components builder
//!
//! ## Contract
//!
//! - `Fn(&str) -> Value`: builds tagged URI components from a stored URI key,
//!   preserving query and fragment (unlike `parse::Fn`, which keeps them inside
//!   `path`).
//!
//! ## Limits
//!
//! - Falls back to `URI::parse::Fn` for an unparseable URL.

/// Builds tagged URI components from a stored URI key, preserving query and
/// fragment (unlike `parse::Fn`, which keeps them inside `path`).
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Editor::Diagnostics) fn Fn(
	URIKey:&str,
) -> Value {

	match url::Url::parse(URIKey) {
		Ok(URL) => {
			crate::VSCode::base::common::uri::URI::toJSON::Fn(json!({
				"authority": URL.authority(),
				"fragment": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.fragment().unwrap_or("")
				),
				"path": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.path()
				),
				"query": crate::VSCode::base::common::uri::URI::percentDecode::Fn(
					URL.query().unwrap_or("")
				),
				"scheme": URL.scheme(),
			}))
		},

		Err(_) => crate::VSCode::base::common::uri::URI::parse::Fn(URIKey),
	}
}

use serde_json::{Value, json};
