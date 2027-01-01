//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::Descriptor: one provider kind descriptor

use Common::LanguageFeature::DTO::ProviderType;

use super::{Gap::Gap, RegistrationWire::RegistrationWire};

/// Facts-derived descriptor of one language-feature provider kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
	/// Provider kind from `Common::LanguageFeature::DTO::ProviderType`.
	pub kind: ProviderType::DTOProviderType,

	/// Stable debug label of `kind` (`"Hover"`, `"Completion"`, ...).
	pub label: String,

	/// Registration wires grouped under this kind, in Track table order
	/// (camelCase `MainThreadLanguageFeaturesShape` wires first, then
	/// snake-case `LegacyNotification` wires, then any relay-derived
	/// `GeneratedProviderSurface` wire).
	pub registration_wires: Vec<RegistrationWire>,

	/// ExtHost invocation methods derived from `Provide_Method` (or, for
	/// hierarchy kinds with no single method, from the generated RPC
	/// `ExtHostLanguageFeaturesShape` `$provide*`/`$prepare*` rows; relay-only
	/// kinds such as `FileDecoration` use the manifest-declared
	/// `Reverse/<method>/Request` wire).
	pub invocation_methods: Vec<&'static str>,

	/// First invocation method in deterministic order (`$provide*` before
	/// `$prepare*`), when one was derived.
	pub primary_invocation: Option<&'static str>,

	/// Exact generated method surfaces for `invocation_methods` that the
	/// generated `RPC::METHODS` table lists.
	pub generated_invocations: Vec<String>,

	/// Generated `ILanguageFeaturesService` tile surface, for example
	/// `VSCodeAPI/languages/registerHoverProvider`, or a generated
	/// `VSCodeAPI/<namespace>/register*Provider` surface matched by normalized
	/// kind token (for example
	/// `VSCodeAPI/window/registerFileDecorationProvider`).
	pub feature_surface: Option<&'static str>,

	/// `feature_surface` with the `VSCodeAPI/` prefix removed and its single
	/// namespace slash replaced by a dot; the key used by the canonical
	/// `ReactorSchema` plane and `vscode-api.json`.
	pub api_key: Option<String>,

	/// Whether the canonical schema plane holds a descriptor for `api_key`.
	pub schema_present: bool,

	/// Structural gaps found while deriving this descriptor.
	pub gaps: Vec<Gap>,
}

impl Descriptor {
	/// The stable capability id used by the catalog plan: the feature surface
	/// when present, else the primary invocation method, else the first
	/// registration wire. Every source is a `'static` fact string.
	pub fn capability_id(&self) -> &'static str {
		self.feature_surface
			.or(self.primary_invocation)
			.or_else(|| self.registration_wires.first().map(|wire| wire.wire))
			.unwrap_or("reactor-providers:unknown")
	}

	/// Whether any invocation surface was derived for this kind.
	pub fn has_invocation(&self) -> bool { self.primary_invocation.is_some() }
}
