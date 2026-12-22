//! # LibraryMountain::RPC::EchoAction::ExtensionRouter: extension-to-host lookup
//!
//! ## Contract
//!
//! - `Struct`: router pairing an extension identifier to its owning host
//!   through an `Arc<ExtensionHostRegistry::Struct>`.
//! - `new(Registry) -> Self`: wraps the given registry.
//! - `HostFor(ExtensionIdentifier) -> Option<String>`: returns the host
//!   identifier for the extension, or `None` when unknown (mechanism: delegates
//!   to `ExtensionHostRegistry::Resolve`).
//!
//! ## Limits
//!
//! - Does not cache or validate: every `HostFor` reads the registry.
//! - Does not report an unknown extension as an error: `None` is returned.
//! - No caller uses it: `EchoActionServer` does not consult `HostFor`.
use std::sync::Arc;

use crate::RPC::EchoAction::ExtensionHostRegistry;

/// Router pairing an extension to its owning host.
pub struct Struct {

	/// Registry queried for extension-to-host lookups.
	Registry:Arc<ExtensionHostRegistry::Struct>,
}

impl Struct {

	/// Creates a router backed by the given registry.
	pub fn new(Registry:Arc<ExtensionHostRegistry::Struct>) -> Self {
		Self { Registry }
	}

	/// Resolves the host identifier for a given extension identifier.
	pub async fn HostFor(&self, ExtensionIdentifier:&str) -> Option<String> {
		self.Registry.Resolve(ExtensionIdentifier).await
	}
}
