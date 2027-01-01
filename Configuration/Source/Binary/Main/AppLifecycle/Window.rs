//! # LibraryMountain::Binary::Main::AppLifecycle::Window: main window build, reveal and debug hooks
//!
//! ## Contract
//!
//! - `Fn(App, AppHandle, LocalhostURL, Route) -> Result<Option<WebviewWindow>,
//!   Box<dyn Error>>`: resolves the optional route server URL, builds the main
//!   window when the route opens one (propagating `WindowBuild` errors),
//!   schedules the hidden-until-ready safety reveal, installs the native
//!   application menu owner (`AppMenu::SetAppMenu::Fn`), and installs
//!   debug-build DevTools auto-open and DebugServer hooks.
//! - `MUST` propagate window-build failure: `WindowBuild` errors return `Err`.
//! - `Inspect` (`Common::Probe::Diagnostics::Disable::Variable_Inspect::Const`)
//!   gates debug-build DevTools auto-open.
//!
//! ## Limits
//!
//! - Does not register services or intercept CloseRequested; `Registrations`
//!   and `Close` own those steps.
//!
//! Because: the window must exist before the close intercept and reveal timers
//! can attach to it.

/// Builds the main window for the route and installs its reveal and debug
/// hooks.
pub fn Fn(
	app: &mut tauri::App,

	app_handle: &tauri::AppHandle,

	localhost_url: String,

	Route: &crate::Route::Record::RouteRecordRow,
) -> Result<Option<tauri::WebviewWindow<tauri::Wry>>, Box<dyn std::error::Error>>
{
	// -------------------------------------------------------------------------
	// [UI] [Window] Build main window
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[UI] [Window] Building main window...");

	// Route branch: `Workbench=Server` launches the vanilla Node server
	// (`serve.js --start-server`) before the window loads and points the
	// webview at its URL. `Workbench=RemoteWeb` does the same when no
	// `LandRemoteURL` is set: the window then loads the local server instead
	// of an empty URL. Every other route leaves `ServerURL` empty.
	let Needs_Server =
		crate::Route::Branch::Predicate::Server_Branch::Fn(Route)
			|| (crate::Route::Dimension::Workbench::As_Str::Fn(
				Route.Workbench,
			) == "RemoteWeb"
				&& crate::Route::URL::Remote_URL::Fn().is_empty());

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
			let AppForServer = app_handle.clone();

			let Started = Hosted::Execution::Spawn::Thread(
				"mountain-server-management",
				0,
				move || -> Result<String, String> {
					let Runtime = Hosted::Execution::Runtime::Current_Thread()
						.map_err(|Error| {
							format!("ServerManagement runtime: {Error}")
						})?;

					Hosted::Execution::Runtime::Block_On_Owned(
						&Runtime,

						crate::ProcessManagement::ServerManagement::Lifecycle::Fn::Fn(
							&AppForServer,
						),
					)
					.map_err(|Error| Error.to_string())
				},
			)
			.expect("ServerManagement thread")
			.join()
			.map_err(|_| String::from("ServerManagement thread panicked"))??;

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

	let MainWindow: Option<tauri::WebviewWindow<tauri::Wry>> =
		if crate::Route::Branch::Predicate::Opens_Window::Fn(Route) {
			#[cfg(feature = "RouteWindow")]
			{
				Some(WindowBuild(app, localhost_url.clone(), ServerURL, Route)?)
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
			let Path = crate::Route::Branch::Path::Runtime_Path::Fn(Route);

			dev_log!(
				"lifecycle",
				"[Route] path={} (Shell={}, Workbench={}): main window \
				 SKIPPED{}",
				Path,
				crate::Route::Dimension::Shell::As_Str::Fn(Route.Shell),
				crate::Route::Dimension::Workbench::As_Str::Fn(Route.Workbench),
				match Path {
					"electron-service" =>
						" (legacy Electron-compat label: no Electron runtime \
						 is launched, no window is opened and no ElectronIPC \
						 renderer transport is constructed; unsupported at \
						 runtime)",

					"headless-service" =>
						" (headless service: Vine gRPC/Cocoon + Air only)",

					_ => "",
				}
			);

			None
		};

	#[cfg(feature = "DebugREPL")]
	{
		crate::Binary::Host::DebugREPL::Watch::Fn("[lifecycle] window built");

		// Capture the live Tauri handle once the window decision is made so
		// the REPL control forms (`call`, `eval`, `alert`, snapshots) can
		// reach the managed ApplicationState/ApplicationRunTime. The REPL
		// itself was installed earlier in the setup preamble; until this runs
		// those forms answer `err {"kind":"not_ready",...}`.
		crate::Binary::Host::DebugREPL::Handles::Attach::Fn(app_handle.clone());
	}

	dev_log!("lifecycle", "[UI] [Window] Main window ready.");

	// Hidden-until-ready safety reveal. Scheduled here (right after the window
	// exists) rather than inside the async post-setup, so a slow or blocked
	// post-setup (config, extension scan, sidecars) never leaves the window
	// hidden. The dev path (`LandDevURL`) already shows + focuses in
	// `WindowBuild`; this re-focuses it after 1 s, and reveals a hidden window
	// after 3 s on every route.
	if let Some(MainWindow) = MainWindow.as_ref() {
		let Dev = !crate::Route::URL::Dev_URL::Fn().is_empty();

		let EmergencyWindow = MainWindow.clone();

		let Delay = match Dev {
			true => 1_000u64,

			false => 3_000u64,
		};

		Hosted::Execution::Spawn::Tauri(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				tokio::time::sleep(tokio::time::Duration::from_millis(Delay))
					.await;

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
			},
		);
	}

	// Install the native application menu owner: startup menu (macOS
	// application submenu plus clipboard Edit submenu; no startup menu on
	// Windows/Linux) and the menu-event handler. The stock workbench's
	// menubar:updateMenubar template then drives the full native menu and its
	// clicks relay the workbench commands, so Cmd+Z routes to Monaco.
	SetAppMenu::Fn(app);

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
		if Hosted::Environment::Read::String(
			Common::Probe::Diagnostics::Disable::Variable_Inspect::Const,
		)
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
		if Common::Probe::DebugServer::Query::Active::Fn() {
			// The DebugServer surface (mode aliases, variable names, default
			// ports) lives in `Common::Probe::DebugServer`.
			dev_log!(
				"lifecycle",
				"[Debug] [Webkit] DebugServer mode={:?} Mountain-port={} \
				 Cocoon-port={}",
				Common::Probe::DebugServer::Mode::Parse::Fn(),
				Common::Probe::DebugServer::Query::MountainPort::Fn(),
				Common::Probe::DebugServer::Query::CocoonPort::Fn()
			);

			match MainWindow.as_ref() {
				Some(MainWindow) => WebKitServer::Fn(MainWindow),

				None => {
					dev_log!(
						"lifecycle",
						"warn: [Debug] [Webkit] DebugServer active but this \
						 route has no main window; skipping WebKitServer"
					);
				},
			}
		}
	}

	Ok(MainWindow)
}

use crate::{Binary::Build::Support::AppMenu::SetAppMenu, dev_log};
#[cfg(debug_assertions)]
use crate::Binary::Host::Debug::WebKitServer;
#[cfg(feature = "RouteWindow")]
use crate::Binary::Build::Builder::WindowBuild::WindowBuild::Fn as WindowBuild;
