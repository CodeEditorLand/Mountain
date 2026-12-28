//! # LibraryMountain::Route::Dimension::Workbench::Enum: workbench dimension values

/// Workbench values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {

	/// Vanilla `server-main.js` + `webClientServer.js` serves the
	/// workbench.
	Server,

	/// Compiled tree served by Mountain's localhost plugin (or static
	/// server).
	Static,

	/// Vite/Astro bundles the workbench into the webview.
	Bundled,

	/// The Astro shell (`Workbench/Mountain.astro` + Sky bridge + Wind
	/// shims).
	Sky,

	/// Tauri asset/embed protocol (no HTTP server).
	Embedded,

	/// Remote web workbench (remote server / tunnel URL).
	RemoteWeb,

	/// Legacy Electron workbench.
	Desktop,

	/// Headless: no workbench UI.
	None,
}
