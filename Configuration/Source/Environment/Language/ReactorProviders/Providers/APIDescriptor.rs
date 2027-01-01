//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::APIDescriptor: one registration API descriptor

use Common::LanguageFeature::DTO::ProviderType;

use super::Gap::Gap;

/// One `register*Provider` row from the Rest facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct APIDescriptor {
	/// Dotted key, for example `languages.registerHoverProvider`.
	pub key: String,

	/// Namespace before the first `.`.
	pub namespace: String,

	/// Member name after the last `.`.
	pub name: String,

	/// Fact document that supplied the row (`vscode-api.json` or
	/// `vscode-dts.json`).
	pub source: String,

	/// Provider kind matched through normalized registration wire tokens.
	pub provider_kind: Option<ProviderType::DTOProviderType>,

	/// Non-`ProviderType` ExtHost reverse protocol key matched through
	/// normalized protocol tokens and provider-callback words, for example
	/// `ExtHostAuthentication`; `None` when the row mapped to a provider kind
	/// or matched no protocol.
	pub protocol: Option<String>,

	/// Feature tile surface inherited from the matched kind descriptor.
	pub feature_surface: Option<&'static str>,

	/// Primary invocation method inherited from the matched kind descriptor.
	pub invocation_method: Option<&'static str>,

	/// Exact generated `VSCodeAPI/<namespace>/<member>` surface row for this
	/// API, when the generated `Surfaces` table lists one.
	pub generated_surface: Option<&'static str>,

	/// Whether the canonical schema plane holds a descriptor for `key`.
	pub schema_present: bool,

	/// Structural gaps found while deriving this API descriptor.
	pub gaps: Vec<Gap>,
}
