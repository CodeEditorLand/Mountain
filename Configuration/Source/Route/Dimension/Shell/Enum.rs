//! # LibraryMountain::Route::Dimension::Shell::Enum: shell dimension values

/// Shell values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// Mountain's wry webview (never Electron).
	Tauri,

	/// A normal browser tab.
	Browser,

	/// No UI, just the Node server (headless).
	Node,

	/// Legacy Electron shell (not a target).
	Electron,
}
