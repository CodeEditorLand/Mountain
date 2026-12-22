//! # Mountain::Binary::Main::AppLifecycle: Tauri setup hook orchestration
//!
//! ## Contract
//!
//! - `AppLifecycleSetup(<App>, <AppHandle>, <LocalhostURL>, <Scheduler>,
//!   <State>) -> Result<(), Box<dyn Error>>`: runs the setup sequence:
//!   localhost URL registration, tray, command registration, IPC server, main
//!   window, menu, debug DevTools/DebugServer, CloseRequested intercept,
//!   userdata directories, memento hydration, environment/runtime creation,
//!   status reporter, advanced features, Wind sync and async post-setup
//!   services.
//! - `MUST` seed `Common::Profile::Layout::TrustSettingKey` (`false`) into the
//!   user settings file when absent so workspace trust does not disable in-repo
//!   built-in extensions.
//! - `MUST` propagate window-build failure: `WindowBuild` errors return `Err`.
//! - `Disable=true` (env `Common::Probe::Diagnostics::Variable_Disable`,
//!   case-insensitive) skips the CloseRequested intercept and the Cocoon/Air
//!   sidecar spawns; non-critical setup failures are logged and startup
//!   continues. `Inspect` (`Common::Probe::Diagnostics::Variable_Inspect`)
//!   gates debug-build DevTools auto-open.
//! - When `LandDevURL` is set and non-empty, `DevSkyTargetDir` walks the
//!   executable ancestry for the Land repo's `Element/Sky/Target` (directly or
//!   via `pnpm-workspace.yaml`) and uses it as the `ApplicationRoot`; when not
//!   found (or in non-dev runs) the existing Tauri resource-dir / bundle /
//!   monorepo / exe-parent resolution stays in force.
//!
//! ## Limits
//!
//! - Non-critical registration failures (tray, commands, IPC server, status
//!   reporter, advanced features, Wind sync) are logged only.
//! - Post-setup services run in a detached async task; `AppLifecycleSetup`
//!   returns before they finish.
//! - `Implementation detail:` `IsLandDisabled`, `DevSkyTargetDir` and
//!   `TraceStep!` serve `AppLifecycleSetup` only.

use std::sync::Arc;

use tauri::Manager;
use Echo::Scheduler::Struct as Scheduler;

use crate::dev_log;
#[cfg(debug_assertions)]
use crate::Binary::Debug::WebkitServer;

/// Master "disable Land customisations" gate. Returns `true` when the
/// `Disable` env var equals `true` (case-insensitive; matches the single-word
/// env surface in `.env.Land.Diagnostics`). When enabled, Mountain skips:
///   - `WindowEvent::CloseRequested` intercept (Cmd+W routes natively)
///   - Cocoon + Air sidecar spawn
///
/// Code paths are NOT removed - just skipped at runtime so a clean
/// `Disable=` env var (or `Disable=false`) restores stock behaviour.
fn IsLandDisabled() -> bool {
	std::env::var(Common::Probe::Diagnostics::Variable_Disable)
		.map(|Value| Value.eq_ignore_ascii_case("true"))
		.unwrap_or(false)
}

/// Resolves the Land repo's `Element/Sky/Target` from the executable ancestry
/// when `LandDevURL` is set and non-empty. Returns `None` outside dev mode or
/// when no ancestor holds `Element/Sky/Target`.
fn DevSkyTargetDir() -> Option<std::path::PathBuf> {
	if std::env::var("LandDevURL")
		.map(|Value| Value.trim().is_empty())
		.unwrap_or(true)
	{
		return None;
	}

	let Exe = std::env::current_exe().ok()?;

	for Ancestor in Exe.ancestors() {
		if Ancestor.join("pnpm-workspace.yaml").exists() {
			let Candidate = Ancestor.join("Element/Sky/Target");

			if Candidate.exists() {
				return Some(Candidate);
			}
		}

		let Candidate = Ancestor.join("Element/Sky/Target");

		if Candidate.exists() {
			return Some(Candidate);
		}
	}

	None
}

use crate::{
	// Crate root imports
	ApplicationState::State::ApplicationState::ApplicationState,
	// Binary submodule imports
	Binary::Build::AppMenu::SetAppMenu,
	Binary::Extension::ExtensionPopulate::Fn as ExtensionPopulateFn,
	Binary::Extension::ScanPathConfigure::ScanPathConfigure,
	Binary::Register::AdvancedFeaturesRegister::AdvancedFeaturesRegister,
	Binary::Register::CommandRegister::CommandRegister,
	Binary::Register::IPCServerRegister::IPCServerRegister,
	Binary::Register::StatusReporterRegister::StatusReporterRegister,
	Binary::Register::WindSyncRegister::WindSyncRegister,
	Binary::Service::AirStart::Fn as AirStartFn,
	Binary::Service::CocoonStart::Fn as CocoonStartFn,
	Binary::Service::ConfigurationInitialize::Fn as ConfigurationInitializeFn,
	Binary::Tray::EnableTray as EnableTrayFn,
	Environment::MountainEnvironment::MountainEnvironment,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};
#[cfg(feature = "RouteWindow")]
use crate::Binary::Build::WindowBuild::WindowBuild;
#[cfg(feature = "RouteCocoon")]
use crate::Binary::Service::VineStart::Fn as VineStartFn;

/// Logs a lifecycle checkpoint through `dev_log!`.
macro_rules! TraceStep {

	($($arg:tt)*) => {{

		dev_log!("lifecycle", $($arg)*);
	}};
}

/// Sets up the application lifecycle during Tauri initialization.
///
/// Coordinates tray initialisation, command registration, IPC server setup,
/// main window build, userdata directory preparation, environment and runtime
/// creation, status reporter, advanced features, Wind sync and the async
/// post-setup service sequence (configuration, extension scan, Vine, Cocoon,
/// Air, lifecycle phase fallbacks).
///
/// # Errors
///
/// Returns an error when the main window cannot be built (`WindowBuild`).
#[Rail::gated]
pub fn AppLifecycleSetup(
	app:&mut tauri::App,

	app_handle:tauri::AppHandle,

	localhost_url:String,

	Route:crate::Route::Struct,

	scheduler:Arc<Scheduler>,

	app_state:Arc<ApplicationState>,
) -> Result<(), Box<dyn std::error::Error>> {
	dev_log!("lifecycle", "[Lifecycle] [Setup] Setup hook started.");

	crate::otel_event!(
		"mountain:lifecycle:phase",
		&[
			("lifecycle.phase", "setup"),
			("lifecycle.transition", "boot->setup")
		]
	);

	#[cfg(feature = "DebugREPL")]
	{
		crate::Binary::DebugREPL::Watch("[lifecycle] setup");

		crate::Binary::DebugREPL::Install();
	}

	dev_log!("lifecycle", "[Lifecycle] [Setup] LocalhostUrl={}", localhost_url);

	dev_log!(
		"lifecycle",
		"[Lifecycle] [Setup] {}",
		crate::Route::Describe(&Route)
	);

	crate::IPC::WindServiceHandlers::Utilities::LocalhostURL::Set::Fn(
		localhost_url.clone(),
	);

	let app_handle_for_setup = app_handle.clone();

	TraceStep!("[Lifecycle] [Setup] AppHandle acquired.");

	// -------------------------------------------------------------------------
	// [UI] [Tray] Initialize System Tray
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[UI] [Tray] Initializing system tray...");

	match EnableTrayFn::enable_tray(app) {
		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [UI] [Tray] Failed to enable tray: {}",
				Error
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [Commands] Register native commands
	// -------------------------------------------------------------------------
	dev_log!(
		"lifecycle",
		"[Lifecycle] [Commands] Registering native commands..."
	);

	// This binary carries Sky, so the workbench bridge is composed in.
	// `Capability/CommandRelay` decides whether the port exists at all: in a
	// headless build this argument is `()` and no relay code, trait or
	// `sky://` string is compiled. See `Command::Composition`.
	#[Rail::when("Capability/CommandRelay")]
	let Relay:crate::Command::Composition::Relay =
		Some(Arc::new(crate::Command::Relay::SkyCommandRelay::New(
			app_handle_for_setup.clone(),
		)));

	#[Rail::unless("Capability/CommandRelay")]
	let Relay:crate::Command::Composition::Relay = ();

	match CommandRegister(&app_handle_for_setup, &app_state, Relay) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [Commands] Failed to register commands: {}",
				e
			);
		},

		Ok(_) => {},
	}

	dev_log!("lifecycle", "[Lifecycle] [Commands] Native commands registered.");

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize IPC Server
	// -------------------------------------------------------------------------
	dev_log!(
		"lifecycle",
		"[Lifecycle] [IPC] Initializing Mountain IPC Server..."
	);

	match IPCServerRegister(&app_handle_for_setup) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to register IPC server: {}",
				e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [UI] [Window] Build main window
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[UI] [Window] Building main window...");

	// Route branch: `Workbench=Server` launches the vanilla Node server
	// (`serve.js --start-server`) before the window loads and points the
	// webview at its URL. `Workbench=RemoteWeb` does the same when no
	// `LandRemoteURL` is set: the window then loads the local server instead
	// of an empty URL. Every other route leaves `ServerURL` empty.
	let Needs_Server = crate::Route::Server_Branch(&Route)
		|| (crate::Route::Workbench::As_Str(Route.Workbench) == "RemoteWeb"
			&& crate::Route::Remote_URL().is_empty());

	let ServerURL = if Needs_Server {
		#[cfg(feature = "RouteServer")]
		{
			dev_log!(
				"lifecycle",
				"[Route] [Server] Workbench=Server: launching vanilla Node \
				 server..."
			);

			// Setup runs inside Tauri's tokio runtime, so `block_on` here
			// would panic ("Cannot start a runtime from within a runtime").
			// Run the async server launcher on a dedicated thread with its
			// own current-thread runtime and join the result.
			let AppForServer = app_handle_for_setup.clone();

			let Started =
				std::thread::spawn(move || -> Result<String, String> {
					tokio::runtime::Builder::new_current_thread()
						.enable_all()
						.build()
						.map_err(|Error| {
							format!("ServerManagement runtime: {Error}")
						})?
						.block_on(
							crate::ProcessManagement::ServerManagement::Fn(
								&AppForServer,
							),
						)
						.map_err(|Error| Error.to_string())
				})
				.join()
				.map_err(|_| {
					String::from("ServerManagement thread panicked")
				})??;

			dev_log!(
				"lifecycle",
				"[Route] [Server] Vanilla server URL={}",
				Started
			);

			Started
		}

		#[cfg(not(feature = "RouteServer"))]
		{
			dev_log!(
				"lifecycle",
				"error: [Route] [Server] Workbench=Server requires the \
				 RouteServer feature; build with RouteServer or pick another \
				 LandWorkbench"
			);

			String::new()
		}
	} else {
		String::new()
	};

	let MainWindow:Option<tauri::WebviewWindow<tauri::Wry>> =
		if crate::Route::Opens_Window(&Route) {
			#[cfg(feature = "RouteWindow")]
			{
				Some(WindowBuild(
					app,
					localhost_url.clone(),
					ServerURL,
					&Route,
				)?)
			}

			#[cfg(not(feature = "RouteWindow"))]
			{
				return Err(
					"Route requires a window but WindowBuild is not compiled \
				 (enable the RouteWindow feature)"
						.into(),
				);
			}
		} else {
			let Path = crate::Route::Runtime_Path(&Route);

			dev_log!(
				"lifecycle",
				"[Route] path={} (Shell={}, Workbench={}): main window \
				 SKIPPED{}",
				Path,
				crate::Route::Shell::As_Str(Route.Shell),
				crate::Route::Workbench::As_Str(Route.Workbench),
				match Path {
					"electron-service" =>
						" (Electron host owns the renderer and ElectronIPC \
						 transport)",

					"headless-service" =>
						" (headless service: Vine gRPC/Cocoon + Air only)",

					_ => "",
				}
			);

			None
		};

	#[cfg(feature = "DebugREPL")]
	{
		crate::Binary::DebugREPL::Watch("[lifecycle] window built");
	}

	dev_log!("lifecycle", "[UI] [Window] Main window ready.");

	// Hidden-until-ready safety reveal. Scheduled here (right after the window
	// exists) rather than inside the async post-setup, so a slow or blocked
	// post-setup (config, extension scan, sidecars) never leaves the window
	// hidden. The dev path (`LandDevURL`) already shows + focuses in
	// `WindowBuild`; this re-focuses it after 1 s, and reveals a hidden window
	// after 3 s on every route.
	if let Some(MainWindow) = MainWindow.as_ref() {
		let Dev = !crate::Route::Dev_URL().is_empty();

		let EmergencyWindow = MainWindow.clone();

		let Delay = match Dev {
			true => 1_000u64,

			false => 3_000u64,
		};

		tauri::async_runtime::spawn(async move {
			tokio::time::sleep(tokio::time::Duration::from_millis(Delay)).await;

			match EmergencyWindow.is_visible() {
				Ok(false) => {
					dev_log!(
						"lifecycle",
						"warn: [Lifecycle] [Fallback] main window hidden at \
						 +{}ms; force-revealing",
						Delay
					);

					let _ = EmergencyWindow.show();

					let _ = EmergencyWindow.set_focus();
				},

				_ => {
					if Dev {
						let _ = EmergencyWindow.set_focus();
					}
				},
			}
		});
	}

	// Remove Undo/Redo from the native macOS Edit menu so Cmd+Z routes to
	// VS Code's Monaco keybinding handler instead of WKWebView's native
	// text-buffer undo. No-op on Windows/Linux.
	SetAppMenu(app);

	// DevTools auto-open is opt-in via the PascalCase env var
	// `Inspect=1` (or any non-empty value other than `0`). Naming
	// follows Land's single-word PascalCase verb convention -
	// see `.env.Land.Diagnostics` for the documented set.
	//
	// Auto-opening DevTools on every debug launch was the direct
	// cause of "I can't type or fire keybindings": the DevTools
	// window steals macOS keyboard focus the moment it appears, so
	// the main webview never becomes first responder and every
	// keystroke goes to DevTools (or the system menu) instead of
	// the workbench. The keybinding shortcut `Cmd+Alt+I` (Tauri's
	// default) and the right-click "Inspect" entry both still
	// work when needed.
	#[cfg(debug_assertions)]
	{
		if std::env::var(Common::Probe::Diagnostics::Variable_Inspect)
			.map(|Value| !Value.is_empty() && Value != "0")
			.unwrap_or(false)
		{
			dev_log!(
				"lifecycle",
				"[UI] [Window] Inspect=1 set: opening DevTools."
			);

			if let Some(MainWindow) = MainWindow.as_ref() {
				MainWindow.open_devtools();
			}
		} else {
			dev_log!(
				"lifecycle",
				"[UI] [Window] Debug build: DevTools auto-open suppressed \
				 (export Inspect=1 to override)."
			);
		}
	}

	#[cfg(debug_assertions)]
	{
		if Common::Probe::DebugServer::Active() {
			// The DebugServer surface (mode aliases, variable names, default
			// ports) lives in `Common::Probe::DebugServer`.
			dev_log!(
				"lifecycle",
				"[Debug] [Webkit] DebugServer mode={:?} Mountain-port={} \
				 Cocoon-port={}",
				Common::Probe::DebugServer::Mode(),
				Common::Probe::DebugServer::MountainPort(),
				Common::Probe::DebugServer::CocoonPort()
			);

			WebkitServer::install(
				MainWindow.as_ref().expect("debug server needs a window"),
			);
		}
	}

	// -------------------------------------------------------------------------
	// [UI] [Window] Intercept CloseRequested so Cmd+W (and the macOS app
	// menu's Window > Close item) routes through the workbench instead of
	// killing the whole window.
	//
	// On macOS, Tauri 2.x installs a default app menu that maps Cmd+W to
	// NSWindow's `performClose:`. The webview's keydown handler never gets
	// the event because the menu wins the responder chain. The result the
	// user sees: hitting Cmd+W to close a tab nukes the entire editor.
	//
	// The fix is the standard Electron-style handshake:
	//   1. Mountain prevents the close.
	//   2. Mountain emits `sky://window/close-requested` to the webview.
	//   3. Sky listens, asks the workbench to close the active editor; if there
	//      is no active editor (or the workbench refuses), Sky calls
	//      `nativeHost:closeWindow`, which uses `WebviewWindow::destroy()` to
	//      tear the window down without re-firing CloseRequested.
	if let Some(MainWindow) = MainWindow.as_ref() {
		if IsLandDisabled() {
			dev_log!(
				"window",
				"[UI] [Window] Disable=true: CloseRequested intercept SKIPPED \
				 (Cmd+W will close window natively)"
			);
		} else {
			use tauri::Emitter;

			let CloseEmitter = MainWindow.clone();

			MainWindow.on_window_event(move |Event| {
				match Event {
					tauri::WindowEvent::CloseRequested { api, .. } => {
						api.prevent_close();

						let _ = CloseEmitter
							.emit("sky://window/close-requested", ());

						dev_log!(
							"window",
							"[UI] [Window] CloseRequested intercepted; forwarded \
							 to webview"
						);
					},

					_ => {},
				}
			});
		}
	}

	// -------------------------------------------------------------------------
	// [Backend] [Dirs] Ensure userdata directories exist
	//
	// The cheap, order-sensitive pieces stay synchronous (path-root statics
	// the IPC handlers read, memento hydration the first `storage:getItems`
	// depends on). The 14 `create_dir_all` calls, default-file writes, and
	// the settings.json trust-key injection move to the blocking pool;
	// PostSetup awaits `DirsReady` before its first configuration merge so
	// the trust key is always present when settings.json is read.
	// -------------------------------------------------------------------------
	let DirsReady = {
		let PathResolver = app.path();

		let AppDataDir = M!(PathResolver.app_data_dir() |> Default);

		// Same path InitializationData publishes as `logsPath`
		// (`<app_data_dir>/logs/<session stamp>`): the workbench writes and
		// stats under it, so the created `window1` dir must live there, not in
		// Tauri's `app_log_dir()`. Only the window route creates `window1`.
		#[cfg(feature = "RouteWindow")]
		let LogDir = AppDataDir
			.join("logs")
			.join(crate::IPC::DevLog::SessionTimestamp::Fn());

		let HomeDir = M!(PathResolver.home_dir() |> Default);

		// Set the canonical userdata base so WindServiceHandlers resolves
		// /User/... paths to the real Tauri app_data_dir (not hardcoded
		// "FIDDEE").
		crate::IPC::WindServiceHandlers::Utilities::UserdataDir::Set::Fn(
			M!(AppDataDir |> Lossy),
		);

		// Set the real filesystem root for /Static/Application/ path mapping.
		// In dev mode, Tauri serves from ../Sky/Target relative to Mountain.
		// Tauri's resource_dir gives us the frontendDist path.
		// Resolve Sky/Target via Tauri first; fall back to executable-
		// relative bundle and monorepo layouts so raw-binary launches
		// (e.g. running `Target/release/<bin>` directly from a terminal)
		// still resolve `STATIC_APPLICATION_ROOT` correctly. Without this
		// fallback, release binaries launched outside `.app` had an
		// empty static root, causing extension-contributed icons served
		// via `vscode-file://` to 404 (GitLens / Roo / Claude side bar
		// icons missing).
		let SkyTargetDir = DevSkyTargetDir().unwrap_or_else(|| {
			PathResolver
				.resource_dir()
				.ok()
				.filter(|P| !P.as_os_str().is_empty() && P.exists())
				.unwrap_or_else(|| {
					let ExeParent = M!(std::env::current_exe()
						.ok()
						.and_then(|Exe| Exe.parent().map(|P| P.to_path_buf()))
						|> Default);

					// `.app/Contents/MacOS/<bin>` → `Contents/Resources/`
					let BundleResources = ExeParent.join("../Resources");

					if BundleResources.exists() {
						return BundleResources;
					}

					// Monorepo layout:
					// `Element/Mountain/Target/<profile>/<bin>` → `Element/Sky/
					// Target/`. Used by both debug runs and raw-
					// release launches from inside the repo.
					let RepoSky = ExeParent.join("../../../Sky/Target");

					if RepoSky.exists() {
						return RepoSky;
					}

					// Last resort: alongside the binary. A broken bundle layout
					// then surfaces as visible "asset not found" 404s instead
					// of silent empty-string joins.
					ExeParent
				})
		});

		crate::IPC::WindServiceHandlers::Utilities::ApplicationRoot::Set::Fn(
			M!(SkyTargetDir |> Lossy),
		);

		dev_log!(
			"lifecycle",
			"[Lifecycle] [Dirs] Static application root: {}",
			SkyTargetDir.display()
		);

		// Set GlobalMementoPath now that we know the real Tauri app data dir
		let GlobalMementoFile =
			AppDataDir.join(Common::Profile::Layout::GlobalStateFile);

		{
			let mut Path = app_state.GlobalMementoPath.lock();

			*Path = GlobalMementoFile.clone();
			dev_log!(
				"lifecycle",
				"[Lifecycle] [Dirs] GlobalMementoPath: {}",
				Path.display()
			);
		}

		// Boot-time memento hydration: use the crash-safe best-effort loader.
		// A corrupted global.json (partial write during a previous crash, disk
		// corruption, manual edit gone wrong) gets quarantined to a timestamped
		// `.json.corrupted.<ts>` sibling and the in-memory map starts empty
		// rather than panicking the boot path. Workspace memento is loaded on
		// `UpdateWorkSpaceMementoPathAndReload` so we only hydrate global here.
		// Kept synchronous: the webview's first `storage:getItems` must see
		// the hydrated map or the workbench loses its persisted state.
		{
			let LoadedGlobal =
				crate::ApplicationState::Internal::Persistence::MementoLoader::LoadInitialMementoFromDisk::Fn(
					&GlobalMementoFile,
				);

			if !LoadedGlobal.is_empty() {
				dev_log!(
					"lifecycle",
					"[Lifecycle] [Memento] Hydrated GlobalMemento ({} keys) \
					 from {}",
					LoadedGlobal.len(),
					GlobalMementoFile.display()
				);
			}

			app_state.Configuration.SetGlobalMemento(LoadedGlobal);
		}

		tauri::async_runtime::spawn_blocking(move || {
			// Every directory VS Code may stat or readdir during startup.
			// The app-data layout is owned by `Common::Profile::Layout`;
			// route-specific directories are feature-gated so a Server-only
			// or headless build never creates window/app-shell paths.
			let mut Dirs:Vec<std::path::PathBuf> =
				Common::Profile::Layout::Dirs
					.iter()
					.map(|Each| AppDataDir.join(Each))
					.collect();

			// Log directories - VS Code stats {logsPath}/window1/output_{ts}
			#[cfg(feature = "RouteWindow")]
			Dirs.push(LogDir.join("window1"));

			// System extensions directory - VS Code scans
			// appRoot/../extensions which resolves to
			// /Static/Application/extensions (mapped to Sky Target).
			#[cfg(any(
				feature = "RouteWindow",
				feature = "RouteServer",
				feature = "RouteEmbedded"
			))]
			Dirs.push(SkyTargetDir.join("Static/Application/extensions"));

			// Agent directories VS Code probes for (create to avoid stat
			// errors). The paths come from Rest's `promptLocations` fact,
			// reflected into `Generated/AgentDirectories.rs` by the build;
			// the policy and toggles live in `Common::Agent::Directory`.
			#[cfg(any(
				feature = "RouteWindow",
				feature = "RouteServer",
				feature = "RouteEmbedded"
			))]
			{
				for Entry in crate::AgentDirectories::Creatable() {
					Dirs.push(HomeDir.join(Entry.Path));
				}
			}

			for Directory in &Dirs {
				match std::fs::create_dir_all(Directory) {
					Err(Error) => {
						dev_log!(
							"lifecycle",
							"warn: [Lifecycle] [Dirs] Failed to create {}: {}",
							Directory.display(),
							Error
						);
					},

					Ok(_) => {},
				}
			}

			// Default empty files VS Code reads on startup
			for (Path, DefaultContent) in Common::Profile::Layout::Files {
				let FilePath = AppDataDir.join(Path);

				if !FilePath.exists() {
					let _ = std::fs::write(&FilePath, DefaultContent);
				}
			}

			// Ensure `security.workspace.trust.enabled: false` lives
			// in User/settings.json. Without it, opening the Land repo as a
			// workspace triggers VS Code's workspace-trust gate: built-in
			// extensions whose `location` is inside the picked folder are
			// marked `DisabledByTrustRequirement` (see
			// `extensionEnablementService.ts:549`). Since our built-ins ship
			// under `Element/Sky/Target/Static/Application/extensions/` -
			// which IS inside the repo - any user picking the repo as a
			// workspace hits this filter for every extension. Disabling the
			// trust system wholesale is the correct Land-level policy; we're
			// a personal editor, not a multi-user sandbox. Users can opt
			// back in by flipping this key in their User/settings.json.
			{
				let SettingsPath =
					AppDataDir.join(Common::Profile::Layout::SettingsFile);

				let Current = std::fs::read_to_string(&SettingsPath)
					.unwrap_or_else(|_| "{}".to_string());

				let TrustKey = Common::Profile::Layout::TrustSettingKey;

				if !Current.contains(&format!("\"{TrustKey}\"")) {
					match serde_json::from_str::<serde_json::Value>(&Current) {
						Ok(mut Parsed) => {
							if !Parsed.is_object() {
								Parsed = serde_json::json!({});
							}

							match Parsed.as_object_mut() {
								Some(Obj) => {
									Obj.insert(
										TrustKey.to_string(),
										serde_json::Value::Bool(false),
									);
								},

								None => {},
							}

							match serde_json::to_string_pretty(&Parsed) {
								Ok(Serialized) => {
									let _ = std::fs::write(
										&SettingsPath,
										Serialized,
									);

									dev_log!(
										"lifecycle",
										"[Lifecycle] [Dirs] Injected default '{}' = false into {}",
										TrustKey,
										SettingsPath.display()
									);
								},

								Err(_) => {},
							}
						},

						Err(_) => {},
					}
				}
			}

			dev_log!(
				"lifecycle",
				"[Lifecycle] [Dirs] Userdata directories ensured at {}",
				AppDataDir.display()
			);
		})
	};

	// -------------------------------------------------------------------------
	// [Backend] [Environment] Mountain environment
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[Backend] [Env] Creating MountainEnvironment...");

	let Environment = Arc::new(MountainEnvironment::Create(
		app_handle_for_setup.clone(),
		app_state.clone(),
	));

	dev_log!("lifecycle", "[Backend] [Env] MountainEnvironment ready.");

	// -------------------------------------------------------------------------
	// [Backend] [Runtime] ApplicationRunTime
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[Backend] [Runtime] Creating ApplicationRunTime...");

	let Runtime = Arc::new(ApplicationRunTime::Create(
		scheduler.clone(),
		Environment.clone(),
	));

	app_handle_for_setup.manage(Runtime.clone());

	dev_log!("lifecycle", "[Backend] [Runtime] ApplicationRunTime managed.");

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Status Reporter
	// -------------------------------------------------------------------------
	match StatusReporterRegister(&app_handle_for_setup, Runtime.clone()) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to initialize status \
				 reporter: {}",
				e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Advanced Features
	// -------------------------------------------------------------------------
	match AdvancedFeaturesRegister(&app_handle_for_setup, Runtime.clone()) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Lifecycle] [IPC] Failed to initialize advanced \
				 features: {}",
				e
			);
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [IPC] Initialize Wind Advanced Sync
	// -------------------------------------------------------------------------
	if crate::Route::Uses_Shims(&Route) {
		match WindSyncRegister(&app_handle_for_setup, Runtime.clone()) {
			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Lifecycle] [IPC] Failed to initialize wind \
					 advanced sync: {}",
					e
				);
			},

			Ok(_) => {},
		}
	} else {
		dev_log!(
			"lifecycle",
			"[Route] Wind shims SKIPPED for {} (Workbench={})",
			Route.Route,
			crate::Route::Workbench::As_Str(Route.Workbench)
		);
	}

	// -------------------------------------------------------------------------
	// [Lifecycle] [PostSetup] Async initialization work
	// -------------------------------------------------------------------------
	let PostSetupAppHandle = app_handle_for_setup.clone();

	let PostSetupEnvironment = Environment.clone();

	let PostSetupRoute = Route.clone();

	tauri::async_runtime::spawn(async move {
		dev_log!("lifecycle", "[Lifecycle] [PostSetup] Starting...");

		#[cfg(feature = "Telemetry")]
		let PostSetupStart = crate::IPC::DevLog::NowNano::Fn();

		let AppStateForSetup = PostSetupEnvironment.ApplicationState.clone();

		TraceStep!("[Lifecycle] [PostSetup] AppState cloned.");

		// [Dirs] Gate on the background userdata-dir task: the first
		// configuration merge below reads User/settings.json, whose
		// default content and trust-key injection happen in that task.
		let _ = DirsReady.await;

		// [Workspace] [Trust] Desktop app - trust local workspace by default
		AppStateForSetup.Workspace.SetTrustStatus(true);

		// Stage 1: configuration pass 1 ∥ extension scan. Independent -
		// the merge reads settings.json files while the scan walks
		// extension directories into `ScannedExtensions`.
		tokio::join!(
			async {
				// [Config]
				// First-pass merge runs against the (still-populating)
				// `ScannedExtensions` map. User / workspace
				// `settings.json` overrides land here, but extension
				// `contributes.configuration.properties[*].default` keys
				// cannot be relied on yet. Without a second pass after
				// the scan, `getConfiguration('git').get('enabled')`
				// returns undefined, vscode.git's `_activate` takes the
				// `if (!enabled) return;` short-circuit, and the SCM
				// viewlet stays empty even though Cocoon successfully
				// activated the extension. The second pass below repairs
				// this without disturbing the existing initial merge
				// that the rest of bootstrap depends on.
				#[cfg(feature = "Telemetry")]
				let ConfigStart = crate::IPC::DevLog::NowNano::Fn();

				let _ = ConfigurationInitializeFn(&PostSetupEnvironment).await;

				otel_span!("lifecycle:config:initialize", ConfigStart);
			},
			async {
				// [Extensions] [ScanPaths]
				#[cfg(feature = "Telemetry")]
				let ExtScanStart = crate::IPC::DevLog::NowNano::Fn();

				let _ = ScanPathConfigure(&AppStateForSetup);

				// [Extensions] [Scan]
				let _ = ExtensionPopulateFn(
					PostSetupAppHandle.clone(),
					&AppStateForSetup,
				)
				.await;

				otel_span!("lifecycle:extensions:scan", ExtScanStart);
			}
		);

		// Stage 2: configuration re-merge ∥ Vine gRPC server start. The
		// re-merge needs the finished extension scan (stage 1); Vine only
		// binds its listeners and needs neither configuration nor scan.
		tokio::join!(
			async {
				// [Config] [Re-merge] - now that ScannedExtensions is
				// populated, run the merge a second time so
				// `CollectDefaultConfigurations`
				// can walk extension manifests and seed `git.enabled = true`,
				// `git.path = null`, `git.autoRepositoryDetection = true`, plus
				// every other `contributes.configuration.properties[*].default`
				// the scanned extensions declare. The first-pass merge
				// logged "0 top-level keys"; this pass should
				// log a much larger count. User / workspace
				// overrides applied during the first pass are
				// preserved because the merge order is Default → User →
				// Workspace and the cached User/Workspace JSON
				// files are re-read each call.
				#[cfg(feature = "Telemetry")]
				let ConfigRemergeStart = crate::IPC::DevLog::NowNano::Fn();

				let _ = ConfigurationInitializeFn(&PostSetupEnvironment).await;

				otel_span!(
					"lifecycle:config:remerge-after-extension-scan",
					ConfigRemergeStart
				);
			},
			async {
				// [Vine] [gRPC]
				#[cfg(feature = "RouteCocoon")]
				{
					#[cfg(feature = "Telemetry")]
					let VineStart = crate::IPC::DevLog::NowNano::Fn();

					let _ = VineStartFn(
						PostSetupAppHandle.clone(),
						"127.0.0.1:50051".to_string(),
						"127.0.0.1:50052".to_string(),
					)
					.await;

					otel_span!("lifecycle:vine:start", VineStart);
				}

				#[cfg(not(feature = "RouteCocoon"))]
				{
					let _ = &PostSetupAppHandle;

					dev_log!(
						"lifecycle",
						"[Vine] [gRPC] skipped (RouteCocoon feature off)"
					);
				}
			}
		);

		// Stage 3: Cocoon ∥ Air. Both sidecars connect back to the Vine
		// pool started in stage 2; Cocoon additionally consumes the
		// finished extension scan (stage 1) for its init payload. They
		// have no dependency on each other.
		tokio::join!(
			async {
				// [Cocoon] [Sidecar] - skipped when Disable=true so the
				// workbench loads without an extension host. Useful for
				// bisecting whether typing-input regressions originate in
				// Cocoon's gRPC handlers or upstream / Tauri / WKWebView.
				if !crate::Route::Spawns_Cocoon(&PostSetupRoute) {
					dev_log!(
						"cocoon",
						"[Route] ExtensionHost={}: Cocoon spawn SKIPPED",
						crate::Route::ExtensionHost::As_Str(
							PostSetupRoute.ExtensionHost
						)
					);
				} else if IsLandDisabled() {
					dev_log!(
						"cocoon",
						"[Cocoon] [Start] Disable=true: Cocoon spawn SKIPPED \
						 (workbench will run without extensions)"
					);
				} else {
					#[cfg(feature = "Telemetry")]
					let CocoonStart = crate::IPC::DevLog::NowNano::Fn();

					let _ = CocoonStartFn(
						&PostSetupAppHandle,
						&PostSetupEnvironment,
					)
					.await;

					otel_span!("lifecycle:cocoon:start", CocoonStart);
				}
			},
			async {
				// [Air] [Sidecar] - daemon for updates / downloads / signing /
				// indexing / system monitoring. Spawn parallel to Cocoon; both
				// are sidecars in the Vine pool. AirStart returns Ok(()) even
				// on spawn failure (graceful degradation - workbench works
				// without Air, just without those background capabilities).
				// Skipped under `Disable=true` for parity with Cocoon.
				if IsLandDisabled() {
					dev_log!(
						"grpc",
						"[Air] [Start] Disable=true: Air spawn SKIPPED"
					);
				} else {
					#[cfg(feature = "Telemetry")]
					let AirStartT0 = crate::IPC::DevLog::NowNano::Fn();

					let _ =
						AirStartFn(&PostSetupAppHandle, &PostSetupEnvironment)
							.await;

					otel_span!("lifecycle:air:start", AirStartT0);
				}
			}
		);

		// [Lifecycle] [Phase] Advance Starting → Ready now that the gRPC
		// server + Cocoon sidecar + extension scan have all finished. Wind's
		// `TauriChannel("lifecycle").listen("onDidChangePhase")` subscribers
		// fire so long-running services can start pulling.
		AppStateForSetup
			.Feature
			.Lifecycle
			.AdvanceAndBroadcast(2, &PostSetupAppHandle);

		crate::otel_event!(
			"mountain:lifecycle:phase",
			&[
				("lifecycle.phase", "ready"),
				("lifecycle.transition", "starting->ready")
			]
		);

		// Schedule a background transition to Restored (3), then Eventually
		// (4). Sky/Wind are the authoritative signal - they call
		// `lifecycle:advancePhase` over Tauri IPC when the workbench is
		// truly interactive (`Restored`) and when late-binding extensions
		// should stop blocking (`Eventually`). `AdvanceAndBroadcast`
		// rejects backwards/same-phase advances, so the timers below are pure
		// fallbacks: if Sky has already driven the phase, these become no-ops
		// and log nothing visible.
		//
		// The windows are deliberately generous - a debug-electron cold
		// boot with 98 extensions has been observed to finish its
		// `$activateByEvent("*")` burst at ~3.5 s on an M4 mini and
		// noticeably later on older hardware. The previous 2 s / 5 s
		// timings ran the risk of flipping Restored while the burst was
		// still in flight, which prematurely unblocked services gated on
		// "the editor is interactive". 8 s / 15 s keeps a safety margin
		// without visibly delaying late-binding extensions that legitimately
		// need Eventually to fire.
		let LifecycleStateClone = AppStateForSetup.Feature.Lifecycle.clone();

		let AppHandleForPhase = PostSetupAppHandle.clone();

		tauri::async_runtime::spawn(async move {
			tokio::time::sleep(tokio::time::Duration::from_millis(8_000)).await;

			if LifecycleStateClone.GetPhase() < 3 {
				dev_log!(
					"lifecycle",
					"[Lifecycle] [Fallback] Sky did not advance to Restored \
					 within 8s; Mountain auto-advancing (current phase={})",
					LifecycleStateClone.GetPhase()
				);

				LifecycleStateClone.AdvanceAndBroadcast(3, &AppHandleForPhase);

				crate::otel_event!(
					"mountain:lifecycle:phase",
					&[
						("lifecycle.phase", "restored"),
						("lifecycle.transition", "fallback")
					]
				);
			}

			tokio::time::sleep(tokio::time::Duration::from_millis(15_000))
				.await;

			if LifecycleStateClone.GetPhase() < 4 {
				dev_log!(
					"lifecycle",
					"[Lifecycle] [Fallback] Sky did not advance to Eventually \
					 within 23s total; Mountain auto-advancing (current \
					 phase={})",
					LifecycleStateClone.GetPhase()
				);

				LifecycleStateClone.AdvanceAndBroadcast(4, &AppHandleForPhase);

				crate::otel_event!(
					"mountain:lifecycle:phase",
					&[
						("lifecycle.phase", "eventually"),
						("lifecycle.transition", "fallback")
					]
				);
			}
		});

		// Hidden-until-ready safety reveal lives in `AppLifecycleSetup` right
		// after `WindowBuild` (scheduled before post-setup), so a slow
		// post-setup never delays or loses it.
		otel_span!("lifecycle:postsetup:complete", PostSetupStart);

		dev_log!(
			"lifecycle",
			"[Lifecycle] [PostSetup] Complete. System ready."
		);
	});

	Ok(())
}
