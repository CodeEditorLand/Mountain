//! # Mountain::ApplicationState::State::ApplicationState
//!
//! ## What this is
//!
//! Central aggregated state container (`Workspace`, `Configuration`,
//! `Extension`, `Feature`, `UI`, `TestProviderState` and the global/workspace
//! memento paths) with handle allocators and `GetWorkSpaceIdentifier` (hashes
//! the configuration path or first folder URI, or `"NO_WORKSPACE"`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: a workspace-less instance yields the fixed sentinel
//!   identifier.

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};
use CommonLibrary::Error::Common;

use super::{
	ConfigurationState::ConfigurationState::State as ConfigurationState,
	ExtensionState::State::State as ExtensionState,
	FeatureState::State::State as FeatureState,
	UIState::UIState::State as UIState,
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

	/// Memento storage paths.
	pub GlobalMementoPath:Arc<Mutex<std::path::PathBuf>>,

	pub WorkSpaceMementoPath:Arc<Mutex<Option<std::path::PathBuf>>>,
}

impl Default for ApplicationState {
	fn default() -> Self {
		dev_log!(
			"lifecycle",
			"[ApplicationState] Initializing default application state..."
		);

		Self {
			Workspace:Default::default(),

			Configuration:Default::default(),

			Extension:Default::default(),

			Feature:Default::default(),

			UI:Default::default(),

			TestProviderState:Arc::new(RwLock::new(TestProviderState::new())),

			GlobalMementoPath:Arc::new(Mutex::new(Default::default())),

			WorkSpaceMementoPath:Arc::new(Mutex::new(None)),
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
	pub fn GetWorkSpaceIdentifier(&self) -> Result<String, Common::Enum> {
		// Prefer the configuration file path when present; otherwise hash
		// the first workspace folder URI. Falling back to a fixed sentinel
		// keeps the result deterministic across restarts with no workspace.
		let key = match self.Workspace.GetConfigurationPath() {
			Some(Path) => Path.to_string_lossy().to_string(),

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
