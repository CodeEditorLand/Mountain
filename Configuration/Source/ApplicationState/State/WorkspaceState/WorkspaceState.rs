//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkspaceState: workspace state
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
//! - `GetWindowState() -> WindowStateDTO` / `SetWindowState(<Struct>)`: read and
//!   write the window presentation state.
//! - `SetWindowFocused(<Focused>) -> WindowFocusTransition`: records one Tauri
//!   `WindowEvent::Focused` for the main window: writes `IsFocused` and derives
//!   `IsActive` from it, returning the updated `WindowStateDTO` plus whether
//!   focus and active changed (`FocusedChanged`/`ActiveChanged`). State
//!   machine: `Focused -> Active/Inactive -> Notified`; this module performs
//!   the state step and the caller (`Binary/Main/AppLifecycle/Close.rs`) sends
//!   the ext-host notifications when the flags changed.
//! - `MUST` compare folders by `URI` when computing the delta, so re-indexing
//!   does not emit spurious add/remove pairs.
//! - `MUST` keep the folder list, configuration path, window state and active
//!   document URI behind one mutex (`Inner: Arc<Mutex<Workspace>>`); the trust
//!   flag is a standalone `AtomicBool` and orders with nothing.
//!
//! ## Limits
//!
//! - In-memory only: nothing is persisted and no change event is emitted here;
//!   callers own downstream events such as `$deltaWorkSpaceFolders` and
//!   `onDidChangeWorkspaceFolders`. Persistence and hydration of the trust
//!   decision are owned by `Environment::WorkspaceProvider`.
//! - The trust flag uses `Relaxed` atomic ordering and provides no ordering
//!   with other memory.
//! - Getters clone the value out of the lock (`GetWorkSpaceFolders`,
//!   `GetWindowState`, `GetConfigurationPath`, `GetActiveDocumentURI`).
//! - Only the main window is tracked; Tauri's `Focused` is the only focus
//!   signal wired here (no separate occlusion/minimize event), so `IsActive`
//!   mirrors `IsFocused` and auxiliary windows are not tracked.
//! - `SetWindowFocused` leaves `IsFullScreen` and `ZoomLevel` untouched;
//!   fullscreen and zoom are not derived from focus events.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering as AtomicOrdering;
use parking_lot::Mutex;
use crate::ApplicationState::DTO::Surface::WindowStateDTO::Struct as WindowStateDTO;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::dev_log;

/// Workspace state containing all workspace-related fields.
#[derive(Clone)]
pub struct Struct {
	/// Workspace record behind one mutex.
	Inner:Arc<Mutex<Workspace::Struct>>,

	/// Workspace trust status (security).
	IsTrusted:Arc<AtomicBool>,
}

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
