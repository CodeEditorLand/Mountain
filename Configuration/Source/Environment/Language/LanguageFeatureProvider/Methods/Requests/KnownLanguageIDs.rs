//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Methods::Requests::KnownLanguageIDs: leaf

impl MountainEnvironment {

	/// Returns the known language ids: the builtin baseline merged with every
	/// scanned extension's `contributes.languages[].id`, sorted and
	/// deduplicated.
	pub(crate) fn KnownLanguageIDs(&self) -> Vec<String> {
		LanguageIDsOf(&self.ApplicationState.Extension.ScannedExtensions)
	}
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
		Registry::ContractRegistryTrait as _,
	},
};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Emitter;

use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use super::super::super::State::LanguageIDsOf::Fn as LanguageIDsOf;
