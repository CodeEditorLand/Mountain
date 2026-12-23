//! # LibraryMountain::Route: the build-organization Route record and route branches
//!
//! ## Contract
//!
//! - Dimensions: `Shell` (`Tauri`, `Browser`, `Node`, `Electron`), `Workbench`
//!   (`Server`, `Static`, `Bundled`, `Sky`, `Embedded`, `RemoteWeb`, `Desktop`,
//!   `None`), `ExtensionHost` (`ServerNode`, `CocoonNode`, `CocoonInProcess`,
//!   `GroveWASM`, `WebWorker`, `None`), `Transport` (`ServerWS`, `TauriIPC`,
//!   `TauriChannel`, `TauriEvents`, `WebSocketDirect`, `VineGRPC`,
//!   `VineGRPCWeb`, `ElectronIPC`, `None`) and `Compile` (list of Rest/Sky
//!   flavours).
//! - `Struct` is the resolved route record: `Route` (preset name), the four
//!   dimensions and `Compile`.
//! - `Preset(Name) -> Option<Struct>`: the named route presets (R1-R5, R7,
//!   R12/R20, R21/R23/R30/R31/R33/R38/R40/R43 families).
//! - `Profile_Route(Profile) -> Option<Struct>` and `Overlay_Route(Overlay) ->
//!   Option<Struct>`: every existing build profile and `.env.Land.*` overlay is
//!   preserved as a mapping onto a preset (tier-only overlays return `None` and
//!   keep the route unchanged); no configuration is discarded.
//! - Source Of Truth: `Profile_Route` and `Overlay_Route` derive their rows
//!   from the Water-generated `Generated::Index::Route::ROUTES` table (`Kind:
//!   "Profile"` and `Kind: "Overlay"`) when `Water_Generated` is on. The
//!   literal `PROFILES` and `OVERLAYS` tables remain the
//!   `--no-default-features` fallback and the tuple record Maintain's
//!   `Build::Route::Tables` parses; `Test/RouteGenerated.rs` pins both against
//!   the generated rows. `PRESETS` (23) stays authored: Water emits named rows
//!   only for `R1`/`R2`/`R3`/`R42` and its Combination grid omits `Embedded`
//!   and `RemoteWeb`, so the 23 named presets have no generated source.
//! - `From_Pairs(Values) -> Result<Struct, String>` / `From_Env()`: start from
//!   `LandRoute` (preset) or `LandProfile` (profile mapping), default
//!   `Sidecar`, then apply `LandShell`, `LandWorkbench`, `LandExtensionHost`,
//!   `LandTransport`, `LandCompile` (comma separated) overrides; an unknown
//!   value refuses with `Invalid_Route: <Field>=<value>: ...` naming the field.
//! - `Validate(Route) -> Result<(), String>`: checks the Route-Matrix
//!   invariants and refuses an invalid combination naming the field.
//! - `Resolve() -> Result<Struct, String>`: `From_Env` + `Validate`.
//! - Branches: `Server_Branch` (`Workbench=Server`), `Embedded_Branch`
//!   (`Workbench=Embedded`), `Spawns_Cocoon` (`ExtensionHost` is `CocoonNode`
//!   or `CocoonInProcess`), `Uses_Shims` (`Workbench` is `Static`, `Sky`,
//!   `Bundled` or `Embedded`; `Server`/`RemoteWeb`/`None` skip the Wind/Sky
//!   shims), `Uses_Localhost` (`Workbench` is not `Embedded`), and
//!   `Initial_URL(Route, LocalhostURL, ServerURL, Query)`.
//! - `Dev_URL() -> String`: reads `LandDevURL` (trimmed, empty when unset);
//!   `Initial_URL` returns `<LandDevURL>/` (or `<LandDevURL>/?<Query>` when
//!   `Query` is non-empty) before delegating to `Initial_URL_With` whenever
//!   `LandDevURL` is set, bypassing the localhost plugin's embedded asset map.
//!   `Initial_URL_With` keeps its signature and existing `RemoteWeb`/`Server`/
//!   `Embedded`/localhost behaviour unchanged.
//! - `MUST NOT` duplicate the dimension spellings: every consumer reads
//!   `Route::Struct` resolved once at boot.
//!
//! ## Limits
//!
//! - Does not spawn processes or read files: `Binary::Main` /
//!   `ProcessManagement::ServerManagement` own the side effects.
//! - Does not validate that the Rest tree or Cocoon bundle exists.
//! - `From_Env` reads only the `Land*` route keys; tier knobs stay in their own
//!   env surface.
//! - Legacy route values (`Electron` shell, `Desktop` workbench, `ElectronIPC`,
//!   `TauriEvents`) are preserved for profile/overlay mapping and refused
//!   unless their matching dimensions hold (`TauriEvents` only with
//!   `Workbench=Sky`, `Desktop` only with `Shell=Electron`).
//! - `VineGRPC` is accepted only with `Shell=Tauri` and `Workbench` `Static`,
//!   `Bundled`, `Sky` or `Embedded`; `VineGRPCWeb` is accepted with
//!   `Shell=Tauri` or `Shell=Browser` and the same four workbenches. `Server`/
//!   `RemoteWeb` keep `ServerWS`, `Desktop` keeps `ElectronIPC`, `None` keeps
//!   `WebSocketDirect`/`None`, and Node routes keep `WebSocketDirect`/`None`
//!   (Browser routes also accept `VineGRPCWeb`).
//! - `PRESETS` stays authored: Water's generated table emits named route rows
//!   only for `R1`/`R2`/`R3`/`R42` and its Combination grid omits `Embedded`
//!   and `RemoteWeb`, so the 23 named presets have no generated source. The
//!   literal `PROFILES`/`OVERLAYS` tuples also stay for Maintain's source
//!   parser and `--no-default-features`.

use std::sync::OnceLock;

use bbtree::unsync::BBTreeMap;

/// Who owns the window.
pub mod Shell {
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

	/// Spelling used in env and logs.
	pub fn As_Str(Value:Enum) -> &'static str {
		match Value {
			Enum::Tauri => "Tauri",

			Enum::Browser => "Browser",

			Enum::Node => "Node",

			Enum::Electron => "Electron",
		}
	}

	/// Parses the env spelling.
	pub fn From_Str(Text:&str) -> Option<Enum> {
		match Text {
			"Tauri" => Some(Enum::Tauri),

			"Browser" => Some(Enum::Browser),

			"Node" => Some(Enum::Node),

			"Electron" => Some(Enum::Electron),

			_ => None,
		}
	}
}

/// How the UI is obtained.
pub mod Workbench {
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

	/// Spelling used in env and logs.
	pub fn As_Str(Value:Enum) -> &'static str {
		match Value {
			Enum::Server => "Server",

			Enum::Static => "Static",

			Enum::Bundled => "Bundled",

			Enum::Sky => "Sky",

			Enum::Embedded => "Embedded",

			Enum::RemoteWeb => "RemoteWeb",

			Enum::Desktop => "Desktop",

			Enum::None => "None",
		}
	}

	/// Parses the env spelling.
	pub fn From_Str(Text:&str) -> Option<Enum> {
		match Text {
			"Server" => Some(Enum::Server),

			"Static" => Some(Enum::Static),

			"Bundled" => Some(Enum::Bundled),

			"Sky" => Some(Enum::Sky),

			"Embedded" => Some(Enum::Embedded),

			"RemoteWeb" => Some(Enum::RemoteWeb),

			"Desktop" => Some(Enum::Desktop),

			"None" => Some(Enum::None),

			_ => None,
		}
	}
}

/// How the extension host is hosted.
pub mod ExtensionHost {
	/// Extension-host values.
	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
	pub enum Enum {
		/// Vanilla `extensionHostProcess.js` forked by the vanilla server.
		ServerNode,

		/// Vanilla `extensionHostProcess.js` spawned by the Cocoon shim.
		CocoonNode,

		/// Cocoon shim imports the vanilla extension host in-process.
		CocoonInProcess,

		/// Grove WASM extension host (optional, parity unfinished).
		GroveWASM,

		/// `extensionHostWorker.js` (web extensions only).
		WebWorker,

		/// No extension host.
		None,
	}

	/// Spelling used in env and logs.
	pub fn As_Str(Value:Enum) -> &'static str {
		match Value {
			Enum::ServerNode => "ServerNode",

			Enum::CocoonNode => "CocoonNode",

			Enum::CocoonInProcess => "CocoonInProcess",

			Enum::GroveWASM => "GroveWASM",

			Enum::WebWorker => "WebWorker",

			Enum::None => "None",
		}
	}

	/// Parses the env spelling.
	pub fn From_Str(Text:&str) -> Option<Enum> {
		match Text {
			"ServerNode" => Some(Enum::ServerNode),

			"CocoonNode" => Some(Enum::CocoonNode),

			"CocoonInProcess" => Some(Enum::CocoonInProcess),

			"GroveWASM" => Some(Enum::GroveWASM),

			"WebWorker" => Some(Enum::WebWorker),

			"None" => Some(Enum::None),

			_ => None,
		}
	}
}

/// How the renderer talks to the main-thread peer.
pub mod Transport {
	/// Transport values.
	#[derive(Clone, Copy, Debug, PartialEq, Eq)]
	pub enum Enum {
		/// Vanilla `IMainProcessService`/`ChannelClient` over WebSocket.
		ServerWS,

		/// Tauri IPC + `MainContext` bridge (current Sky/Wind path).
		TauriIPC,

		/// Vanilla `IMainProcessService`/`ChannelClient` over Tauri IPC
		/// framing.
		TauriChannel,

		/// Legacy `sky://` event bridge only.
		TauriEvents,

		/// Standalone Cocoon over WebSocket (Mist direct path).
		WebSocketDirect,

		/// Vine gRPC renderer transport over the Tauri IPC proxy.
		VineGRPC,

		/// Vine gRPC-web renderer transport (Tauri webview or browser tab).
		VineGRPCWeb,

		/// Legacy Electron IPC.
		ElectronIPC,

		/// No renderer transport (headless / no ext host).
		None,
	}

	/// Spelling used in env and logs.
	pub fn As_Str(Value:Enum) -> &'static str {
		match Value {
			Enum::ServerWS => "ServerWS",

			Enum::TauriIPC => "TauriIPC",

			Enum::TauriChannel => "TauriChannel",

			Enum::TauriEvents => "TauriEvents",

			Enum::WebSocketDirect => "WebSocketDirect",

			Enum::VineGRPC => "VineGRPC",

			Enum::VineGRPCWeb => "VineGRPCWeb",

			Enum::ElectronIPC => "ElectronIPC",

			Enum::None => "None",
		}
	}

	/// Parses the env spelling.
	pub fn From_Str(Text:&str) -> Option<Enum> {
		match Text {
			"ServerWS" => Some(Enum::ServerWS),

			"TauriIPC" => Some(Enum::TauriIPC),

			"TauriChannel" => Some(Enum::TauriChannel),

			"TauriEvents" => Some(Enum::TauriEvents),

			"WebSocketDirect" => Some(Enum::WebSocketDirect),

			"VineGRPC" => Some(Enum::VineGRPC),

			"VineGRPCWeb" => Some(Enum::VineGRPCWeb),

			"ElectronIPC" => Some(Enum::ElectronIPC),

			"None" => Some(Enum::None),

			_ => None,
		}
	}
}

/// A resolved route record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Preset name (e.g. `Sidecar`, `Server`, `Static`, `IPC`).
	pub Route:String,

	/// Shell dimension.
	pub Shell:Shell::Enum,

	/// Workbench dimension.
	pub Workbench:Workbench::Enum,

	/// Extension-host dimension.
	pub ExtensionHost:ExtensionHost::Enum,

	/// Renderer transport dimension.
	pub Transport:Transport::Enum,

	/// Compile flavours (Rest/Sky build products).
	pub Compile:Vec<String>,
}

/// Named route presets, sorted by name.
///
/// Authored: Water's generated table emits named route rows only for
/// `R1`/`R2`/`R3`/`R42` and omits `Embedded`/`RemoteWeb` from its Combination
/// grid, so the 23 named presets have no generated source.
/// `Test/RouteGenerated.rs` pins each preset's dimensions against the
/// generated rows.
pub const PRESETS:[(&str, &str, &str, &str, &str, &str); 23] = [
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

/// Builds a route record from its parts.
fn Build(
	Name:&str,

	Shell_Text:&str,

	Workbench_Text:&str,

	ExtensionHost_Text:&str,

	Transport_Text:&str,

	Compile_Text:&str,
) -> Struct {
	Struct {
		Route:Name.to_string(),

		Shell:Shell::From_Str(Shell_Text).expect("preset shell"),

		Workbench:Workbench::From_Str(Workbench_Text)
			.expect("preset workbench"),

		ExtensionHost:ExtensionHost::From_Str(ExtensionHost_Text)
			.expect("preset extension host"),

		Transport:Transport::From_Str(Transport_Text)
			.expect("preset transport"),

		Compile:Compile_Text
			.split(',')
			.filter(|Item| !Item.is_empty())
			.map(str::to_string)
			.collect(),
	}
}

/// Looks up a named preset.
pub fn Preset(Name:&str) -> Option<Struct> {
	PRESETS
		.iter()
		.find(|Row| Row.0 == Name)
		.map(|Row| Build(Row.0, Row.1, Row.2, Row.3, Row.4, Row.5))
}

/// Every existing build profile mapped onto a preset (never discarded).
///
/// Mirror of the Water-generated `Kind: "Profile"` rows in
/// `Generated::Index::Route::ROUTES`; kept as a literal tuple table for
/// Maintain's source parser (`Build::Route::Tables`) and the
/// `--no-default-features` fallback. `Test/RouteGenerated.rs` proves it equals
/// the generated rows.
pub const PROFILES:[(&str, &str); 39] = [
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

/// Maps a build profile name onto its preset; `None` for an unknown profile.
///
/// Consumes the Water-generated `Kind: "Profile"` rows when `Water_Generated`
/// is on; falls back to `PROFILES` otherwise.
pub fn Profile_Route(Profile:&str) -> Option<Struct> {
	#[cfg(feature = "Water_Generated")]
	let Name = crate::Generated::Index::Route::ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Profile")
		.find_map(|Row| {
			Row.ID
				.strip_prefix("Profile/")
				.filter(|Each| *Each == Profile)
				.map(|_| Row.Route)
		})?;

	#[cfg(not(feature = "Water_Generated"))]
	let Name = PROFILES.iter().find(|Row| Row.0 == Profile).map(|Row| Row.1)?;

	Preset(Name)
}

/// Existing `.env.Land.*` overlays: route implication (`Some` preset) or
/// `None` when the overlay only tunes tiers/runtime and leaves the route alone.
///
/// Mirror of the Water-generated `Kind: "Overlay"` rows in
/// `Generated::Index::Route::ROUTES` (`Route: "Unchanged"` means `None`); kept
/// as a literal tuple table for Maintain's source parser and the
/// `--no-default-features` fallback. `Test/RouteGenerated.rs` proves it equals
/// the generated rows.
pub const OVERLAYS:[(&str, Option<&str>); 13] = [
	("Bundled", Some("Bundled")),
	("Diagnostics", None),
	("Extensions", None),
	("Full", None),
	("Node", None),
	("NodeFirst", None),
	("PostHog", None),
	("Production", None),
	("Production.Node", None),
	("Production.Shim", None),
	("RustOnly", None),
	("Shim", None),
	("Telemetry", None),
];

/// Maps an overlay name onto the route it implies, or `None` for tier-only
/// overlays.
///
/// Consumes the Water-generated `Kind: "Overlay"` rows when `Water_Generated`
/// is on; falls back to `OVERLAYS` otherwise.
pub fn Overlay_Route(Overlay:&str) -> Option<Struct> {
	#[cfg(feature = "Water_Generated")]
	let Name = crate::Generated::Index::Route::ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Overlay")
		.find(|Row| Row.ID.strip_prefix("Overlay/") == Some(Overlay))
		.and_then(|Row| {
			if Row.Route == "Unchanged" { None } else { Some(Row.Route) }
		})?;

	#[cfg(not(feature = "Water_Generated"))]
	let Name =
		OVERLAYS.iter().find(|Row| Row.0 == Overlay).and_then(|Row| Row.1)?;

	Preset(Name)
}

/// Default route when no `LandRoute`/`LandProfile` is set: the preset the
/// build was configured for (`LandPreset` at build time, emitted as
/// `LAND_BUILD_ROUTE` by the build script), else `Sidecar`.
pub const DEFAULT_ROUTE:&str = env!("LAND_BUILD_ROUTE");

/// Resolves a route from `(key, value)` pairs (pure; tests call this directly).
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: ...` for an unknown preset,
/// profile or dimension value.
pub fn From_Pairs(Values:&[(&str, &str)]) -> Result<Struct, String> {
	let Lookup = |Key:&str| -> Option<&str> {
		Values.iter().find(|Row| Row.0 == Key).map(|Row| Row.1)
	};

	let mut Route = match Lookup("LandRoute") {
		Some(Name) => {
			Preset(Name).ok_or_else(|| {
				format!(
					"Invalid_Route: LandRoute={}: unknown route preset (known: {})",
					Name,
					PRESETS
						.iter()
						.map(|Row| Row.0)
						.collect::<Vec<_>>()
						.join(", ")
				)
			})?
		},

		None => {
			match Lookup("LandProfile") {
				Some(Profile) => {
					Profile_Route(Profile).ok_or_else(|| {
						format!(
							"Invalid_Route: LandProfile={}: unknown profile (known: {})",
							Profile,
							PROFILES
								.iter()
								.map(|Row| Row.0)
								.collect::<Vec<_>>()
								.join(", ")
						)
					})?
				},

				None => Preset(DEFAULT_ROUTE).expect("default preset"),
			}
		},
	};

	if let Some(Text) = Lookup("LandShell") {
		Route.Shell = Shell::From_Str(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandShell={}: unknown shell (allowed: Tauri, Browser, Node, Electron)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandWorkbench") {
		Route.Workbench = Workbench::From_Str(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandWorkbench={}: unknown workbench (allowed: Server, Static, Bundled, Sky, Embedded, RemoteWeb, Desktop, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandExtensionHost") {
		Route.ExtensionHost = ExtensionHost::From_Str(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandExtensionHost={}: unknown extension host (allowed: ServerNode, CocoonNode, CocoonInProcess, GroveWASM, WebWorker, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandTransport") {
		Route.Transport = Transport::From_Str(Text).ok_or_else(|| {
			format!(
				"Invalid_Route: LandTransport={}: unknown transport (allowed: ServerWS, TauriIPC, TauriChannel, TauriEvents, WebSocketDirect, VineGRPC, VineGRPCWeb, ElectronIPC, None)",

				Text
			)
		})?;
	}

	if let Some(Text) = Lookup("LandCompile") {
		Route.Compile = Text
			.split(',')
			.map(str::trim)
			.filter(|Item| !Item.is_empty())
			.map(str::to_string)
			.collect();
	}

	Ok(Route)
}

/// Resolves the route from the process environment.
///
/// # Errors
///
/// Returns the `From_Pairs` refusal naming the offending field.
pub fn From_Env() -> Result<Struct, String> {
	let mut Owned:BBTreeMap<&str, String> = BBTreeMap::new();

	for Key in [
		"LandRoute",
		"LandProfile",
		"LandShell",
		"LandWorkbench",
		"LandExtensionHost",
		"LandTransport",
		"LandCompile",
	] {
		if let Ok(Value) = std::env::var(Key) {
			if !Value.is_empty() {
				Owned.insert(Key, Value);
			}
		}
	}

	let Pairs:Vec<(&str, &str)> =
		Owned.iter().map(|(Key, Value)| (*Key, Value.as_str())).collect();

	From_Pairs(&Pairs)
}

/// Whether `Value` is a Tauri-framed renderer transport (`TauriIPC`,
/// `TauriChannel`, `TauriEvents` or `VineGRPC`). `VineGRPCWeb` is not in this
/// set: it is also valid for `Shell=Browser` and is checked separately.
fn Tauri_Transport(Value:Transport::Enum) -> bool {
	matches!(
		Value,
		Transport::Enum::TauriIPC
			| Transport::Enum::TauriChannel
			| Transport::Enum::TauriEvents
			| Transport::Enum::VineGRPC
	)
}

/// Checks the Route-Matrix invariants; an invalid combination names the field.
///
/// # Errors
///
/// Returns `Invalid_Route: <Field>=<value>: <reason>` for the first violation.
pub fn Validate(Route:&Struct) -> Result<(), String> {
	let Shell_Text = Shell::As_Str(Route.Shell);

	let Workbench_Text = Workbench::As_Str(Route.Workbench);

	let ExtensionHost_Text = ExtensionHost::As_Str(Route.ExtensionHost);

	let Transport_Text = Transport::As_Str(Route.Transport);

	let Compile_Text = Route.Compile.join(",");

	let Has = |Flavour:&str| Route.Compile.iter().any(|Item| Item == Flavour);

	if Route.Compile.is_empty() {
		return Err(format!(
			"Invalid_Route: Compile={}: must name at least one compile flavour",
			Compile_Text
		));
	}

	if Route.Workbench == Workbench::Enum::Server {
		if Route.ExtensionHost != ExtensionHost::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Server requires ExtensionHost=ServerNode",
				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::ServerWS {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Server requires Transport=ServerWS",
				Transport_Text
			));
		}

		if !Has("Server") || Has("Static") || Has("IPC") || Has("ExtensionHost")
		{
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=Server requires Compile=Server",
				Compile_Text
			));
		}

		if !matches!(
			Route.Shell,
			Shell::Enum::Tauri | Shell::Enum::Browser | Shell::Enum::Node
		) {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Server requires Shell=Tauri, Browser or Node",
				Shell_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::Desktop {
		if Route.Shell != Shell::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=Desktop requires Shell=Electron",
				Shell_Text
			));
		}

		if Route.Transport != Transport::Enum::ElectronIPC {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=Desktop requires Transport=ElectronIPC",
				Transport_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,
			ExtensionHost::Enum::ServerNode
				| ExtensionHost::Enum::CocoonNode
				| ExtensionHost::Enum::None
		) {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=Desktop requires ExtensionHost=ServerNode, CocoonNode or None",
				ExtensionHost_Text
			));
		}

		if !Has("Desktop") {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=Desktop requires Compile=Desktop",
				Compile_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::RemoteWeb {
		if Route.Shell == Shell::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=RemoteWeb cannot use Shell=Electron",
				Shell_Text
			));
		}

		if !matches!(
			Route.ExtensionHost,
			ExtensionHost::Enum::ServerNode | ExtensionHost::Enum::None
		) {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=RemoteWeb requires ExtensionHost=ServerNode or None",
				ExtensionHost_Text
			));
		}

		if Route.Transport != Transport::Enum::ServerWS {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=RemoteWeb requires Transport=ServerWS",
				Transport_Text
			));
		}

		if !Has("Static") {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench=RemoteWeb requires Compile=Static",
				Compile_Text
			));
		}
	}

	if Route.Workbench == Workbench::Enum::None {
		if Route.Shell != Shell::Enum::Node {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench=None requires Shell=Node (headless)",
				Shell_Text
			));
		}

		if Route.ExtensionHost == ExtensionHost::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench=None requires ExtensionHost=CocoonNode, WebWorker, GroveWASM or None",
				ExtensionHost_Text
			));
		}

		if !matches!(
			Route.Transport,
			Transport::Enum::WebSocketDirect | Transport::Enum::None
		) {
			return Err(format!(
				"Invalid_Route: Transport={}: Workbench=None requires Transport=WebSocketDirect or None",
				Transport_Text
			));
		}
	}

	if matches!(
		Route.Workbench,
		Workbench::Enum::Static
			| Workbench::Enum::Bundled
			| Workbench::Enum::Sky
			| Workbench::Enum::Embedded
	) {
		if Route.Shell == Shell::Enum::Electron {
			return Err(format!(
				"Invalid_Route: Shell={}: Workbench={} cannot use Shell=Electron",
				Shell_Text, Workbench_Text
			));
		}

		if Route.ExtensionHost == ExtensionHost::Enum::ServerNode {
			return Err(format!(
				"Invalid_Route: ExtensionHost={}: Workbench={} cannot use ExtensionHost=ServerNode",
				ExtensionHost_Text, Workbench_Text
			));
		}

		if Route.Shell == Shell::Enum::Tauri
			&& !Tauri_Transport(Route.Transport)
			&& Route.Transport != Transport::Enum::VineGRPCWeb
		{
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Tauri requires Transport=TauriIPC, TauriChannel, TauriEvents, VineGRPC or VineGRPCWeb",
				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::Browser
			&& !matches!(
				Route.Transport,
				Transport::Enum::WebSocketDirect
					| Transport::Enum::VineGRPCWeb
					| Transport::Enum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Browser requires Transport=WebSocketDirect, VineGRPCWeb or None",
				Transport_Text
			));
		}

		if Route.Shell == Shell::Enum::Node
			&& !matches!(
				Route.Transport,
				Transport::Enum::WebSocketDirect | Transport::Enum::None
			) {
			return Err(format!(
				"Invalid_Route: Transport={}: Shell=Node requires Transport=WebSocketDirect or None",
				Transport_Text
			));
		}

		if matches!(
			Route.Workbench,
			Workbench::Enum::Static
				| Workbench::Enum::Bundled
				| Workbench::Enum::Sky
		) && matches!(Route.Shell, Shell::Enum::Browser | Shell::Enum::Node)
			&& Route.ExtensionHost == ExtensionHost::Enum::CocoonNode
			&& Route.Transport == Transport::Enum::None
		{
			return Err(
				"Invalid_Route: Transport=None: ExtensionHost=CocoonNode requires Transport=WebSocketDirect"
					.into(),
			);
		}

		if Route.Transport == Transport::Enum::TauriEvents
			&& Route.Workbench != Workbench::Enum::Sky
		{
			return Err(format!(
				"Invalid_Route: Transport=TauriEvents: legacy TauriEvents requires Workbench=Sky (got Workbench={})",
				Workbench_Text
			));
		}

		if !(Has("Static") || Has("IPC")) {
			return Err(format!(
				"Invalid_Route: Compile={}: Workbench={} requires Compile=Static or IPC",
				Compile_Text, Workbench_Text
			));
		}

		match Route.ExtensionHost {
			ExtensionHost::Enum::CocoonNode
			| ExtensionHost::Enum::CocoonInProcess
			| ExtensionHost::Enum::GroveWASM => {
				if !(Has("ExtensionHost") || Has("IPC")) {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost={} requires Compile=ExtensionHost or IPC",
						Compile_Text, ExtensionHost_Text
					));
				}
			},

			ExtensionHost::Enum::WebWorker => {
				if !Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=WebWorker requires Compile=ExtensionHostWorker",
						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::None => {
				if Has("ExtensionHost") || Has("ExtensionHostWorker") {
					return Err(format!(
						"Invalid_Route: Compile={}: ExtensionHost=None cannot compile ExtensionHost or ExtensionHostWorker",
						Compile_Text
					));
				}
			},

			ExtensionHost::Enum::ServerNode => {},
		}
	}

	if Route.Transport == Transport::Enum::ServerWS
		&& !matches!(
			Route.Workbench,
			Workbench::Enum::Server | Workbench::Enum::RemoteWeb
		) {
		return Err(format!(
			"Invalid_Route: Transport=ServerWS: requires Workbench=Server or RemoteWeb (got Workbench={})",
			Workbench_Text
		));
	}

	if Tauri_Transport(Route.Transport) && Route.Shell != Shell::Enum::Tauri {
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri (got Shell={})",
			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::VineGRPCWeb
		&& !matches!(Route.Shell, Shell::Enum::Tauri | Shell::Enum::Browser)
	{
		return Err(format!(
			"Invalid_Route: Transport={}: requires Shell=Tauri or Browser (got Shell={})",
			Transport_Text, Shell_Text
		));
	}

	if Route.Transport == Transport::Enum::ElectronIPC
		&& Route.Shell != Shell::Enum::Electron
	{
		return Err(format!(
			"Invalid_Route: Transport=ElectronIPC: requires Shell=Electron (got Shell={})",
			Shell_Text
		));
	}

	if Route.Workbench == Workbench::Enum::None
		&& Route.Shell != Shell::Enum::Node
	{
		return Err(format!(
			"Invalid_Route: Shell={}: Workbench=None requires Shell=Node",
			Shell_Text
		));
	}

	Ok(())
}

/// Resolves and validates the route from the process environment.
///
/// # Errors
///
/// Returns the parse or validation refusal naming the field.
pub fn Resolve() -> Result<Struct, String> {
	let Route = From_Env()?;

	Validate(&Route)?;

	Ok(Route)
}

/// Whether the route launches the vanilla Node server (`Workbench=Server`).
pub fn Server_Branch(Route:&Struct) -> bool {
	Route.Workbench == Workbench::Enum::Server
}

/// Whether the route loads the embedded Tauri asset protocol
/// (`Workbench=Embedded`).
pub fn Embedded_Branch(Route:&Struct) -> bool {
	Route.Workbench == Workbench::Enum::Embedded
}

/// Whether the route spawns the Cocoon extension-host sidecar.
pub fn Spawns_Cocoon(Route:&Struct) -> bool {
	matches!(
		Route.ExtensionHost,
		ExtensionHost::Enum::CocoonNode | ExtensionHost::Enum::CocoonInProcess
	)
}

/// Whether the route's renderer uses Vine's `RendererService` gRPC transport.
pub fn Uses_Grpc_Renderer(Route:&Struct) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::VineGRPC | Transport::Enum::VineGRPCWeb
	)
}

/// Whether the route uses the Wind/Sky shims (static/bundled/sky/embedded
/// workbench). `Server`, `RemoteWeb` and `None` skip them.
pub fn Uses_Shims(Route:&Struct) -> bool {
	matches!(
		Route.Workbench,
		Workbench::Enum::Static
			| Workbench::Enum::Sky
			| Workbench::Enum::Bundled
			| Workbench::Enum::Embedded
	)
}

/// Cargo features a build must enable to serve `Route`'s branches.
///
/// Maps the route's runtime decisions onto the `Route*` compilation gates so a
/// build-matrix profile can pass exactly the features its route executes:
/// `Server_Branch` → `RouteServer`, `Opens_Window` → `RouteWindow`,
/// `Embedded_Branch` → `RouteEmbedded`, `Uses_Channel_Server` → `RouteIPC`,
/// `Spawns_Cocoon` or `Uses_Grpc_Renderer` → `RouteCocoon`.
pub fn Required_Features(Route:&Struct) -> Vec<&'static str> {
	let mut Features:Vec<&'static str> = Vec::new();

	if Server_Branch(Route) {
		Features.push("RouteServer");
	}

	if Opens_Window(Route) {
		Features.push("RouteWindow");
	}

	if Embedded_Branch(Route) {
		Features.push("RouteEmbedded");
	}

	if Uses_Channel_Server(Route) {
		Features.push("RouteIPC");
	}

	if Spawns_Cocoon(Route) || Uses_Grpc_Renderer(Route) {
		Features.push("RouteCocoon");
	}

	Features
}

/// The runtime path a build takes for `Route`, named after the variant
/// campaign families:
///
/// - `electron-service` (R7): `Shell=Electron` - no Tauri window; the Electron
///   host owns the renderer and the `ElectronIPC` transport.
/// - `headless-service` (R33, HeadlessWorker): `Shell=Node` or `Workbench=None`
///   - no window; Vine gRPC/Cocoon (when `RouteCocoon`) and Air run as the
///   service.
/// - `server-window` (R2): `Workbench=Server` - `ServerManagement` launches the
///   vanilla Node server and the window loads its URL.
/// - `remote-window` (R12): `Workbench=RemoteWeb` - the window loads
///   `LandRemoteURL` (then server URL, then localhost fallback).
/// - `embedded-window` (R30/R31): `Workbench=Embedded` - the window loads
///   `WebviewUrl::App("index.html")` from the bundled assets.
/// - `worker-window` (R10): `ExtensionHost=WebWorker` - window + localhost
///   shims + channel server, no Cocoon sidecar.
/// - `static-window` (R4): `Workbench=Static`, `ExtensionHost=None` - window +
///   localhost shims + channel server, no extension host.
/// - `ipc-window` (R5): remaining Tauri window routes that serve the R5 channel
///   server (`Uses_Channel_Server`).
/// - `window`: any other window route, including the Vine gRPC transports
///   (`VineGRPC`, `VineGRPCWeb`), which talk gRPC instead of the R5 channel
///   server (`Uses_Channel_Server` is false).
pub fn Runtime_Path(Route:&Struct) -> &'static str {
	if Route.Shell == Shell::Enum::Electron {
		return "electron-service";
	}

	if Route.Shell == Shell::Enum::Node
		|| Route.Workbench == Workbench::Enum::None
	{
		return "headless-service";
	}

	if Server_Branch(Route) {
		return "server-window";
	}

	if Route.Workbench == Workbench::Enum::RemoteWeb {
		return "remote-window";
	}

	if Embedded_Branch(Route) {
		return "embedded-window";
	}

	if Route.ExtensionHost == ExtensionHost::Enum::WebWorker {
		return "worker-window";
	}

	if matches!(
		Route.Transport,
		Transport::Enum::VineGRPC | Transport::Enum::VineGRPCWeb
	) {
		return "window";
	}

	if Route.Workbench == Workbench::Enum::Static
		&& Route.ExtensionHost == ExtensionHost::Enum::None
		&& Uses_Channel_Server(Route)
	{
		return "static-window";
	}

	if Uses_Channel_Server(Route) {
		return "ipc-window";
	}

	"window"
}

/// Whether the route needs Mountain's localhost HTTP plugin (`Shell=Tauri`
/// with `Static`, `Sky` or `Bundled` workbench); `Embedded` loads Tauri assets,
/// `Server` loads the Node server URL, and Browser/Node/Electron shells have no
/// Tauri localhost plugin.
pub fn Uses_Localhost(Route:&Struct) -> bool {
	Route.Shell == Shell::Enum::Tauri
		&& matches!(
			Route.Workbench,
			Workbench::Enum::Static
				| Workbench::Enum::Sky
				| Workbench::Enum::Bundled
		)
}

/// Whether the route opens a Tauri workbench window (`Shell=Tauri` and
/// `Workbench` is not `None`; Browser/Node/Electron shells never build a Tauri
/// window).
pub fn Opens_Window(Route:&Struct) -> bool {
	Route.Shell == Shell::Enum::Tauri
		&& Route.Workbench != Workbench::Enum::None
}

/// Whether the route serves the vanilla `IMainProcessService`/`ChannelClient`
/// over Tauri IPC (`Transport` is `TauriChannel` or `TauriIPC` and the
/// workbench is not the legacy `Sky` bridge, which keeps
/// `TauriMainProcessService`). The Vine gRPC transports (`VineGRPC` and
/// `VineGRPCWeb`) do not use the R5 channel server.
pub fn Uses_Channel_Server(Route:&Struct) -> bool {
	matches!(
		Route.Transport,
		Transport::Enum::TauriChannel | Transport::Enum::TauriIPC
	) && Route.Workbench != Workbench::Enum::Sky
}

/// Remote workbench URL from `LandRemoteURL` (trimmed; empty when unset).
pub fn Remote_URL() -> String {
	std::env::var("LandRemoteURL")
		.ok()
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.unwrap_or_default()
}

/// Tauri `build.devUrl` fallback set by `WindowBuild` when `LandDevURL` is
/// unset, so a normal `tauri dev` session reaches the Rest live provider.
static Dev_URL_Fallback:OnceLock<String> = OnceLock::new();

/// Publish the Tauri dev URL as the fallback for `Dev_URL`.
pub fn Set_Dev_URL(Value:&str) {
	let Value = Value.trim();

	if !Value.is_empty() {
		let _ = Dev_URL_Fallback.set(Value.to_string());
	}
}

/// Live debug server URL from `LandDevURL` (trimmed; empty when unset),
/// falling back to the Tauri `build.devUrl` captured by `Set_Dev_URL`.
/// Release builds always return empty and use the embedded frontend.
pub fn Dev_URL() -> String {
	if !cfg!(debug_assertions) {
		return String::new();
	}

	std::env::var("LandDevURL")
		.ok()
		.map(|Value| Value.trim().to_string())
		.filter(|Value| !Value.is_empty())
		.or_else(|| Dev_URL_Fallback.get().cloned())
		.unwrap_or_default()
}

/// Builds the webview URL for `Route` using `LandRemoteURL` for `RemoteWeb`
/// and `LandDevURL` for the static/sky/bundled workbench.
pub fn Initial_URL_With(
	Route:&Struct,

	LocalhostURL:&str,

	ServerURL:&str,

	RemoteURL:&str,

	Query:&str,
) -> String {
	Initial_URL_With_Dev(
		Route,
		LocalhostURL,
		ServerURL,
		RemoteURL,
		&Dev_URL(),
		Query,
	)
}

/// Builds the webview URL for `Route` with explicit `RemoteURL` and `DevURL`.
///
/// - `Workbench=Server`: the vanilla server URL (`<ServerURL>/?<Query>` or
///   `<ServerURL>/`).
/// - `Workbench=RemoteWeb`: `<RemoteURL>/?<Query>` when `RemoteURL` is set,
///   else `<ServerURL>/...` when `ServerURL` is set, else the localhost
///   `index.html` fallback.
/// - `Workbench=Embedded`: empty (the caller uses `WebviewUrl::App`).
/// - otherwise: `<DevURL>/index.html` (or `<DevURL>/?<Query>`) when `DevURL` is
///   non-empty, else `<LocalhostURL>/index.html` (or
///   `<LocalhostURL>/?<Query>`).
pub fn Initial_URL_With_Dev(
	Route:&Struct,

	LocalhostURL:&str,

	ServerURL:&str,

	RemoteURL:&str,

	DevURL:&str,

	Query:&str,
) -> String {
	let With_Query = |Base:&str| {
		if Query.is_empty() {
			format!("{}/", Base.trim_end_matches('/'))
		} else {
			format!("{}/?{}", Base.trim_end_matches('/'), Query)
		}
	};

	let LocalBase =
		if !DevURL.trim().is_empty() { DevURL.trim() } else { LocalhostURL };

	match Route.Workbench {
		Workbench::Enum::Server => With_Query(ServerURL),

		Workbench::Enum::RemoteWeb => {
			if !RemoteURL.trim().is_empty() {
				With_Query(RemoteURL.trim())
			} else if !ServerURL.trim().is_empty() {
				With_Query(ServerURL.trim())
			} else if Query.is_empty() {
				format!("{}/index.html", LocalhostURL.trim_end_matches('/'))
			} else {
				format!("{}/?{}", LocalhostURL.trim_end_matches('/'), Query)
			}
		},

		Workbench::Enum::Embedded => String::new(),

		_ => {
			if Query.is_empty() {
				format!("{}/index.html", LocalBase.trim_end_matches('/'))
			} else {
				format!("{}/?{}", LocalBase.trim_end_matches('/'), Query)
			}
		},
	}
}

/// Builds the webview URL for `Route` using `LandRemoteURL` for `RemoteWeb`.
///
/// When `LandDevURL` (`Dev_URL()`) is non-empty, returns that dev URL directly
/// before delegating: `<dev>/` for an empty `Query`, `<dev>/?<Query>` for a
/// non-empty `Query` (trailing slash trimmed from `<dev>`).
pub fn Initial_URL(
	Route:&Struct,

	LocalhostURL:&str,

	ServerURL:&str,

	Query:&str,
) -> String {
	let Dev = Dev_URL();

	if !Dev.is_empty() {
		let Base = Dev.trim_end_matches('/');

		return if Query.is_empty() {
			format!("{}/", Base)
		} else {
			format!("{}/?{}", Base, Query)
		};
	}

	Initial_URL_With(Route, LocalhostURL, ServerURL, &Remote_URL(), Query)
}

/// One-line route description for boot logs.
pub fn Describe(Route:&Struct) -> String {
	format!(
		"Route={} Shell={} Workbench={} ExtensionHost={} Transport={} Compile={}",
		Route.Route,
		Shell::As_Str(Route.Shell),
		Workbench::As_Str(Route.Workbench),
		ExtensionHost::As_Str(Route.ExtensionHost),
		Transport::As_Str(Route.Transport),
		Route.Compile.join(",")
	)
}
