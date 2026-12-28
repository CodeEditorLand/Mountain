//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::UpdateValue::NotifySavedConfiguration: fn
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <PreviousText>, <TargetArgument>)`: after a successful
//!   write/rename of the user `settings.json`, computes the dotted keys whose
//!   values differ between `PreviousText` and the current file, clears the
//!   settings parse cache, re-merges the live configuration, emits
//!   `sky://configuration/changed` and sends Cocoon `configuration.changed`
//!   with the full snapshot and changed keys so the extension host fires
//!   `onDidChangeConfiguration` (the CSS language server re-reads `css.lint.*`
//!   and republishes diagnostics with the new severity).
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
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	PreviousText:&str,

	TargetArgument:&Value,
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

	let Old = KeysOf(PreviousText);

	let New = KeysOf(&CurrentText);

	let mut Keys:Vec<String> = New
		.keys()
		.filter(|Key| Old.get(*Key) != New.get(*Key))
		.cloned()
		.collect();

	for Key in Old.keys() {
		if !New.contains_key(Key) {
			Keys.push(Key.clone());
		}
	}

	if Keys.is_empty() {
		return;
	}

	Keys.sort();

	Keys.dedup();

	crate::Environment::ConfigurationProvider::Loading::State::ClearSettingsFileCache::Fn();

	if crate::Environment::ConfigurationProvider::Loading::Load::Fn::Fn(
		Environment,
	)
	.await
	.is_err()
	{
		return;
	}

	super::EmitSkyConfigurationChanged::Fn(Environment, &Keys[0]);

	crate::ProcessManagement::InitializationData::Configuration::SendCocoonConfigurationChanged::Fn(
		Environment,

		Keys,

		json!([]),
	)
	.await;
}

/// Flattens one JSONC document into dotted leaf key -> serialized value.
fn KeysOf(Text:&str) -> BTreeMap<String, String> {
	let Clean =
		crate::Environment::Runtime::DebugProvider::StartDebugging::StripJSONC::Fn(
			Text,
		);

	let Parsed:Value = serde_json::from_str(&Clean).unwrap_or(Value::Null);

	let mut Out = BTreeMap::new();

	if Parsed.is_object() {
		Flatten(&Parsed, "", &mut Out);
	}

	Out
}

/// Inserts every leaf of `Value` under its dotted path.
fn Flatten(Value:&Value, Prefix:&str, Out:&mut BTreeMap<String, String>) {
	match Value {
		Value::Object(Map) => {
			if Map.is_empty() && !Prefix.is_empty() {
				Out.insert(Prefix.to_string(), "{}".to_string());

				return;
			}

			for (Key, Each) in Map {
				let Next = if Prefix.is_empty() {
					Key.clone()
				} else {
					format!("{}.{}", Prefix, Key)
				};

				Flatten(Each, &Next, Out);
			}
		},

		Other => {
			if !Prefix.is_empty() {
				Out.insert(Prefix.to_string(), Other.to_string());
			}
		},
	}
}

use std::collections::BTreeMap;

use serde_json::{Value, json};
