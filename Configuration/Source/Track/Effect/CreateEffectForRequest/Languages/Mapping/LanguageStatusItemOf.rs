//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Mapping::LanguageStatusItemOf: language status item mapper
//!
//! ## Contract
//!
//! - `Fn(&Value) -> LanguageStatusItem::DTOLanguageStatusItem`: maps the
//!   extension host's `ILanguageStatusDTO` shape onto the common language
//!   status item DTO.
//!
//! ## Limits
//!
//! - Missing fields fall back to empty/default values; `severity` defaults to
//!   Information.

/// Maps the extension host's `ILanguageStatusDTO` shape onto the common
/// language status item DTO.
///
/// The ext host serialises the item text as `label` and sends the VS Code
/// `Severity` discriminant (1 Information, 2 Warning, 3 Error).
pub(crate) fn Fn(Status: &Value) -> LanguageStatusItem::DTOLanguageStatusItem {
	let Severity = match Status.get("severity").and_then(Value::as_u64) {
		Some(3) => LanguageStatusItem::LanguageStatusSeverity::LanguageStatusItemLanguageStatusSeverity::Error,

		Some(2) => LanguageStatusItem::LanguageStatusSeverity::LanguageStatusItemLanguageStatusSeverity::Warning,

		_ => LanguageStatusItem::LanguageStatusSeverity::LanguageStatusItemLanguageStatusSeverity::Information,
	};

	LanguageStatusItem::DTOLanguageStatusItem {
		AccessibilityInformation: Status
			.get("accessibilityInformation")
			.or_else(|| Status.get("accessibilityInfo"))
			.filter(|Value_| !Value_.is_null())
			.cloned(),

		Busy: Status.get("busy").and_then(Value::as_bool).unwrap_or(false),

		Command: Status
			.get("command")
			.filter(|Value_| !Value_.is_null())
			.cloned(),

		Detail: Status
			.get("detail")
			.and_then(Value::as_str)
			.map(str::to_string),

		ID: Status.get("id").and_then(Value::as_str).unwrap_or("").to_string(),

		Name: Status.get("name").and_then(Value::as_str).map(str::to_string),

		Selector: Status.get("selector").cloned().unwrap_or(Value::Null),

		Severity,

		Text: Status
			.get("text")
			.or_else(|| Status.get("label"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),
	}
}

use Common::LanguageFeature::DTO::LanguageStatusItem;
use serde_json::Value;
