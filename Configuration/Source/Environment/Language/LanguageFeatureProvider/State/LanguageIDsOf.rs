//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::LanguageIDsOf: leaf

/// Returns the known language ids from one scanned-extension collection: the
/// builtin baseline plus every `contributes.languages[].id`, sorted and
/// deduplicated.
pub(crate) fn Fn(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct,
) -> Vec<String> {

	let mut Languages:Vec<String> =
		BuiltinLanguageIDs.iter().map(|Text| (*Text).to_string()).collect();

	for (_, Extension) in
		Scanned.ScannedExtensions.range_cloned::<String, _>(..)

	{
		if let Some(Contributed) = Extension
			.Contributes
			.as_ref()
			.and_then(|Contributes| Contributes.get("languages"))
			.and_then(Value::as_array)

		{
			for Entry in Contributed {
				if let Some(ID) = Entry.get("id").and_then(Value::as_str) {
					Languages.push(ID.to_string());
				}
			}
		}
	}

	Languages.sort();

	Languages.dedup();

	Languages
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			LanguageStatusItem,
			Location,
			Position,
			ProviderType,
			SyntaxHighlighting,
			TextEdit,
		},
		Registry,
		Registry::Trait as _,
	},
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Emitter;

use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use super::BuiltinLanguageIDs::Const as BuiltinLanguageIDs;
