//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::StateCommand: StateCommand

use std::path::PathBuf;

use tokio::sync::oneshot;

/// Typed commands accepted by the registry state reactor.
pub enum StateCommand {
	/// Replaces the whole extension scan-path vector.
	SetExtensionScanPaths {
		/// Complete replacement scan-path list.
		paths: Vec<PathBuf>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Appends one extension scan path.
	AddExtensionScanPath {
		/// Path to append.
		path: PathBuf,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Appends one proposed API name to an extension's enabled list.
	EnableProposedAPI {
		/// Extension whose list receives the API name.
		extension_id: String,

		/// Proposed API name to append.
		api_name: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Replaces the whole enabled proposed-API map.
	SetEnabledProposedAPIs {
		/// Complete replacement map.
		apis: BBTreeMap<String, Vec<String>>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Allocates the next provider handle and increments the counter.
	NextProviderHandle {
		/// Receives the pre-increment counter value.
		reply: oneshot::Sender<u32>,
	},

	/// Resets the provider-handle counter to its initial value `1`.
	ResetProviderHandle {
		/// Completes after the counter has been reset.
		reply: oneshot::Sender<()>,
	},
}

use bbtree::unsync::BBTreeMap;
