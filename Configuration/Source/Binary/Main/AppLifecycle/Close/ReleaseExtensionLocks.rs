//! # LibraryMountain::Binary::Main::AppLifecycle::Close::ReleaseExtensionLocks: release window locks
//!
//! ## Contract
//!
//! - `Fn(Window)`: releases every extension lock and waiter owned by the closing
//!   window through IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lifecycle::Release_Window::Fn.
//!
//! ## Limits
//!
//! - Releases the actual label, main and 1; cheap no-op for unknown ids.

use crate::dev_log;

/// Releases every extension lock and waiter owned by the closing window.
///
/// The workbench's main-process proxy identifies a window by the numeric
/// `windowId` from `ISandboxConfiguration` (`ResolveConfiguration` uses `1`,
/// `nativeHost:getActiveWindowId` answers `1`), while Mountain's initialization
/// data publishes the Tauri window label (`main`). Releasing the actual label,
/// `main` and `1` covers both shapes and is a cheap no-op for identifiers the
/// lock table never saw.
fn ReleaseExtensionLocks(Window:&tauri::WebviewWindow<tauri::Wry>) {
	let Label = Window.label().to_string();

	let mut Released:Vec<String> = Vec::new();

	for ID in [Label.as_str(), "main", "1"] {
		if Released.iter().any(|Each| Each.as_str() == ID) {
			continue;
		}

		Released.push(ID.to_string());

	crate::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Acquire::Lifecycle::Release_Window::Fn(
			ID,
		);
	}

	dev_log!(
		"window",
		"[UI] [Window] Released extension locks for window '{}'",
		Label
	);
}

