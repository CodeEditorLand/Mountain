//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::SelectorEntryMatches: SelectorEntryMatches

use Common::LanguageFeature::DTO::ProviderType;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::SelectorValueMatches::Fn as SelectorValueMatches;

/// Returns true when one `DocumentFilter`-shaped entry accepts the document.
pub(crate) fn Fn(
	Entry:&Value,

	DocumentURI:&str,

	LanguageIdentifier:&str,
) -> bool {
	match Entry {
		// Plain string selector: a language id or `*`.
		Value::String(Language) => {
			Language == "*" || Language == LanguageIdentifier
		},

		Value::Object(Filter) => {
			if let Some(Language) = Filter.get("language") {
				if !SelectorValueMatches(Language, LanguageIdentifier) {
					return false;
				}
			}

			// Scheme and pattern need a document URI; an empty URI keeps
			// language-only matching working for callers that do not have
			// one.
			if !DocumentURI.is_empty() {
				let ParsedURI = url::Url::parse(DocumentURI).ok();

				if let Some(Scheme) = Filter.get("scheme") {
					let DocumentScheme = ParsedURI
						.as_ref()
						.map(|URI| URI.scheme())
						.unwrap_or("");

					if !SelectorValueMatches(Scheme, DocumentScheme) {
						return false;
					}
				}

				if let Some(Pattern) = Filter.get("pattern") {
					let Some(PatternText) = Pattern.as_str() else {
						return false;
					};

					let Some(Matcher) = globset::GlobBuilder::new(PatternText)
						.literal_separator(false)
						.build()
						.ok()
						.map(|Glob| Glob.compile_matcher())
					else {
						return false;
					};

					let Path = ParsedURI
						.as_ref()
						.map(|URI| URI.path().to_string())
						.unwrap_or_else(|| DocumentURI.to_string());

					let TrimmedPath = Path.trim_start_matches('/');

					if !Matcher.is_match(&Path)
						&& !Matcher.is_match(TrimmedPath)
						&& !Matcher.is_match(DocumentURI)
					{
						return false;
					}
				}
			}

			true
		},

		_ => false,
	}
}
