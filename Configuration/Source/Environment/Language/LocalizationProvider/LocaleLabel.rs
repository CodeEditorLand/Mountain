//! # LibraryMountain::Environment::Language::LocalizationProvider::LocaleLabel: fn

/// Human-readable label for a locale identifier; unknown identifiers label as
/// themselves.
pub(crate) fn Fn(ID:&str) -> String {
	let Label = match ID.to_ascii_lowercase().as_str() {
		"en" | "en-us" => "English (US)",

		"en-gb" => "English (UK)",

		"ar" => "العربية",

		"bg" => "Български",

		"bn" => "বাংলা",

		"ca" => "Català",

		"cs" | "cs-cz" => "Čeština",

		"da" => "Dansk",

		"de" | "de-de" => "Deutsch",

		"el" => "Ελληνικά",

		"es" | "es-es" => "Español",

		"et" => "Eesti",

		"fa" => "فارسی",

		"fi" => "Suomi",

		"fr" | "fr-fr" => "Français",

		"he" => "עברית",

		"hi" => "हिन्दी",

		"hr" => "Hrvatski",

		"hu" => "Magyar",

		"id" => "Bahasa Indonesia",

		"it" | "it-it" => "Italiano",

		"ja" | "ja-jp" => "日本語",

		"ko" | "ko-kr" => "한국어",

		"lt" => "Lietuvių",

		"lv" => "Latviešu",

		"nb" | "no" => "Norsk bokmål",

		"nl" | "nl-nl" => "Nederlands",

		"pl" | "pl-pl" => "Polski",

		"pt-br" => "Português (Brasil)",

		"pt" | "pt-pt" => "Português (Portugal)",

		"ro" => "Română",

		"ru" | "ru-ru" => "Русский",

		"sk" => "Slovenčina",

		"sl" => "Slovenščina",

		"sr" => "Српски",

		"sv" | "sv-se" => "Svenska",

		"ta" => "தமிழ்",

		"th" => "ไทย",

		"tr" | "tr-tr" => "Türkçe",

		"uk" | "uk-ua" => "Українська",

		"vi" => "Tiếng Việt",

		"zh-cn" | "zh-hans" => "中文(简体)",

		"zh-tw" | "zh-hant" => "中文(繁體)",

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

#[cfg(test)]
mod Tests {
	#[test]
	fn Known_Locales_Label_And_Unknown_Locales_Echo_Themselves() {
		assert_eq!(super::Fn("de"), "Deutsch");

		assert_eq!(super::Fn("PT-BR"), "Português (Brasil)");

		assert_eq!(super::Fn("hi"), "हिन्दी");

		assert_eq!(super::Fn("vi"), "Tiếng Việt");

		assert_eq!(super::Fn("xx-unknown"), "xx-unknown");
	}
}
