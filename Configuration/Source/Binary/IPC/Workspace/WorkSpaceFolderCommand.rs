//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand: workspace folder IPC
//!
//! ## Contract
//!
//! - `MountainWorkSpaceOpenFolder::MountainWorkSpaceOpenFolder(AppHandle,
//!   State<Arc<ApplicationState>>, Vec<String>) ->
//!   Result<Vec<WorkSpaceFolderPayload>, String>`: validates each path,
//!   replaces the folder set, broadcasts the change and returns the new list.
//! - `MountainWorkSpaceListFolders::MountainWorkSpaceListFolders(State<Arc<ApplicationState>>) ->
//!   Result<Vec<WorkSpaceFolderPayload>, String>`: returns the current folder
//!   set without mutating state.
//! - `MountainWorkSpaceCloseAllFolders::MountainWorkSpaceCloseAllFolders(AppHandle, State<Arc<ApplicationState>>)
//!   -> Result<Value, String>`: clears the set, broadcasts the removal and
//!   returns `Value::Null`.
//! - Refuses an empty path list, a malformed `file:` URL, a non-directory path
//!   and a URL build failure with `Err(String)` before mutating the set
//!   (mechanism: `Result` via `?`, `M!` guard and `map_err`).
//!
//! ## Limits
//!
//! - A path that cannot be canonicalised falls back to the raw path rather than
//!   failing.
//! - Does not verify the caller is a trusted webview beyond Tauri IPC.
//! - `External contract:` the `#[tauri::command]` names are the wire names.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// JSON-serialisable workspace folder payload.
pub mod WorkSpaceFolderPayload;

/// Open one or more workspace folders.
pub mod MountainWorkSpaceOpenFolder;

/// Return the current workspace folder set.
pub mod MountainWorkSpaceListFolders;

/// Close every workspace folder.
pub mod MountainWorkSpaceCloseAllFolders;
