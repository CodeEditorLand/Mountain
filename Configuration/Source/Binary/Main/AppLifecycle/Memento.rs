//! # LibraryMountain::Binary::Main::AppLifecycle::Memento: global memento path and boot hydration
//!
//! ## Contract
//!
//! - `Fn(ApplicationState, GlobalMementoFile)`: sets `GlobalMementoPath` to the
//!   real Tauri app-data `global.json` and hydrates the global memento map with
//!   the crash-safe best-effort loader (`MementoStore::Load` over
//!   `Hosted::Persistence`).
//! - Registers the memento persistence flush hook (`MementoFlush::Fn`) after
//!   the path is published and hydration completes, so `StoreImmediately*` /
//!   `FlushMemento` persist global and workspace snapshots to disk.
//! - `MUST` quarantine a corrupted `global.json` to a timestamped
//!   `.json.corrupted.<ts>` sibling and start with an empty map rather than
//!   panicking the boot path (mechanism: `MementoStore::Load` over
//!   `Hosted::Persistence`).
//!
//! ## Limits
//!
//! - Hydrates the global memento only; workspace memento path publication and
//!   hydration are owned by `MementoWorkSpace` (`Boot` for a workspace seeded
//!   before setup, `Fn` from `Workspaces::EnterWorkSpace` after the
//!   configuration path is recorded).
//! - The flush hook reads both path locks at flush time, so a workspace path
//!   published after boot is honoured without re-registering the hook.
//!
//! Because: the webview's first `storage:getItems` must see the hydrated map.

/// Publishes the global memento path and hydrates the in-memory map.
pub fn Fn(
	app_state:&Arc<ApplicationState>,

	GlobalMementoFile:&std::path::PathBuf,
) {

	{
		let mut Path = app_state.GlobalMementoPath.lock();

		*Path = GlobalMementoFile.clone();
		dev_log!(
			"lifecycle",

			"[Lifecycle] [Dirs] GlobalMementoPath: {}",

			Path.display()
		);
	}

	// Boot-time memento hydration: use the crash-safe best-effort loader.
	// A corrupted global.json (partial write during a previous crash, disk
	// corruption, manual edit gone wrong) gets quarantined to a timestamped
	// `.json.corrupted.<ts>` sibling and the in-memory map starts empty
	// rather than panicking the boot path. Workspace memento is loaded on
	// `MementoWorkSpace::Boot` for a seeded workspace or `MementoWorkSpace::Fn`
	// when a workspace is entered, so we only hydrate global here.
	// Kept synchronous: the webview's first `storage:getItems` must see
	// the hydrated map or the workbench loses its persisted state.
	{
		let LoadedGlobal =
			crate::ApplicationState::Internal::Persistence::MementoStore::Load(
				GlobalMementoFile,
			);

		if !LoadedGlobal.is_empty() {
			dev_log!(
				"lifecycle",

				"[Lifecycle] [Memento] Hydrated GlobalMemento ({} keys) \
				 from {}",
				LoadedGlobal.len(),

				GlobalMementoFile.display()
			);
		}

		// Default mode replaces the shared map in place. `ReactorMementos`
		// seeds the initial snapshot of the global memento handle without
		// starting its actor, so hydration stays synchronous (the boot path
		// runs inside Tauri's runtime and must not block on it).
		#[cfg(not(feature = "ReactorMementos"))]
		app_state.Configuration.SetGlobalMemento(LoadedGlobal);

		#[cfg(feature = "ReactorMementos")]
		if !app_state
			.Configuration
			.MementoGlobalStorage
			.SeedInitial(LoadedGlobal)

		{
			dev_log!(
				"lifecycle",

				"warn: [Lifecycle] [Memento] Global memento reactor already \
				 started; initial hydration skipped"
			);
		}
	}

	// Wire real persistence: `StoreImmediately*` / `FlushMemento` now persist
	// the current global and workspace snapshots through `MementoStore`.
	super::MementoFlush::Fn(app_state);
}

use std::sync::Arc;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
