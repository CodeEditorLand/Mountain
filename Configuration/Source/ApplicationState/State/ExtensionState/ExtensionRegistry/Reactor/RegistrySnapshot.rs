//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::RegistrySnapshot: RegistrySnapshot

use std::path::PathBuf;

/// Immutable snapshot of the extension registry's read-visible state.
///
/// The state reactor publishes a new snapshot after every accepted scan-path
/// or proposed-API write. Readers borrow the latest `Arc<RegistrySnapshot>`
/// from `Reactor::Latest` without taking a mutex.
#[derive(Clone, Debug, Default)]
pub struct RegistrySnapshot {
	/// Paths to scan for extensions.
	pub ExtensionScanPaths: Vec<PathBuf>,

	/// Enabled proposed APIs keyed by extension id.
	pub EnabledProposedAPIs: BBTreeMap<String, Vec<String>>,
}

use bbtree::unsync::BBTreeMap;
