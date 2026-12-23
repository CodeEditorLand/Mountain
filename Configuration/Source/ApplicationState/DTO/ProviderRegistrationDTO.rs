//! # LibraryMountain::ApplicationState::DTO::ProviderRegistrationDTO: language feature provider registration
//!
//! ## Contract
//!
//! - `New(<Handle>, <ProviderType>, <Selector>, <SideCarIdentifier>,
//!   <ExtensionIdentifier>) -> Result<ProviderRegistrationDTO, String>`:
//!   registers a provider with no options.
//! - `UpdateOptions(<Options>)`: replaces the optional options value.
//! - `MatchesSelector(<DocumentURI>, <LanguageIdentifier>) -> bool`: true when
//!   any selector entry accepts the document. Accepts the canonical array of
//!   filters, a single filter object, and a plain language string/wildcard. A
//!   filter matches when every present constraint holds: `language` (string or
//!   array), `scheme` (string or array, compared with the URI scheme) and
//!   `pattern` (glob matched against the URI path and full URI). `*` is a
//!   wildcard in `language` and `scheme`.
//! - Refuses a sidecar identifier over 128 bytes (mechanism: `Result` with
//!   `String`).
//! - `Handle` is the extension-host handle for every provider kind; decoration
//!   and text-document-content registrations store the handle received from
//!   `$registerDecorationProvider` / `$registerTextContentProvider` so their
//!   reverse calls carry the handle the extension host knows.
//!
//! ## Limits
//!
//! - `MatchesSelector` ignores the `notebookType` filter (Mountain does not
//!   track notebook cell kinds) and treats a non-string/non-array `language` or
//!   `scheme` as non-matching.
//! - A malformed `pattern` glob rejects the entry instead of matching it.
//! - When `DocumentURI` is empty the `scheme` and `pattern` constraints are
//!   skipped so language-only queries still resolve.

use Common::LanguageFeature::DTO::ProviderType;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Maximum sidecar identifier length
const MaxSidecarIdentifierLength:usize = 128;

/// Returns true when `Actual` equals one of `Filter`'s string values or the
/// wildcard `*`. `Filter` is either a string or an array of strings.
fn SelectorValueMatches(Filter:&Value, Actual:&str) -> bool {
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

#[cfg(test)]
mod Test {
	use Common::LanguageFeature::DTO::ProviderType;
	use serde_json::json;

	use super::ProviderRegistrationDTO;

	fn Dto(Selector:serde_json::Value) -> ProviderRegistrationDTO {
		ProviderRegistrationDTO::New(
			1,
			ProviderType::Enum::Hover,
			Selector,
			"cocoon-main".to_string(),
			json!("test.extension"),
		)
		.expect("sidecar identifier within limit")
	}

	#[test]
	fn SelectorLanguageShapesMatch() {
		assert!(
			Dto(json!([{ "language": "typescript" }]))
				.MatchesSelector("file:///a.ts", "typescript")
		);

		assert!(
			!Dto(json!([{ "language": "typescript" }]))
				.MatchesSelector("file:///a.rs", "rust")
		);

		assert!(
			Dto(json!([{ "language": ["rust", "go"] }]))
				.MatchesSelector("file:///a.rs", "rust")
		);

		assert!(
			Dto(json!([{ "language": "*" }]))
				.MatchesSelector("untitled:Untitled-1", "plaintext")
		);

		assert!(Dto(json!("rust")).MatchesSelector("file:///a.rs", "rust"));

		assert!(
			Dto(json!({ "language": ["rust"] }))
				.MatchesSelector("file:///a.rs", "rust")
		);
	}

	#[test]
	fn SelectorSchemeAndPatternFilter() {
		let Registration = Dto(json!([{
			"language": "typescript",
			"pattern": "**/*.ts",
			"scheme": "file"
		}]));

		assert!(
			Registration.MatchesSelector("file:///work/src/a.ts", "typescript")
		);

		assert!(
			!Registration.MatchesSelector("untitled:Untitled-1", "typescript")
		);

		assert!(
			!Registration
				.MatchesSelector("file:///work/src/a.tsx", "typescript")
		);

		// An empty URI skips URI-based constraints so language-only callers
		// still resolve the provider.
		assert!(Registration.MatchesSelector("", "typescript"));
	}
}

/// Returns true when one `DocumentFilter`-shaped entry accepts the document.
fn SelectorEntryMatches(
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

/// Stores the registration details for a single language feature provider
/// contributed by an extension. This is stored in `ApplicationState` to track
/// all active providers.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRegistrationDTO {
	/// A unique handle for this registration, generated by Mountain.
	pub Handle:u32,

	/// The type of feature this provider implements.
	pub ProviderType:ProviderType::Enum,

	/// The document selector (serialized as a `Value`) that determines which
	/// documents this provider applies to.
	pub Selector:Value,

	/// The identifier of the sidecar process that hosts this provider's logic.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub SideCarIdentifier:String,

	/// The identifier of the extension that contributed this provider.
	pub ExtensionIdentifier:Value,

	/// Optional, feature-specific options for this provider.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Options:Option<Value>,
}

impl ProviderRegistrationDTO {
	/// Creates a new `ProviderRegistrationDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `SideCarIdentifier` exceeds 128 bytes.
	pub fn New(
		Handle:u32,

		ProviderType:ProviderType::Enum,

		Selector:Value,

		SideCarIdentifier:String,

		ExtensionIdentifier:Value,
	) -> Result<Self, String> {
		// Validate sidecar identifier length
		if SideCarIdentifier.len() > MaxSidecarIdentifierLength {
			return Err(format!(
				"SideCarIdentifier exceeds maximum length of {} bytes",
				MaxSidecarIdentifierLength
			));
		}

		Ok(Self {
			ExtensionIdentifier,
			Handle,
			Options:None,
			ProviderType,
			Selector,
			SideCarIdentifier,
		})
	}

	/// Updates the provider options.
	pub fn UpdateOptions(&mut self, Options:Value) {
		self.Options = Some(Options);
	}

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
