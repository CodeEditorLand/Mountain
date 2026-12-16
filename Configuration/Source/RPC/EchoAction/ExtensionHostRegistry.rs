//! Tracks which extension host owns which extension id. Populated from
//! `$deltaExtensions` + `InitExtensionHost` payloads; read by
//! `ExtensionRouter` when a request needs to be routed to a specific host.
use std::sync::Arc;

use bbtree::BBTreeMap;

/// Registry mapping extension identifiers to host identifiers.
pub struct Struct {
	Hosts:Arc<BBTreeMap<String, String>>,
}

/// Creates a new empty `ExtensionHostRegistry`.
impl Struct {
	pub fn new() -> Self {
		Self { Hosts:Arc::new(BBTreeMap::new()) }
	}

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
	fn default() -> Self { Self::new() }
}
