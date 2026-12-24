//! # LibraryMountain::Shim::NativeBus: direct handlers for swallowed IPC methods
//!
//! ## Contract
//!
//! - `Handle::Fn(&AppHandle, &str, &[Value]) -> Result<Value, String>`: routes a
//!   swallowed IPC method to a direct native handler.
//! - `file:{read,write,stat,delete,mkdir,readdir}` MUST use `tokio::fs`;
//!   `terminal:write` and `terminal:resize` MUST use the runtime terminal
//!   provider; `statusbar:set` MUST emit `sky:statusbar:set`; `telemetry:*`
//!   MUST return `null` and be discarded.
//! - `search:*` MUST return an empty result set.
//! - `dialog:showOpenDialog` MUST delegate to `NativeDialog::ShowOpenDialog`
//!   and unwrap `filePaths` to a bare array; `dialog:showSaveDialog` MUST
//!   delegate to `NativeHost::ShowSaveDialogUI` (bare path or `null`);
//!   `dialog:showMessageBox` MUST delegate to `NativeHost::ShowMessageBox`; any
//!   other `dialog:*` submethod acknowledges with `null`.
//! - Refuses an unknown method with `Err` (mechanism: `match` fallthrough);
//!   refuses missing parameters and handler failures with `Err(String)`.
//!
//! ## Limits
//!
//! - Search stays an empty ack here; the `SearchRouter` owns real search.
//! - Dialog submethods other than open/save/message-box are acknowledged with
//!   `null` rather than dispatched.
//! - Does not convert handler failures into structured errors; every error is a
//!   `String`.

pub mod Dialog;

pub mod File;

pub mod Handle;

pub mod Search;

pub mod StatusBar;

pub mod Terminal;
