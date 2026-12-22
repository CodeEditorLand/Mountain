//! # LibraryMountain::RPC::EchoAction::ExtensionHostRegistry: extension-to-host map
//!
//! ## Contract
//!
//! - `Struct`: extension-to-host registry backed by an `Arc<BBTreeMap<String,
//!   String>>`.
//! - `new() -> Self` and `Default`: create an empty registry.
//! - `Record(ExtensionIdentifier, HostIdentifier)`: inserts or replaces the
//!   mapping for `ExtensionIdentifier`.
//! - `Forget(ExtensionIdentifier)`: removes the mapping for
//!   `ExtensionIdentifier`.
//! - `Resolve(ExtensionIdentifier) -> Option<String>`: returns the stored host
//!   identifier, or `None` when unknown (mechanism: `get_cloned`).
//! - `Count() -> usize`: scans the map and returns the number of mappings.
//! - `MUST` replace an existing mapping on `Record` with the same
//!   `ExtensionIdentifier` (mechanism: `BBTreeMap::insert`).
//!
//! ## Limits
//!
//! - Does not report an insert failure: `insert`'s result is discarded with
//!   `let _ =`.
//! - Does not validate identifier formats or persist across restarts.
//! - No caller populates it: `Record` and `Forget` are not invoked from this
//!   tree.
use std::sync::Arc;

use bbtree::BBTreeMap;

/// Registry mapping extension identifiers to host identifiers.
pub struct Struct {

	/// Shared extension-to-host map.
	Hosts:Arc<BBTreeMap<String, String>>,
}

impl Struct {

	/// Creates a new empty registry.
	pub fn new() -> Self { Self { Hosts:Arc::new(BBTreeMap::new()) } }

	/// Record an extension-to-host mapping.
	pub async fn Record(
		&self,

		ExtensionIdentifier:String,

		HostIdentifier:String,
	) {
		let _ = self.Hosts.insert(ExtensionIdentifier, HostIdentifier);
	}

	/// Remove an extension-to-host mapping.
	pub async fn Forget(&self, ExtensionIdentifier:&str) {
		self.Hosts.remove(ExtensionIdentifier);
	}

	/// Resolve the host identifier for a given extension identifier.
	pub async fn Resolve(&self, ExtensionIdentifier:&str) -> Option<String> {
		self.Hosts.get_cloned(ExtensionIdentifier)
	}

	/// Return the number of registered extension-to-host mappings.
	pub async fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.Hosts.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}
}

impl Default for Struct {

	/// Returns an empty registry.
	fn default() -> Self { Self::new() }
}
