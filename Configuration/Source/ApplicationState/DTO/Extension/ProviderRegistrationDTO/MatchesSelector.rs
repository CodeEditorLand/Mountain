//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::MatchesSelector: MatchesSelector

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::SelectorEntryMatches::Fn as SelectorEntryMatches;

impl Struct {
	/// Checks whether this provider's selector accepts `DocumentURI` for
	/// `LanguageIdentifier`.
	///
	/// Every present constraint in a filter must hold: `language`, `scheme`
	/// and `pattern`. An empty `DocumentURI` skips the URI-based constraints.
	pub fn MatchesSelector(
		&self,

		DocumentURI:&str,

		LanguageIdentifier:&str,
	) -> bool {
		match &self.Selector {
			Value::Array(Entries) => {
				Entries.iter().any(|Entry| {
					SelectorEntryMatches(Entry, DocumentURI, LanguageIdentifier)
				})
			},

			Value::String(Language) => {
				Language == "*" || Language == LanguageIdentifier
			},

			Value::Object(_) => {
				SelectorEntryMatches(
					&self.Selector,
					DocumentURI,
					LanguageIdentifier,
				)
			},

			_ => false,
		}
	}
}
