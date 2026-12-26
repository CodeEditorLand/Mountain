//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox::SandboxAvailableLanguages: nls language labels
//!
//! ## Contract
//!
//! - `Fn(<State>) -> Value`: builds the `nls.availableLanguages` label map:
//!   English plus the resolved language when it is not English.
//!
//! ## Limits
//!
//! - Labels come from `LocalizationProvider::LocaleLabel::Fn`; unknown locales
//!   label as themselves.

/// Builds the `nls.availableLanguages` label map: English plus the resolved
/// language when it is not English.
pub(crate) fn Fn(State:&ApplicationState) -> Value {

	let Language = super::SandboxLanguage::Fn(State);

	let mut Languages = serde_json::Map::new();

	Languages.insert("en".to_string(), json!("English"));

	if Language != "en" {
		Languages.insert(
			Language.clone(),

			json!(crate::Environment::LocalizationProvider::LocaleLabel::Fn(
				&Language
			)),
		);
	}

	Value::Object(Languages)
}

use serde_json::{Value, json};

use crate::ApplicationState::State::ApplicationState::Struct as ApplicationState;
