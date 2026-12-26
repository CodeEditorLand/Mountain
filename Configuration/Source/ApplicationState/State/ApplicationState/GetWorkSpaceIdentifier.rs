//! # LibraryMountain::ApplicationState::State::ApplicationState::GetWorkSpaceIdentifier: GetWorkSpaceIdentifier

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

		let mut Hasher = DefaultHasher::new();

		key.hash(&mut Hasher);

		use std::{
			collections::hash_map::DefaultHasher,
			hash::{Hash, Hasher},
		};

		Ok(format!("{:016x}", Hasher.finish()))
	}
}

use std::sync::Arc;

use parking_lot::{Mutex, RwLock};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::{
		ApplicationState::Struct,
		ConfigurationState::Struct as ConfigurationState,
		ExtensionState::State::Struct as ExtensionState,
		FeatureState::State::Struct as FeatureState,
		TestProviderState::Struct as TestProviderState,
		UIState::Struct as UIState,
		WorkspaceState::WorkspaceState::Struct as WorkspaceState,
	},
	dev_log,
};
