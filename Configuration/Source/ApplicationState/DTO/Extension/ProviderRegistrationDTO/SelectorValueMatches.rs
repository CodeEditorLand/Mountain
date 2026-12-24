//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::SelectorValueMatches: SelectorValueMatches

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// Returns true when `Actual` equals one of `Filter`'s string values or the
/// wildcard `*`. `Filter` is either a string or an array of strings.
pub(crate) fn Fn(Filter:&Value, Actual:&str) -> bool {
	match Filter {
		Value::String(Expected) => Expected == "*" || Expected == Actual,

		Value::Array(Items) => {
			Items.iter().any(|Item| {
				Item.as_str()
					.map(|Expected| Expected == "*" || Expected == Actual)
					.unwrap_or(false)
			})
		},

		_ => false,
	}
}
