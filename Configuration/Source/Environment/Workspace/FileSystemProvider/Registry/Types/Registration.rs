//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Types::Registration: one registered extension file-system provider

/// One registered extension file-system provider.
#[derive(Clone, Debug)]
pub struct TypesRegistration {
	/// URI scheme served by this provider (normalized lowercase).
	pub Scheme: String,

	/// Extension-host provider handle passed to `ExtHostFileSystem.$*`.
	pub Handle: u64,

	/// Sidecar hosting the extension host that owns `Handle`.
	pub SideCarIdentifier: String,

	/// VS Code `FileSystemProviderCapabilities` bitmask.
	pub Capabilities: u64,

	/// `true` when `CapabilityReadonly` is set.
	pub ReadOnly: bool,

	/// `true` when `CapabilityPathCaseSensitive` is set.
	pub CaseSensitive: bool,

	/// Optional `IMarkdownString` explaining why the provider is read-only.
	pub ReadOnlyMessage: Option<Value>,

	/// Optional contributing extension identifier (from an object payload's
	/// `extensionId` / `extension_id`, when present).
	pub ExtensionIdentifier: Option<Value>,
}

pub mod HasCapability;

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
