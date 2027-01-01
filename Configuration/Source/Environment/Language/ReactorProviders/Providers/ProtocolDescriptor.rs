//! # LibraryMountain::Environment::Language::ReactorProviders::Providers::ProtocolDescriptor: one non-ProviderType ExtHost reverse protocol
//!
//! ## Contract
//!
//! - `ProtocolDescriptor` describes one `ExtHost*` reverse protocol whose proxy
//!   target and protocol shape come from the generated Rest `Proxies` table and
//!   the generated transport manifest reverse routes.
//! - `methods` is the sorted union of the manifest reverse methods for the
//!   chosen proxy target and the generated `RPC::METHODS` rows for its shape.
//! - `provider_callbacks` lists the methods that are provider-style callbacks:
//!   `$provide*`, `$invoke*`, `$compute*`, `$register*` or `$resolve*`.
//! - Protocol descriptors are NOT `ProviderType::DTOProviderType` kinds; they
//!   never enter the provider kind plan or capability plan.
//!
//! ## Limits
//!
//! - Without `Surface_Generated` only manifest reverse methods are available;
//!   shapes known only to the generated tables have an empty method list.
//! - A protocol method is declared wire metadata, not behavioural proof.

/// One reverse-RPC method of a non-`ProviderType` ExtHost protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolMethod {
	/// Exact protocol method name with its leading `$`, for example
	/// `$getSession`.
	pub name: String,

	/// Full reverse wire, for example `ExtHostAuthentication$getSession`.
	pub wire: String,

	/// Whether the transport manifest declares the route as a request
	/// (`Reverse/<wire>/Request`) rather than a notification.
	pub request: bool,
}

/// Facts-derived descriptor of one non-`ProviderType` ExtHost reverse
/// protocol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProtocolDescriptor {
	/// Proxy target key, for example `ExtHostAuthentication`.
	pub key: String,

	/// protocol shape interface, for example `ExtHostAuthenticationShape`.
	pub shape: String,

	/// Reverse methods sorted by `name`.
	pub methods: Vec<ProtocolMethod>,

	/// Method names that are provider-style callbacks (`$provide*`,
	/// `$invoke*`, `$compute*`, `$register*` or `$resolve*`), sorted by name.
	pub provider_callbacks: Vec<String>,
}

impl ProtocolDescriptor {
	/// Whether any derived method is a provider-style callback.
	pub fn has_provider_callback(&self) -> bool {
		!self.provider_callbacks.is_empty()
	}

	/// Look up one method by its exact `$`-prefixed name.
	pub fn method(&self, name: &str) -> Option<&ProtocolMethod> {
		self.methods.iter().find(|method| method.name == name)
	}

	/// Whether `name` is one of the derived protocol methods.
	pub fn has_method(&self, name: &str) -> bool { self.method(name).is_some() }

	/// Full reverse wire for `name`, when listed.
	pub fn wire(&self, name: &str) -> Option<&str> {
		self.method(name).map(|method| method.wire.as_str())
	}
}
