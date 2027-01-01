//! # LibraryMountain::Binary::Main::AppLifecycle::MementoWorkSpace: workspace memento path, hydration and reset
//!
//! ## Contract
//!
//! - `Path(ApplicationDataDirectory, WorkSpaceIdentifier) -> Option<PathBuf>`:
//!   returns `None` for an empty identifier or the `NO_WORKSPACE` sentinel;
//!   otherwise resolves the workspace memento file through
//!   `ApplicationState::Internal::PathResolution::Fn` to
//!   `<app_data_dir>/User/workspaceStorage/<identifier>/storage.json` (the
//!   workspace tree under the same `User/` root as the global memento
//!   `<app_data_dir>/User/globalStorage/global.json`). The identifier is the
//!   16-hex-digit `GetWorkSpaceIdentifier` digest of the workspace
//!   configuration path (preferred) or first folder URI, so the path is
//!   deterministic across restarts for the same workspace.
//! - `Fn(&ApplicationState, ApplicationDataDirectory, WorkSpaceIdentifier) ->
//!   Option<PathBuf>`: publishes `WorkSpaceMementoPath` for the workspace,
//!   loads the persisted snapshot with the crash-safe best-effort
//!   `MementoStore::Load` loader (over `Hosted::Persistence`) and installs it
//!   into `Configuration.MementoWorkSpaceStorage`. Under `ReactorMementos` it
//!   seeds the workspace handle's initial snapshot with `SeedInitial` while the
//!   actor has not started yet and falls back to the typed `ReplaceAll` command
//!   through `SetWorkSpaceMemento` once the actor is running. For an empty or
//!   `NO_WORKSPACE` identifier it clears `WorkSpaceMementoPath` to `None` and
//!   resets the in-memory workspace snapshot to empty so the previous
//!   workspace's keys cannot leak into a window without a workspace.
//! - `Boot(&ApplicationState, ApplicationDataDirectory) -> Option<PathBuf>`:
//!   synchronous boot hook for a workspace seeded before Tauri setup (initial
//!   folders from `Binary::Main::Entry::State::Prepare`). When
//!   `GetWorkSpaceIdentifier` yields a real workspace it publishes the path and
//!   hydrates the snapshot through the synchronous default-map replacement or
//!   `ReactorMementos` `SeedInitial` (the actor has not started at boot); an
//!   empty window resolves `NO_WORKSPACE` and leaves `WorkSpaceMementoPath` as
//!   `None` and the snapshot empty.
//! - `Sync(&ApplicationState, ApplicationDataDirectory, WorkSpaceIdentifier) ->
//!   Option<PathBuf>`: synchronous counterpart of `Fn` for the default
//!   (`not(ReactorWorkspaceState)`) folder-update paths. It publishes the path,
//!   loads the persisted snapshot and installs it (or clears both for an empty
//!   or `NO_WORKSPACE` identifier). Under `ReactorMementos` it seeds the handle
//!   with `SeedInitial` while the actor has not started; if the actor is
//!   already running, it schedules the typed replacement on the current Tokio
//!   runtime as a best effort.
//! - `Reconcile` / `SyncReconcile(&ApplicationState, ApplicationDataDirectory,
//!   PreviousIdentifier) -> Option<PathBuf>`: compare the current
//!   `GetWorkSpaceIdentifier` with the identifier captured before the folder
//!   change. A changed identity repoints the path and replaces the snapshot
//!   through `Fn` / `Sync`; the `NO_WORKSPACE` sentinel always clears the path
//!   and resets the snapshot; an unchanged real workspace identity is a no-op
//!   that preserves the live in-memory snapshot (so adding or removing a
//!   non-identity folder does not re-read stale disk state over live edits).
//! - `MUST` publish the path before loading and installing so a flush or
//!   debounced write triggered while hydrating targets the new workspace file,
//!   and MUST NOT hold the `WorkSpaceMementoPath` lock across an `.await`.
//!
//! ## Limits
//!
//! - `CreateUntitledWorkSpace` only writes the `.code-workspace` file; an
//!   untitled workspace gets a path here when it is entered through
//!   `Workspaces::EnterWorkSpace` like any other workspace file.
//! - Folder-only open/add and close-to-empty flows reconcile through
//!   `WorkSpaceState::WorkSpaceDelta::{UpdateWorkSpaceFoldersAndNotify,
//!   UpdateWorkSpaceFoldersAndBroadcast}`; callers that mutate folders through
//!   some other path must call `Reconcile` / `SyncReconcile` themselves.
//! - `Sync` cannot await a `ReactorMementos` actor that has already started; in
//!   that combination (without `ReactorWorkspaceState`) the replacement is
//!   scheduled on the current Tokio runtime, so ordering with an immediate
//!   following live write is best effort.
//! - Concurrent `EnterWorkSpace` calls are last-writer-wins; no lock serializes
//!   the read-load-install sequence.
//! - The `DefaultHasher` digest is not cryptographic and is not guaranteed
//!   stable across Rust versions.
//! - Hydration does not emit `sky://storage/changed`; the workbench reads the
//!   hydrated map through `storage:getItems` after `sky://workspace/enter`.

/// Sentinel identifier returned by `GetWorkSpaceIdentifier` with no workspace.
const NoWorkSpaceIdentifier:&str = "NO_WORKSPACE";

/// Derives the workspace memento file path for `WorkSpaceIdentifier`.
pub fn Path(
	ApplicationDataDirectory:&std::path::Path,

	WorkSpaceIdentifier:&str,
) -> Option<std::path::PathBuf> {

	if WorkSpaceIdentifier.is_empty()

		|| WorkSpaceIdentifier == NoWorkSpaceIdentifier
	{
		return None;
	}

	Some(crate::ApplicationState::Internal::PathResolution::Fn(
		ApplicationDataDirectory,

		false,

		WorkSpaceIdentifier,
	))
}

/// Publishes the workspace memento path and hydrates (or resets) the workspace
/// memento snapshot.
pub async fn Fn(
	app_state:&ApplicationState,

	ApplicationDataDirectory:&std::path::Path,

	WorkSpaceIdentifier:&str,
) -> Option<std::path::PathBuf> {

	let Some(WorkSpacePath) =
		Path(ApplicationDataDirectory, WorkSpaceIdentifier)

	else {
		{
			*app_state.WorkSpaceMementoPath.lock() = None;
		}

		Install(app_state, BBTreeMap::new()).await;

		dev_log!(
			"lifecycle",

			"[Lifecycle] [Memento] Workspace memento path cleared \
			 (identifier '{}')",
			WorkSpaceIdentifier
		);

		return None;
	};

	{
		*app_state.WorkSpaceMementoPath.lock() = Some(WorkSpacePath.clone());
	}

	let Loaded = MementoStore::Load(&WorkSpacePath);

	if !Loaded.is_empty() {
		dev_log!(
			"lifecycle",

			"[Lifecycle] [Memento] Hydrated WorkSpaceMemento ({} keys) from {}",

			Loaded.len(),

			WorkSpacePath.display()
		);
	}

	Install(app_state, Loaded).await;

	dev_log!(
		"lifecycle",

		"[Lifecycle] [Memento] WorkSpaceMementoPath: {}",

		WorkSpacePath.display()
	);

	Some(WorkSpacePath)
}

/// Synchronous counterpart of `Fn`: publishes the workspace memento path and
/// hydrates (or resets) the workspace memento snapshot without awaiting.
///
/// Used by default-mode (`not(ReactorWorkspaceState)`) folder updates so the
/// path and snapshot are settled before the workspace change is broadcast.
pub fn Sync(
	app_state:&ApplicationState,

	ApplicationDataDirectory:&std::path::Path,

	WorkSpaceIdentifier:&str,
) -> Option<std::path::PathBuf> {

	let Some(WorkSpacePath) =
		Path(ApplicationDataDirectory, WorkSpaceIdentifier)

	else {
		{
			*app_state.WorkSpaceMementoPath.lock() = None;
		}

		InstallSync(app_state, BBTreeMap::new());

		dev_log!(
			"lifecycle",

			"[Lifecycle] [Memento] Workspace memento path cleared \
			 (identifier '{}')",
			WorkSpaceIdentifier
		);

		return None;
	};

	{
		*app_state.WorkSpaceMementoPath.lock() = Some(WorkSpacePath.clone());
	}

	let Loaded = MementoStore::Load(&WorkSpacePath);

	if !Loaded.is_empty() {
		dev_log!(
			"lifecycle",

			"[Lifecycle] [Memento] Hydrated WorkSpaceMemento ({} keys) from {}",

			Loaded.len(),

			WorkSpacePath.display()
		);
	}

	InstallSync(app_state, Loaded);

	dev_log!(
		"lifecycle",

		"[Lifecycle] [Memento] WorkSpaceMementoPath: {}",

		WorkSpacePath.display()
	);

	Some(WorkSpacePath)
}

/// Reconciles the workspace memento with the identity derived from the current
/// workspace state after a folder change.
///
/// `PreviousIdentifier` must be captured with `GetWorkSpaceIdentifier` before
/// the folder list (or configuration path) changes. A changed identity
/// repoints the path and hydrates the new workspace's snapshot; the
/// `NO_WORKSPACE` sentinel always clears the path and resets the snapshot; an
/// unchanged real identity is a no-op that preserves the live snapshot.
pub async fn Reconcile(
	app_state:&ApplicationState,

	ApplicationDataDirectory:&std::path::Path,

	PreviousIdentifier:&str,
) -> Option<std::path::PathBuf> {

	let CurrentIdentifier = CurrentIdentifier(app_state);

	if CurrentIdentifier == PreviousIdentifier
		&& CurrentIdentifier != NoWorkSpaceIdentifier
	{
		return app_state.WorkSpaceMementoPath.lock().clone();
	}

	Fn(app_state, ApplicationDataDirectory, &CurrentIdentifier).await
}

/// Synchronous counterpart of `Reconcile` for default-mode folder updates.
pub fn SyncReconcile(
	app_state:&ApplicationState,

	ApplicationDataDirectory:&std::path::Path,

	PreviousIdentifier:&str,
) -> Option<std::path::PathBuf> {

	let CurrentIdentifier = CurrentIdentifier(app_state);

	if CurrentIdentifier == PreviousIdentifier
		&& CurrentIdentifier != NoWorkSpaceIdentifier
	{
		return app_state.WorkSpaceMementoPath.lock().clone();
	}

	Sync(app_state, ApplicationDataDirectory, &CurrentIdentifier)
}

/// Resolves the current workspace identifier, falling back to the
/// `NO_WORKSPACE` sentinel when it cannot be derived.
fn CurrentIdentifier(app_state:&ApplicationState) -> String {

	app_state.GetWorkSpaceIdentifier().unwrap_or_else(|Error| {
		dev_log!(
			"lifecycle",

			"warn: [Lifecycle] [Memento] Workspace identifier unavailable: {}",

			Error
		);

		NoWorkSpaceIdentifier.to_string()
	})
}

/// Publishes the workspace memento path for an already-seeded workspace at boot
/// and hydrates its snapshot synchronously.
///
/// Returns the published path, or `None` when no workspace is seeded (the
/// `NO_WORKSPACE` sentinel) so an empty window keeps no workspace path.
pub fn Boot(
	app_state:&ApplicationState,

	ApplicationDataDirectory:&std::path::Path,
) -> Option<std::path::PathBuf> {

	let WorkSpaceIdentifier =
		app_state.GetWorkSpaceIdentifier().unwrap_or_else(|Error| {
			dev_log!(
				"lifecycle",

				"warn: [Lifecycle] [Memento] Workspace identifier unavailable \
				 at boot: {}",
				Error
			);

			NoWorkSpaceIdentifier.to_string()
		});

	let WorkSpacePath = Path(ApplicationDataDirectory, &WorkSpaceIdentifier)?;

	{
		*app_state.WorkSpaceMementoPath.lock() = Some(WorkSpacePath.clone());
	}

	let Loaded = MementoStore::Load(&WorkSpacePath);

	if !Loaded.is_empty() {
		dev_log!(
			"lifecycle",

			"[Lifecycle] [Memento] Hydrated WorkSpaceMemento ({} keys) from {}",

			Loaded.len(),

			WorkSpacePath.display()
		);
	}

	#[cfg(not(feature = "ReactorMementos"))]
	app_state.Configuration.SetWorkSpaceMemento(Loaded);

	// Boot runs before the environment/runtime exists, so the workspace
	// memento actor has not started: seed its initial snapshot instead of
	// awaiting a command on the Tauri runtime.
	#[cfg(feature = "ReactorMementos")]
	if !app_state.Configuration.MementoWorkSpaceStorage.SeedInitial(Loaded) {
		dev_log!(
			"lifecycle",

			"warn: [Lifecycle] [Memento] Workspace memento reactor already \
			 started; initial workspace hydration skipped"
		);
	}

	dev_log!(
		"lifecycle",

		"[Lifecycle] [Memento] WorkSpaceMementoPath: {}",

		WorkSpacePath.display()
	);

	Some(WorkSpacePath)
}

/// Installs `Loaded` into the workspace memento scope, seeding the reactor
/// handle when its actor has not started yet.
async fn Install(app_state:&ApplicationState, Loaded:BBTreeMap<String, Value>) {

	#[cfg(not(feature = "ReactorMementos"))]
	{
		app_state.Configuration.SetWorkSpaceMemento(Loaded);
	}

	#[cfg(feature = "ReactorMementos")]
	{
		let Handle = &app_state.Configuration.MementoWorkSpaceStorage;

		if !Handle.SeedInitial(Loaded.clone()) {
			app_state.Configuration.SetWorkSpaceMemento(Loaded).await;
		}
	}
}

/// Synchronous install used by `Sync`: default mode replaces the map in place,
/// `ReactorMementos` seeds the not-yet-started actor or schedules `ReplaceAll`
/// on the current runtime when the actor is already running.
fn InstallSync(app_state:&ApplicationState, Loaded:BBTreeMap<String, Value>) {

	#[cfg(not(feature = "ReactorMementos"))]
	{
		app_state.Configuration.SetWorkSpaceMemento(Loaded);
	}

	#[cfg(feature = "ReactorMementos")]
	{
		if !(&app_state.Configuration.MementoWorkSpaceStorage)
			.SeedInitial(Loaded.clone())

		{
			let Configuration = app_state.Configuration.clone();

			if Hosted::Execution::Runtime::Available() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,

					async move {
						Configuration.SetWorkSpaceMemento(Loaded).await;
					},
				);
			} else {
				dev_log!(
					"lifecycle",

					"warn: [Lifecycle] [Memento] Workspace memento reactor \
					 already started and no Tokio runtime is current; \
					 synchronous workspace hydration skipped"
				);
			}
		}
	}
}

#[cfg(test)]
#[path = "MementoWorkSpace/Test.rs"]
mod Test;


use serde_json::Value;

use crate::{
	ApplicationState::{
		Internal::Persistence::MementoStore,
		State::ApplicationState::StateApplicationState as ApplicationState,
	},
	dev_log,
};

use bbtree::unsync::BBTreeMap;
