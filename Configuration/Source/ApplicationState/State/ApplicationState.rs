//! # Mountain::ApplicationState::State::ApplicationState: aggregated application state
//!
//! ## Contract
//!
//! - `ApplicationState`: container holding workspace, configuration, extension,
//!   feature and UI state, test provider state and global/workspace memento
//!   paths.
//! - `GetWorkSpaceIdentifier() -> Result<String, Error_Common::Enum>`: hashes
//!   the configuration path or first workspace folder URI to a 16-hex-digit id,
//!   or returns `"NO_WORKSPACE"` when neither exists.
//! - `GetNextProviderHandle`/`GetNextTerminalIdentifier`/
//!   `GetNextSourceControlManagementProviderHandle`: delegate to the extension
//!   or feature state.
//!
//! ## Limits
//!
//! - Does not persist state; `MementoLoader` and `MementoSaver` own disk I/O.
//! - `GetWorkSpaceIdentifier` uses `DefaultHasher`, so the digest is not
//!   cryptographic and is not guaranteed across Rust versions.

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};

use Common::Error::Common as Error_Common;

use super::{
	ConfigurationState::State as ConfigurationState,
	ExtensionState::State::State as ExtensionState,
	FeatureState::State::State as FeatureState,
	UIState::State as UIState,
	WorkspaceState::WorkspaceState::State as WorkspaceState,
};

use crate::{
	Environment::TestProvider::TestProviderState::Struct as TestProviderState,
	dev_log,
};

/// Central, shared, thread-safe state for the entire Mountain application.
pub type SharedApplicationState = Arc<ApplicationState>;

/// Aggregated application state container holding workspace, configuration,
/// extension, feature, and UI state, plus memento storage paths and test
/// provider state.
pub struct ApplicationState {

	/// Workspace state containing workspace folders, trust, and active
	/// document.
	pub Workspace:WorkspaceState,

	/// Configuration and storage state.
	pub Configuration:ConfigurationState,

	/// Extension management state.
	pub Extension:ExtensionState,

	/// Feature-specific state.
	pub Feature:FeatureState,

	/// User interface request state.
	pub UI:UIState,

	/// Test provider state.
	pub TestProviderState:Arc<RwLock<TestProviderState>>,

	/// Global memento storage path.
	pub GlobalMementoPath:Arc<Mutex<std::path::PathBuf>>,

	/// Optional workspace memento storage path.
	pub WorkSpaceMementoPath:Arc<Mutex<Option<std::path::PathBuf>>>,
}

impl Default for ApplicationState {

	fn default() -> Self {
		dev_log!(
			"lifecycle",

			"[ApplicationState] Initializing default application state..."
		);

		Self {
			Configuration:Default::default(),

			Extension:Default::default(),

			Feature:Default::default(),

			GlobalMementoPath:Arc::new(Mutex::new(Default::default())),

			TestProviderState:Arc::new(RwLock::new(TestProviderState::new())),

			UI:Default::default(),

			WorkSpaceMementoPath:Arc::new(Mutex::new(None)),

			Workspace:Default::default(),
		}
	}
}

impl ApplicationState {

	/// Gets the next available unique identifier for a provider registration.
	pub fn GetNextProviderHandle(&self) -> u32 {
		self.Extension.GetNextProviderHandle()
	}

	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Feature.GetNextTerminalIdentifier()
	}

	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.Feature.GetNextSourceControlManagementProviderHandle()
	}

	/// Gets a stable identifier for the current workspace instance.
	/// Derived from the workspace configuration path or the first
	/// workspace folder URI so it remains constant across callers for
	/// the same workspace, enabling deduplication in recently-opened
	/// lists, per-workspace storage paths, and window-title derivation.
	pub fn GetWorkSpaceIdentifier(&self) -> Result<String, Error_Common::Enum> {
		// Prefer the configuration file path when present; otherwise hash
		// the first workspace folder URI. Falling back to a fixed sentinel
		// keeps the result deterministic across restarts with no workspace.
		let key = match self.Workspace.GetConfigurationPath() {
			Some(Path) => M!(Path |> Lossy),

			_ => {
				match self.Workspace.GetWorkSpaceFolders().first() {
					Some(First) => First.URI.to_string(),

					_ => {
						return Ok("NO_WORKSPACE".to_string());
					},
				}
			},
		};

		use std::{
			collections::hash_map::DefaultHasher,
			hash::{Hash, Hasher},
		};

		let mut Hasher = DefaultHasher::new();

		key.hash(&mut Hasher);

		Ok(format!("{:016x}", Hasher.finish()))
	}
}
