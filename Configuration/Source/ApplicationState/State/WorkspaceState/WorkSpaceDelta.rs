//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta: workspace folder delta dispatch
//!
//! ## Contract
//!
//! - `DispatchDeltaWorkSpaceFolders(<Added>, <Removed>, <Workspace>) -> ()`
//!   (async): sends `$deltaWorkSpaceFolders` with `{added, removed, workspace}`
//!   to the `cocoon-main` sidecar; `workspace` is the full vanilla
//!   `IWorkspaceData` shape (`null` when no folder is open) so the vanilla
//!   extension host can call `ExtHostWorkspace.$acceptWorkspaceData`.
//! - `UpdateWorkSpaceFoldersAndNotify(<ApplicationState>, <Folders>) -> ()`:
//!   replaces the folders through `SetWorkSpaceFoldersReturnDelta` and spawns
//!   the delta on the current tokio runtime. Under `ReactorWorkspaceState` it
//!   is an `async fn` that awaits the reactor write before dispatching; the
//!   default mode signature is synchronous.
//! - `UpdateWorkSpaceFoldersAndBroadcast(<ApplicationHandle>,
//!   <ApplicationState>, <Folders>, <ClearConfigurationPath>) -> ()`: as
//!   `...AndNotify`, and also emits `sky://workspaces/changed` with `{added,
//!   folders, removed}` and prepends the added folders to
//!   `RecentlyOpened.json`. When `ClearConfigurationPath` is true the
//!   configuration path is cleared before replacing folders (folder-only open
//!   and close-to-empty flows); `EnterWorkSpace` passes false because it sets
//!   and hydrates its configuration path itself. Under `ReactorWorkspaceState`
//!   it is an `async fn`; the default mode signature is synchronous.
//! - Both update helpers take the full `ApplicationState` and reconcile the
//!   workspace memento after replacing folders, before notifying/broadcasting:
//!   the workspace identifier is captured before the change and, when it
//!   changes, `MementoWorkSpace::Reconcile` repoints `WorkSpaceMementoPath` and
//!   replaces (or resets) the workspace snapshot. Closing to an empty window
//!   (`NO_WORKSPACE`) clears the path and snapshot; opening or adding the first
//!   folder of a folder-only workspace derives the identifier from the folder
//!   URI and hydrates it. An unchanged identity leaves the live snapshot
//!   untouched.
//! - `MUST` mutate the state before notifying: the delta comes from
//!   `SetWorkSpaceFoldersReturnDelta`, so a failed notification never rolls the
//!   mutation back.
//! - Refuses an empty delta: no notification, emit or write happens (mechanism:
//!   `match` on both lists empty).
//!
//! ## Limits
//!
//! - Notification, emit and file-write failures are logged and swallowed, not
//!   propagated.
//! - `RecentlyOpened.json` keeps at most 50 entries, deduped by URI.
//! - The update functions drop the delta when no tokio runtime is current; only
//!   `...AndNotify` logs that case.
//!
//! Cohesive mechanism: `UpdateWorkSpaceFoldersAndNotify` and
//! `UpdateWorkSpaceFoldersAndBroadcast` both reconcile the workspace memento
//! through `WorkspaceMemento` and spawn `DispatchDeltaWorkSpaceFolders`, with
//! `FolderToWire`, `WorkspaceWire` and `PersistRecentlyOpened` as private
//! helpers.

mod FolderToWire;

mod WorkspaceWire;

pub mod DispatchDeltaWorkSpaceFolders;

pub mod UpdateWorkSpaceFoldersAndNotify;

pub mod UpdateWorkSpaceFoldersAndBroadcast;

mod PersistRecentlyOpened;

mod WorkspaceMemento;

#[cfg(test)]
mod Test;

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
