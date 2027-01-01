//! # LibraryMountain::ApplicationState::State::ApplicationState: aggregated application state
//!
//! ## Contract
//!
//! - `StateApplicationState`: container holding workspace, configuration,
//!   extension, feature and UI state, test provider state and global/workspace
//!   memento paths.
//! - `GetWorkSpaceIdentifier() -> Result<String, Error_Common::Enum>`: hashes
//!   the configuration path or first workspace folder URI to a 16-hex-digit id,
//!   or returns `"NO_WORKSPACE"` when neither exists.
//! - `GetNextProviderHandle`/`GetNextTerminalIdentifier`: delegate to the
//!   extension or feature state.
//!
//! ## Limits
//!
//! - Does not persist state; `MementoStore` (over `Hosted::Persistence`) owns
//!   disk I/O.
//! - `GetWorkSpaceIdentifier` uses `DefaultHasher`, so the digest is not
//!   cryptographic and is not guaranteed across Rust versions.

/// Aggregated application state container holding workspace, configuration,
/// extension, feature, and UI state, plus memento storage paths and test
/// provider state.
pub struct StateApplicationState {
	/// Workspace state containing workspace folders, trust, and active
	/// document.
	pub Workspace: WorkspaceState,

	/// Configuration and storage state.
	pub Configuration: ConfigurationState,

	/// Extension management state.
	pub Extension: ExtensionState,

	/// Feature-specific state.
	pub Feature: FeatureState,

	/// User interface request state.
	pub UI: UIState,

	/// Test provider state.
	pub TestProviderState: Arc<RwLock<TestProviderState>>,

	/// Global memento storage path.
	pub GlobalMementoPath: Arc<Mutex<std::path::PathBuf>>,

	/// Optional workspace memento storage path.
	pub WorkSpaceMementoPath: Arc<Mutex<Option<std::path::PathBuf>>>,
}

pub mod SharedApplicationState;

pub mod ImplDefault;

pub mod GetNextProviderHandle;

pub mod GetNextTerminalIdentifier;

pub mod GetWorkSpaceIdentifier;

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::{
		ConfigurationState::StateConfigurationState as ConfigurationState,
		ExtensionState::State::ExtensionStateStateRow as ExtensionState,
		FeatureState::State::FeatureStateStateRow as FeatureState,
		TestProviderState::StateTestProviderState as TestProviderState,
		UIState::StateUIState as UIState,
		WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow as WorkspaceState,
	},
	dev_log,
};
