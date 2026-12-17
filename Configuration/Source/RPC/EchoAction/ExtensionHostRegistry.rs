//! # Mountain::RPC::EchoAction::ExtensionHostRegistry
//!
//! ## What this is
//!
//! Tracks which extension host owns which extension id (`Record`, `Forget`,
//! `Resolve`, `Count`) in a `BBTreeMap`, populated from `$deltaExtensions` and
//! `InitExtensionHost` payloads and read by `ExtensionRouter` for routing.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unknown ids resolve to `None`.
use std::sync::Arc;

use bbtree::BBTreeMap;

/// Registry mapping extension identifiers to host identifiers.
pub struct Struct {
	Hosts:Arc<BBTreeMap<String, String>>,
}

/// Creates a new empty `ExtensionHostRegistry`.
impl Struct {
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
	fn default() -> Self { Self::new() }
}
