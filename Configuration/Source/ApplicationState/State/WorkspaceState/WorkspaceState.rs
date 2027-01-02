//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState: workspace state containing all workspace-related fields
//!
//! ## Contract
//!
//! - `GetTrustStatus() -> bool` / `SetTrustStatus(<Trusted>)`: read and write
//!   the workspace trust flag.
//! - `GetConfigurationPath() -> Option<PathBuf>` /
//!   `SetConfigurationPath(<Path>)`: read and write the workspace configuration
//!   path.
//! - `GetActiveDocumentURI() -> Option<String>` /
//!   `SetActiveDocumentURI(<URI>)`: read and write the active document URI.
//! - `GetWorkSpaceFolders() -> Vec<WorkSpaceFolderStateDTO>` /
//!   `SetWorkSpaceFolders(<Folders>)`: read and replace the folder list.
//! - `SetWorkSpaceFoldersReturnDelta(<Folders>) -> (<Added>, <Removed>)`:
//!   atomically replace the folder list and return the URI-based added and
//!   removed delta.
//! - `GetWindowState() -> WindowStateDTO` / `SetWindowState(<Struct>)`: read
//!   and write the window presentation state.
//! - `SetWindowFocused(<Focused>) -> WindowFocusTransition`: records one Tauri
//!   `WindowEvent::Focused` for the main window: writes `IsFocused` and derives
//!   `IsActive` from it, returning the updated `WindowStateDTO` plus whether
//!   focus and active changed (`FocusedChanged`/`ActiveChanged`). State
//!   machine: `Focused -> Active/Inactive -> Notified`; this module performs
//!   the state step and the caller (`Binary/Main/AppLifecycle/Close.rs`) sends
//!   the ext-host notifications when the flags changed.
//! - `MUST` compare folders by `URI` when computing the delta, so re-indexing
//!   does not emit spurious add/remove pairs.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorWorkspaceState")`): the folder list,
//!     configuration path, window state and active document URI live behind one
//!     `Arc<Mutex<Workspace::WorkspaceStateWorkspace>>`; the trust flag is a
//!     standalone `AtomicBool` and orders with nothing. Every reader and writer
//!     is synchronous.
//!   - `ReactorWorkspaceState`: the whole workspace aggregate (folders, trust,
//!     configuration path, active document URI, window state) is owned by one
//!     typed `Reactor::WorkspaceStateReactor::WorkspaceStateReactor`, reached
//!     through a cheaply cloneable `Reactor::Handle::Handle`. There is no
//!     `Arc<Mutex<Workspace>>` in this path. Reads stay synchronous and borrow
//!     the latest immutable `Arc<Reactor::Snapshot::ReactorSnapshotRowType>`
//!     published to `Reactor::Latest` with no lock; writes are typed commands
//!     sent to the owning actor, which replaces its owned aggregate, publishes
//!     a new snapshot and then replies. `Default` never spawns a task: the
//!     actor starts lazily on the first async write, so
//!     `WorkspaceState::default()` is valid outside a Tokio runtime.
//!
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorWorkspaceState` the writers `SetTrustStatus`,
//!   `SetConfigurationPath`, `SetActiveDocumentURI`, `SetWorkSpaceFolders`,
//!   `SetWorkSpaceFoldersReturnDelta`, `SetWindowState` and `SetWindowFocused`
//!   are `async fn`: each awaits its actor reply, so the write (and the
//!   returned delta/transition) is complete when the future resolves. Their
//!   default-mode signatures and bodies are unchanged. Direct callers in
//!   Mountain are updated with `#[cfg]` branches in both modes.
//! - All readers (`GetTrustStatus`, `GetConfigurationPath`,
//!   `GetActiveDocumentURI`, `GetWorkSpaceFolders`, `GetWindowState`) keep
//!   their synchronous signatures in both modes.
//!
//! ## Limits
//!
//! - In-memory only: nothing is persisted and no change event is emitted here;
//!   callers own downstream events such as `$deltaWorkSpaceFolders` and
//!   `onDidChangeWorkspaceFolders`. Persistence and hydration of the trust
//!   decision are owned by `Environment::WorkspaceProvider`.
//! - Default mode: the trust flag uses `Relaxed` atomic ordering and provides
//!   no ordering with other memory.
//! - Getters clone the value out of the lock (`GetWorkSpaceFolders`,
//!   `GetWindowState`, `GetConfigurationPath`, `GetActiveDocumentURI`); in
//!   reactor mode they clone out of the latest immutable snapshot instead.
//! - Only the main window is tracked; Tauri's `Focused` is the only focus
//!   signal wired here (no separate occlusion/minimize event), so `IsActive`
//!   mirrors `IsFocused` and auxiliary windows are not tracked.
//! - `SetWindowFocused` leaves `IsFullScreen` and `ZoomLevel` untouched;
//!   fullscreen and zoom are not derived from focus events.
//! - Reactor mode starts at most one Tokio task for the workspace aggregate, on
//!   the first async write; a state that is only read never starts a task.

/// Workspace state containing all workspace-related fields.
#[cfg(not(feature = "ReactorWorkspaceState"))]
#[derive(Clone)]
pub struct WorkspaceStateWorkspaceStateRow {
	/// Workspace record behind one mutex.
	Inner: Arc<Mutex<Workspace::WorkspaceStateWorkspace>>,

	/// Workspace trust status (security).
	IsTrusted: Arc<AtomicBool>,
}

/// Workspace state containing all workspace-related fields.
///
/// `ReactorWorkspaceState` mode: one cheaply cloneable handle to the typed
/// workspace-state reactor that solely owns the aggregate.
#[cfg(feature = "ReactorWorkspaceState")]
#[derive(Clone)]
pub struct WorkspaceStateWorkspaceStateRow {
	/// Handle to the workspace-state reactor.
	Handle: Reactor::Handle::Handle,
}

#[cfg(not(feature = "ReactorWorkspaceState"))]
mod Workspace;

pub mod WindowFocusTransition;

pub mod ImplDefault;

pub mod GetTrustStatus;

pub mod SetTrustStatus;

pub mod GetConfigurationPath;

pub mod SetConfigurationPath;

pub mod GetActiveDocumentURI;

pub mod SetActiveDocumentURI;

pub mod GetWorkSpaceFolders;

pub mod SetWorkSpaceFolders;

pub mod SetWorkSpaceFoldersReturnDelta;

pub mod GetWindowState;

pub mod SetWindowState;

pub mod SetWindowFocused;

/// Typed workspace-state reactor (only compiled under
/// `ReactorWorkspaceState`).
#[cfg(feature = "ReactorWorkspaceState")]
pub mod Reactor;

#[cfg(all(test, not(feature = "ReactorWorkspaceState")))]
mod Test;

#[cfg(not(feature = "ReactorWorkspaceState"))]
use std::sync::{
	Arc,
	atomic::{AtomicBool, Ordering as AtomicOrdering},
};

#[cfg(not(feature = "ReactorWorkspaceState"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorWorkspaceState"))]
use crate::{
	ApplicationState::DTO::{
		Surface::WindowStateDTO::SurfaceWindowStateDTORowType as WindowStateDTO,
		Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	},
	dev_log,
};
