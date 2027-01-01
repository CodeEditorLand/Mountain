//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::RegistrationWire: one registration wire

/// One registration wire that registers a provider kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistrationWire {
	/// Wire name from the Track registration table, for example
	/// `registerHoverProvider` or `register_hover_provider`.
	pub wire: &'static str,

	/// Registration table / shape that owns the wire:
	/// `MainThreadLanguageFeaturesShape` for the camelCase `$register*`
	/// methods, `LegacyNotification` for the snake-case notification table,
	/// `GeneratedProviderSurface` for a relay-derived kind's camelCase wire
	/// retained from a generated `VSCodeAPI` surface.
	pub table: &'static str,

	/// Exact generated method surface
	/// (`ExtHostRPC/MainThreadLanguageFeaturesShape/ $register...`) when the
	/// generated RPC method table lists it.
	pub generated_surface: Option<String>,
}
