//! # LibraryMountain::Environment::Language::LocalizationProvider::LocaleLabel: fn

/// Human-readable label for a locale identifier; unknown identifiers label as
/// themselves.
pub(crate) fn Fn(ID:&str) -> String {
	let Label = match ID.to_ascii_lowercase().as_str() {
		"en" | "en-us" => "English (US)",

		"en-gb" => "English (UK)",

		"de" | "de-de" => "Deutsch",

		"fr" | "fr-fr" => "Français",

		"es" | "es-es" => "Español",

		"it" | "it-it" => "Italiano",

		"pt-br" => "Português (Brasil)",

		"pt" | "pt-pt" => "Português (Portugal)",

		"ru" | "ru-ru" => "Русский",

		"zh-cn" | "zh-hans" => "中文(简体)",

		"zh-tw" | "zh-hant" => "中文(繁體)",

		"ja" | "ja-jp" => "日本語",

		"ko" | "ko-kr" => "한국어",

		"nl" | "nl-nl" => "Nederlands",

		"pl" | "pl-pl" => "Polski",

		"tr" | "tr-tr" => "Türkçe",

		"cs" | "cs-cz" => "Čeština",

		"sv" | "sv-se" => "Svenska",

		"uk" | "uk-ua" => "Українська",

		_ => "",
	};

	if Label.is_empty() { ID.to_string() } else { Label.to_string() }
}

use Common::{
	Environment::Values::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement::Trait as _,
	Localization,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use url::Url;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState;
