//! # Mountain::IPC::WindServiceHandlers: Wind IPC handler dispatcher
//!
//! ## What this is
//!
//! Dispatcher and sub-module aggregator for Wind service handlers: 31 domain
//! modules (`Cocoon`, `Commands`, `Configuration`, `Debug`, `Encryption`,
//! `Extension`, `ExtensionHost`, `ExtensionLock`, `Extensions`, `FileSystem`,
//! `Git`, `History`, `Keybinding`, `Label`, `Lifecycle`, `ManagedSettings`,
//! `Model`, `NativeDialog`, `NativeHost`, `Navigation`, `Notification`,
//! `Output`, `Search`, `Sky`, `Storage`, `Terminal`, `Themes`, `UI`,
//! `TreeView`, `Update`, `Workspaces`) plus `DispatchMatch` and `Utilities`,
//! with thin forwarding wrappers `mountain_ipc_invoke`,
//! `mountain_ipc_invoke_correlated` and `register_wind_ipc_handlers` all
//! delegating to `DispatchMatch`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Cocoon;

pub mod Commands;

pub mod Configuration;

pub mod Debug;

/// `diagnostic:getBootMarks` - webview performance-mark round-trip.
pub mod Diagnostic;

/// `download:download` - fetch a URL to a local path.
pub mod Download;

pub mod Encryption;

pub mod Extension;

pub mod ExtensionHost;

pub mod ExtensionLock;

pub mod Extensions;

pub mod FileSystem;

pub mod Git;

pub mod History;

pub mod Keybinding;

pub mod Label;

pub mod Lifecycle;

pub mod ManagedSettings;

pub mod Model;

pub mod NativeDialog;

pub mod NativeHost;

pub mod Navigation;

pub mod Notification;

pub mod Output;

pub mod Search;

pub mod Sky;

pub mod Storage;

pub mod Terminal;

pub mod Themes;

pub mod UI;

pub mod TreeView;

pub mod Update;

pub mod Workspaces;

pub mod DispatchMatch;

pub mod Utilities;

// ============================================================================
// Thin forwarding wrappers - all dispatch logic lives in DispatchMatch.rs.
// ============================================================================

/// Forward to the main IPC dispatch function in DispatchMatch.rs.
pub async fn mountain_ipc_invoke(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
	DispatchMatch::mountain_ipc_invoke(
		ApplicationHandle,
		command,
		Arguments,
		None,
	)
	.await
}

/// Correlated entry point: the `correlationID` that arrived as a sibling of
/// `method`/`params` on the wire. Everything the request will need to be
/// cancelled keys off this id - see `IPC::Cancellation`.
pub async fn mountain_ipc_invoke_correlated(
	ApplicationHandle:tauri::AppHandle,

	command:String,

	Arguments:Vec<serde_json::Value>,

	CorrelationID:Option<String>,
) -> Result<serde_json::Value, String> {
	DispatchMatch::mountain_ipc_invoke(
		ApplicationHandle,
		command,
		Arguments,
		CorrelationID,
	)
	.await
}

/// Forward to handler registration in DispatchMatch.rs.
pub fn register_wind_ipc_handlers(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<(), String> {
	DispatchMatch::register_wind_ipc_handlers(ApplicationHandle)
}
