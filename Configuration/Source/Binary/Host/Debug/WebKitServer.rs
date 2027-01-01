//! # LibraryMountain::Binary::Host::Debug::WebKitServer: debug HTTP server
//!
//! ## Contract
//!
//! - `Fn(<Window>)`: stores the renderer webview handle; when `DebugServer`
//!   selects the Mountain layer (`1`, `true`, `on`, `yes`, `mountain`, `m`,
//!   `native`, `rust`, `both`, `all`, `dual`), starts the HTTP listener on
//!   `127.0.0.1:<DebugServerPortMountain|DebugServerPort|9933>`; when it
//!   selects Cocoon (`cocoon`, `c`, `eh`, `extension-host`, `node`, `both`,
//!   `all`, `dual`) logs that Cocoon owns its own listener.
//! - `MUST` expose `/health`, `/layers`, `/console`, `/eval`, `/execute`,
//!   `/iframes`, `/commands`, `/command`, `/vscode/diff` and `/extensions`;
//!   renderer eval uses `eval_with_callback` with a 5-second timeout and
//!   Cocoon-targeted requests proxy to `DebugServerPortCocoon` (default 9934).
//! - Refuses release builds by not compiling (mechanism:
//!   `#[cfg(debug_assertions)]` in `Debug.rs`), `DebugServer` off or unknown
//!   values by not starting the listener (mechanism:
//!   `Common::Probe::DebugServer::Mode::Parse::Fn`), and malformed request
//!   lines/bodies or missing parameters with `io::Error` or `400` JSON errors
//!   (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - No authentication or TLS; binds loopback only.
//! - `/iframes` and other eval routes depend on the renderer window being
//!   installed and answering within 5 seconds.
//! - A missing Cocoon listener yields `502` with a JSON error.
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Global webview window storage.
pub mod Window;

/// Main server accept loop.
pub mod StartServer;

/// Handle one HTTP connection and dispatch routes.
pub mod HandleConnection;

/// Evaluate JavaScript in the renderer webview.
pub mod EvalJS;

/// Best-effort forward to the Cocoon debug server.
pub mod ProxyToCocoon;

/// Send a JSON HTTP response.
pub mod SendJSON;

/// Installs the Mountain-layer debug server and stores a reference to the
/// renderer webview window. Called once during app setup in debug builds.
///
/// Activation is gated by the unified `DebugServer` env var (see module
/// docs). When `cocoon`/`both` is selected, this function still installs
/// the window handle (so `/eval` keeps working for proxy requests) but
/// skips starting the Mountain HTTP listener.
pub fn Fn(window: &WebviewWindow<Wry>) {
	// Always store the window: even in cocoon-only mode the eval pipeline
	// stays useful for tests that imported this module directly.
	let mut guard = M!(Locked(self::Window::Static));

	*guard = Some(Arc::new(window.clone()));
	drop(guard);

	let mode = DebugServer::Mode();

	if DebugServer::MountainEnabled(mode) {
		Hosted::Execution::Spawn::Thread("land-thread", 0, || {
			StartServer::Fn()
		})
		.expect("Hosted thread spawn");
	}

	if DebugServer::CocoonEnabled(mode) {
		Hosted::BestEffort_Stderr!(
			"[WebkitDebug] Cocoon layer requested (port {}). Cocoon must \
			 start its own listener.",
			DebugServer::CocoonPort()
		);
	}
}

use std::sync::Arc;

use tauri::{WebviewWindow, Wry};
use Common::Probe::DebugServer;
