//! # LibraryMountain::Route::Table::Profiles: build profiles mapped onto presets

/// Every existing build profile mapped onto a preset (never discarded).
///
/// Mirror of the Water-generated `Kind: "Profile"` rows in
/// `Generated::Index::Route::ROUTES`; kept as a literal tuple table for
/// Maintain's source parser (`Build::Route::Tables`) and the
/// `--no-default-features` fallback. `Test/RouteGenerated.rs` proves it equals
/// the generated rows.
pub const Const:[(&str, &str); 39] = [
	// Existing profiles.
	("bundler-preparation", "Bundled"),

	("debug", "Sidecar"),

	("debug-bundled-all", "Bundled"),

	("debug-browser-bundled", "WorkerBrowser"),

	("debug-electron", "Electron"),

	("debug-electron-bundled", "Electron"),

	("debug-mountain", "Sidecar"),

	("debug-sessions-bundled", "Bundled"),

	("debug-workbench-bundled", "Bundled"),

	("production", "Sidecar"),

	("release", "Sidecar"),

	("web-browser", "ServerBrowser"),

	// Profiles from `Land/.vscode/land-config.json` not listed above
	// (Maintain `Build/Route` lifts them here so none is discarded).
	("oxc-bundle", "Bundled"),

	("swc-bundle", "Bundled"),

	// Proposed route profiles (Variants note).
	("debug-bundled", "Bundled"),

	("debug-embedded", "Embedded"),

	("debug-headless", "Headless"),

	("debug-ipc", "IPC"),

	("debug-minimal", "Minimal"),

	("debug-remote", "Remote"),

	("debug-server", "Server"),

	("debug-sidecar", "Sidecar"),

	("debug-sky", "Sky"),

	("debug-static", "Static"),

	("debug-vine-grpc", "VineGRPC"),

	("debug-vine-grpc-web", "VineGRPCWeb"),

	("debug-worker", "Worker"),

	("production-bundled", "Bundled"),

	("production-embedded", "Embedded"),

	("production-headless", "Headless"),

	("production-ipc", "IPC"),

	("production-minimal", "Minimal"),

	("production-remote", "Remote"),

	("production-server", "Server"),

	("production-sidecar", "Sidecar"),

	("production-sky", "Sky"),

	("production-worker", "Worker"),

	("release-embedded", "Embedded"),

	("release-ipc", "IPC"),
];
