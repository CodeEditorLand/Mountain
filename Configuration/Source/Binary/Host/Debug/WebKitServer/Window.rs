//! # LibraryMountain::Binary::Host::Debug::WebKitServer::Window: renderer window storage
//!
//! ## Contract
//!
//! - `Static`: `Lazy<Mutex<Option<Arc<WebviewWindow<Wry>>>>>` holding the
//!   renderer webview window handle installed by `WebKitServer::Fn`.
//!
//! ## Limits
//!
//! - Stores at most one window; replaced on each `Fn` call.

/// Global storage for the webview window used by the debug server.
pub(super) static Static:Lazy<Mutex<Option<Arc<WebviewWindow<Wry>>>>> =
	Lazy::new(|| Mutex::new(None));

use std::sync::{Arc, Mutex};

use once_cell::sync::Lazy;

use tauri::{WebviewWindow, Wry};
