//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::NotifySavedConfiguration: reloads configuration after a saved user settings file and notifies Sky and Cocoon
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <PreviousText>, <TargetArgument>)`: after a successful
//!   write/rename of the user `settings.json`, parses the previous and current
//!   text and asks `Runtime::ChangedKeys::Fn` for the sorted dotted keys whose
//!   values differ, then hands them to the shared
//!   `PublishConfigurationChange::ReloadAndPublish` pipeline (clears the
//!   settings parse cache, re-merges the live configuration, emits
//!   `sky://configuration/changed` and sends Cocoon `configuration.changed`
//!   with the full snapshot and changed keys) so the extension host fires
//!   `onDidChangeConfiguration`.
//! - Returns without notifying when the target text is unchanged, no key
//!   changed, or the re-merge fails.
//!
//! ## Limits
//!
//! - Callers pass only targets already accepted by `CaptureSavedConfiguration`;
//!   workspace and folder settings keep the renderer relay.
//! - The key list is derived from flattened JSONC leaves; language-override
//!   blocks (`[css]`) are reported under their bracketed path.

/// Reloads configuration after a saved user settings file and notifies Sky and
/// Cocoon.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	PreviousText: &str,

	TargetArgument: &Value,
) {
	let Ok(TargetPath) = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		TargetArgument,
	) else {
		return;
	};

	let Ok(CurrentText) = tokio::fs::read_to_string(&TargetPath).await else {
		return;
	};

	if CurrentText == PreviousText {
		return;
	}

	let Old = Parse(PreviousText);

	let New = Parse(&CurrentText);

	let Keys = super::super::Runtime::ChangedKeys::Fn(&Old, &New);

	if Keys.is_empty() {
		return;
	}

	// Saved-file mutations share the one notification pipeline with provider
	// writes so whole-file, rename and buffered descriptor saves cannot drift.
	super::PublishConfigurationChange::ReloadAndPublish(
		Environment,
		super::super::Runtime::Change::Change::FromKeys(Keys),
	)
	.await;
}

/// Parses one settings document, stripping JSONC comments first; malformed
/// text yields `Null` so the key diff treats it as an empty document.
fn Parse(Text: &str) -> Value {
	serde_json::from_str(&crate::Environment::Runtime::DebugProvider::StartDebugging::StripJSONC::Fn(
			Text,
		)).unwrap_or(Value::Null)
}

use serde_json::Value;
