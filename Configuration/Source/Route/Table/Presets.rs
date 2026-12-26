//! # LibraryMountain::Route::Table::Presets: named route presets

/// Named route presets, sorted by name.
///
/// Authored: Water's generated table emits named route rows only for
/// `R1`/`R2`/`R3`/`R42` and omits `Embedded`/`RemoteWeb` from its Combination
/// grid, so the 23 named presets have no generated source.
/// `Test/RouteGenerated.rs` pins each preset's dimensions against the
/// generated rows.
pub const Const:[(&str, &str, &str, &str, &str, &str); 23] = [
	(
		"Bundled",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"BundledVineGRPCWeb",

		"Tauri",

		"Bundled",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	("Electron", "Electron", "Desktop", "ServerNode", "ElectronIPC", "Desktop"),

	(
		"Embedded",

		"Tauri",

		"Embedded",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"Grove",

		"Tauri",

		"Static",

		"GroveWASM",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	(
		"GroveWeb",

		"Browser",

		"Bundled",

		"GroveWASM",

		"WebSocketDirect",

		"Static,ExtensionHost",
	),

	(
		"Headless",

		"Node",

		"None",

		"CocoonNode",

		"WebSocketDirect",

		"ExtensionHost",
	),

	(
		"HeadlessWorker",

		"Node",

		"None",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	("IPC", "Tauri", "Bundled", "CocoonNode", "TauriChannel", "IPC"),

	("Minimal", "Tauri", "Embedded", "None", "TauriIPC", "Static"),

	("Remote", "Tauri", "RemoteWeb", "ServerNode", "ServerWS", "Static"),

	("Server", "Tauri", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerBrowser", "Browser", "Server", "ServerNode", "ServerWS", "Server"),

	("ServerNode", "Node", "Server", "ServerNode", "ServerWS", "Server"),

	(
		"Sidecar",

		"Tauri",

		"Static",

		"CocoonNode",

		"TauriIPC",

		"Static,ExtensionHost",
	),

	("Sky", "Tauri", "Sky", "CocoonNode", "TauriIPC", "Static,ExtensionHost"),

	(
		"SkyVineGRPCWeb",

		"Tauri",

		"Sky",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	("Static", "Tauri", "Static", "None", "TauriIPC", "Static"),

	(
		"VineGRPC",

		"Tauri",

		"Static",

		"CocoonNode",

		"VineGRPC",

		"Static,ExtensionHost",
	),

	(
		"VineGRPCWeb",

		"Tauri",

		"Static",

		"CocoonNode",

		"VineGRPCWeb",

		"Static,ExtensionHost",
	),

	(
		"Worker",

		"Tauri",

		"Static",

		"WebWorker",

		"TauriIPC",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerBrowser",

		"Browser",

		"Bundled",

		"WebWorker",

		"WebSocketDirect",

		"Static,ExtensionHostWorker",
	),

	(
		"WorkerVineGRPCWeb",

		"Tauri",

		"Static",

		"WebWorker",

		"VineGRPCWeb",

		"Static,ExtensionHostWorker",
	),
];
