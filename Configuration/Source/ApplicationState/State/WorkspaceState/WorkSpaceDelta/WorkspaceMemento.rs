//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceMemento: workspace memento lifecycle glue
//!
//! ## Contract
//!
//! - `CurrentIdentifier(&ApplicationState) -> String`: returns the current
//!   `GetWorkSpaceIdentifier` digest, falling back to the `NO_WORKSPACE`
//!   sentinel (and logging) when it cannot be derived.
//! - `AppDataDir() -> PathBuf`: returns the userdata base installed at startup
//!   by `Binary::Main::AppLifecycle::Dirs::Resolve` (the Tauri app-data
//!   directory in production).
//! - `SyncReconcile` / `Reconcile(&ApplicationState, &str) -> ()`: captures the
//!   application-data directory and reconciles the workspace memento path and
//!   snapshot against `PreviousIdentifier` through
//!   `AppLifecycle::MementoWorkSpace::{SyncReconcile, Reconcile}`.
//!
//! ## Limits
//!
//! - `PreviousIdentifier` must be captured with `CurrentIdentifier` before the
//!   folder list or configuration path changes; callers own that ordering.
//! - Reconcile failures are not surfaced; `MementoWorkSpace` logs path and
//!   hydration details.

/// Returns the current workspace identifier or the `NO_WORKSPACE` sentinel.
pub(crate) fn CurrentIdentifier(
	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,
) -> String {

	State.GetWorkSpaceIdentifier().unwrap_or_else(|Error| {
		dev_log!(
			"lifecycle",

			"warn: [WorkspaceMemento] workspace identifier unavailable: {}",

			Error
		);

		"NO_WORKSPACE".to_string()
	})
}

/// Returns the application data directory installed at startup.
pub(crate) fn AppDataDir() -> std::path::PathBuf {

	std::path::PathBuf::from(
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Get::Fn(),
	)
}

/// Reconciles the workspace memento synchronously against
/// `PreviousIdentifier` for default-mode folder updates.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub(crate) fn SyncReconcile(
	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	PreviousIdentifier:&str,
) {

	let AppDataDir = AppDataDir();

	let _ = crate::Binary::Main::AppLifecycle::MementoWorkSpace::SyncReconcile(
		State,

		&AppDataDir,

		PreviousIdentifier,
	);
}

/// Reconciles the workspace memento against `PreviousIdentifier`, awaiting
/// hydration or reset under `ReactorWorkspaceState`.
#[cfg(feature = "ReactorWorkspaceState")]
pub(crate) async fn Reconcile(
	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	PreviousIdentifier:&str,
) {

	let AppDataDir = AppDataDir();

	let _ = crate::Binary::Main::AppLifecycle::MementoWorkSpace::Reconcile(
		State,

		&AppDataDir,

		PreviousIdentifier,
	)
	.await;
}

use crate::dev_log;
