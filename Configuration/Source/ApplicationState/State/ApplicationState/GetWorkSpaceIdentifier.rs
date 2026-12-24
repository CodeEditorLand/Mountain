//! # LibraryMountain::ApplicationState::State::ApplicationState::GetWorkSpaceIdentifier: GetWorkSpaceIdentifier

use std::sync::Arc;
use parking_lot::Mutex;
use parking_lot::RwLock;
use Common::Error::Common as Error_Common;
use crate::ApplicationState::State::ConfigurationState::Struct as ConfigurationState;
use crate::ApplicationState::State::ExtensionState::State::Struct as ExtensionState;
use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
use crate::ApplicationState::State::TestProviderState::Struct as TestProviderState;
use crate::ApplicationState::State::UIState::Struct as UIState;
use crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct as WorkspaceState;
use crate::dev_log;
use crate::ApplicationState::State::ApplicationState::Struct;

impl Struct {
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
