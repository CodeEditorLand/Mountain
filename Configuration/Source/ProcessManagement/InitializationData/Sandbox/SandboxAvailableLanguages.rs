//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox::SandboxAvailableLanguages: nls language labels
//!
//! ## Contract
//!
//! - `Fn(<State>) -> Value`: builds the `nls.availableLanguages` label map:
//!   English, the resolved language when it is not English, and every locale a
//!   registered localization bundle advertises
//!   (`LocalizationProvider::RegisteredLocales::Fn`), one entry per locale id.
//!
//! ## Limits
//!
//! - Labels come from `Common::Localization::Resolver::Locale_Label` (the
//!   generated `Generated::NLS::Locales` projection); unknown locales label as
//!   themselves.

/// Builds the `nls.availableLanguages` label map: English, the resolved
/// language when it is not English, and every locale a registered bundle
/// advertises.
pub(crate) fn Fn(State:&ApplicationState) -> Value {

	let Language = super::SandboxLanguage::Fn(State);

	let mut Languages = serde_json::Map::new();

	Languages.insert("en".to_string(), json!("English"));

	let mut IDs = vec![Language.clone()];

	IDs.extend(
		crate::Environment::LocalizationProvider::RegisteredLocales::Fn(
			&State.Feature.MainThread.Services,
		),
	);

	for ID in IDs {
		if ID.is_empty() || ID == "en" || Languages.contains_key(&ID) {
			continue;
		}

		Languages.insert(
			ID.clone(),

			json!(Common::Localization::Resolver::Locale_Label(&ID)),
		);
	}

	Value::Object(Languages)
}

use serde_json::{Value, json};

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
