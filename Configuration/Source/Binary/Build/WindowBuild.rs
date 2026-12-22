//! # Mountain::Binary::Build::WindowBuild: main window construction
//!
//! ## Contract
//!
//! - `WindowBuild(<Application>, <LocalhostURL>, <ServerURL>, <Route>) ->
//!   Result<WebviewWindow<Wry>, Box<dyn Error>>`: builds the `main` webview
//!   window at the route's initial target (`WebviewUrl::App` for
//!   `Workbench=Embedded`, the vanilla server URL for `Workbench=Server`,
//!   otherwise the localhost URL - or `LandDevURL` when set, see
//!   `Route::Initial_URL`), installs the diagnostic and Cmd+Z/Cmd+Y
//!   initialization scripts, applies the macOS overlay titlebar or
//!   Windows/Linux borderless decoration, and enables devtools hooks when
//!   `Inspect` (`Common::Probe::Diagnostics::Variable_Inspect`) or
//!   `DebugServer` (`Common::Probe::DebugServer::Variable`) is set in debug
//!   builds. With `LandDevURL` set (the live dev server path) the window is
//!   created visible and focused (`visible(!Dev)`, `focused(Dev)`), built
//!   incognito (`incognito(Dev)` - non-persistent `WKWebsiteDataStore`, no
//!   WebView HTTP cache across dev launches), shown + focused right after
//!   build, and the first click or key press reloads the page once if the
//!   workbench never mounted (the dev server may still have been starting when
//!   the webview navigated); otherwise it is hidden-until-ready and
//!   `AppLifecycle` reveals it on phase 3 / the 3 s safety timer.
//! - `FolderQuery() -> String`: returns `folder=<encoded>` from
//!   `RecentlyOpened.json` when the path resolves to a directory, else `""`;
//!   `Route::Initial_URL` turns it into the route-specific URL.
//! - Refuses a missing or malformed recent-folder record by falling back to
//!   plain `index.html` (mechanism: `match`/early return); propagates URL parse
//!   and window build errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not show the window in the hidden-until-ready path, open DevTools
//!   automatically, or wait for the frontend ready signal; `AppLifecycle` owns
//!   those steps (the `LandDevURL` dev path shows + focuses the window here).
//! - `FolderQuery` reads only the first resolvable workspace entry.
//!
//! Implementation detail: `FolderQuery` is used only by `WindowBuild`.

use tauri::{App, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};

use crate::IPC::WindServiceHandlers::Utilities::RecentlyOpened::Read::Fn as ReadRecentlyOpened;

/// Creates and configures the hidden main application window.
///
/// # Platform-Specific Behavior
///
/// - macOS: overlay title bar with hidden title, decorations enabled, content
///   protected around the traffic lights.
/// - Windows/Linux: `decorations(false)` so the workbench draws its own chrome.
/// - Debug builds: `Inspect` (non-empty, not `0`) enables `devtools(true)`;
///   `DebugServer` installs an on-page-load console capture script.
///
/// # Errors
///
/// Returns an error when the initial URL cannot be parsed or the Tauri window
/// builder fails.
pub fn WindowBuild(
	Application:&mut App,

	LocalhostURL:String,

	ServerURL:String,

	Route:&crate::Route::Struct,
) -> Result<tauri::WebviewWindow<Wry>, Box<dyn std::error::Error>> {
	// Restore the most-recently-opened folder so the webview boots
	// directly into the workspace. Without this, every launch lands
	// on the Welcome tab, the user clicks "Open Folder", and the
	// `pickFolderAndOpen` handler fires `Window.navigate()` - a hard
	// reload that wipes workbench state mid-initialisation and is
	// the direct cause of the purple splash flash, stuttering paint,
	// empty `@builtin` sidebar, and broken keybindings (every layer
	// has to boot twice and the second pass often loses references
	// to the first). Using `?folder=...` in the initial URL skips
	// that destructive round-trip.
	let Query = FolderQuery();

	// The live dev server (`LandDevURL`) is already serving the page, so the
	// hidden-until-ready dance (phase 3 / 3 s safety timer) is skipped: the
	// dev window is created visible and focused immediately.
	let Dev = !crate::Route::Dev_URL().is_empty();

	// Configure window builder with base settings.
	//
	// `visible(false)` is the hidden-until-ready pattern. Tauri's default
	// is to show the window the instant it's built, which paints the native
	// chrome + Base.astro's `#1e1e1e` inline background + VS Code theme CSS
	// + workbench DOM in four separate repaints over the first ~200 ms -
	// observed as the "purple/dark flash" and panel-pop flicker.
	//
	// Mountain shows the window explicitly when the frontend's
	// `lifecycle:advancePhase(3)` (Restored) arrives, which fires after
	// `.monaco-workbench` is attached and the first frame is ready. A 3 s
	// safety timer in `AppLifecycle` guarantees the window appears even if
	// Sky crashes before signalling phase 3.
	// Diagnostic initialization script. Runs at `document_start`, BEFORE any
	// page <script> tag executes. Captures the state of Tauri's IPC bridge
	// at the earliest possible point so a missing injection (forked Tauri
	// runtime, mis-scoped capability, race condition) is detectable from
	// the captured DevTools console + `window.__MOUNTAIN_TAURI_DIAG`
	// snapshot - without depending on the rest of the bundle loading.

	// Capture-phase keydown listener that fires BEFORE WKWebView dispatches
	// undo:/redo: via doCommandBySelector:. Even without a native menu entry
	// WKWebView binds Cmd+Z to NSUndoManager through its internal responder
	// chain. preventDefault() at the capture phase stops that dispatch so
	// Monaco's own keydown handler handles the undo stack exclusively.
	// Cmd+Y (redo) is included for completeness. Monaco's handlers still fire
	// and process the keystroke normally - only the native NSUndoManager path
	// is blocked.

	let mut WindowBuilder =
		WebviewWindowBuilder::new(Application, "main", if crate::Route::Embedded_Branch(Route) {
		#[cfg(feature = "RouteEmbedded")]
		{
			WebviewUrl::App("index.html".into())
		}

		#[cfg(not(feature = "RouteEmbedded"))]
		{
			return Err(
				"Route Workbench=Embedded requires the RouteEmbedded feature"
					.into(),
			);
		}
	} else {
		let InitialURL =
			crate::Route::Initial_URL(Route, &LocalhostURL, &ServerURL, &Query);

		WebviewUrl::External(InitialURL.parse::<tauri::Url>()?)
	})
			.use_https_scheme(false)
			.initialization_script(r#"(function() {
		if (window.__MOUNTAIN_TAURI_DIAG) { return; }

		const Stamp = (Reason) => ({
			at: Date.now(),
			reason: Reason,
			hasTAURI_INTERNALS: typeof window.__TAURI_INTERNALS__ === 'object' && window.__TAURI_INTERNALS__ !== null,
			invokeOnInternals: typeof window.__TAURI_INTERNALS__?.invoke === 'function',
			hasTAURI: typeof window.__TAURI__ === 'object' && window.__TAURI__ !== null,
			invokeOnTauriCore: typeof window.__TAURI__?.core?.invoke === 'function',
			invokeOnTauriDirect: typeof window.__TAURI__?.invoke === 'function',
			hasIPCPostMessage: typeof window.ipc?.postMessage === 'function',
			origin: window.location.origin,
			url: window.location.href,
		});

		window.__MOUNTAIN_TAURI_DIAG = { initial: Stamp('initialization_script') };

		try {

			window.addEventListener('DOMContentLoaded', () => {
				window.__MOUNTAIN_TAURI_DIAG.dom_content_loaded = Stamp('DOMContentLoaded');
			});

			window.addEventListener('load', () => {
				window.__MOUNTAIN_TAURI_DIAG.load = Stamp('load');
			});
		} catch {}
	})();"#)
			.initialization_script(r#"(function() {
		document.addEventListener('keydown', function(e) {
			if (e.metaKey && !e.ctrlKey && !e.altKey) {
				if (e.key === 'z' || e.key === 'Z') { e.preventDefault(); }

				if (e.key === 'y' || e.key === 'Y') { e.preventDefault(); }
			}
		}, true);
	})();"#)
			.zoom_hotkeys_enabled(true)
			.browser_extensions_enabled(false)
			// Dev path: a non-persistent WKWebsiteDataStore keeps the
			// WebView HTTP cache and website data out of the process
			// entirely, so a restarted dev app never serves stale modules
			// or product.json from an earlier launch (the live dev server
			// already sends Cache-Control: no-store).
			.incognito(Dev)

			// macOS first-responder: by default WKWebView swallows the
			// first click on an unfocused window as a "make me key"
			// no-op and the click never reaches the inner content. With
			// `Inspect=1` running DevTools alongside the main window
			// every switch-back to the editor needed two clicks - first
			// to focus the NSWindow, second to actually focus the
			// Monaco textarea - which the user reports as "I clicked,
			// I'm typing, nothing's happening". `accept_first_mouse`
			// flips the responder chain so the first click already
			// reaches WKWebView's content and the textarea picks up
			// keyboard input immediately.
			.accept_first_mouse(true)
			.title(crate::TauriConfig::ProductName)
			.resizable(true)
			.inner_size(1400.0, 900.0)
			.shadow(true)
			.visible(!Dev)
			.focused(Dev);

	#[cfg(target_os = "macos")]
	{
		// Overlay style lets VS Code's custom titlebar paint behind the
		// traffic-light buttons. `hidden_title(true)` suppresses the OS
		// title text so it doesn't collide with the workbench menubar.
		// `decorations(true)` is REQUIRED for the traffic lights to
		// render - turning decorations off also removes the buttons and
		// breaks the native drag + resize handles entirely on macOS.
		// `content_protected(true)` tells macOS to reserve a safe zone
		// around the traffic-light cluster so WKWebView content doesn't
		// render underneath them, preventing click-through and visual
		// overlap with the workbench titlebar.
		WindowBuilder = WindowBuilder
			.title_bar_style(tauri::TitleBarStyle::Overlay)
			.hidden_title(true)
			.decorations(true)
			.content_protected(true);
	}

	#[cfg(any(target_os = "windows", target_os = "linux"))]
	{
		WindowBuilder = WindowBuilder.decorations(false);
	}

	// Enable WKWebView inspection when InDebug mode + Inspect=1.
	// This sets WKWebView.isInspectable via Wry's devtools flag so that
	// external inspectors (Safari/Web Inspector) can attach.
	#[cfg(debug_assertions)]
	{
		if std::env::var(Common::Probe::Diagnostics::Variable_Inspect)
			.map(|v| v != "0" && !v.is_empty())
			.unwrap_or(false)
		{
			WindowBuilder = WindowBuilder.devtools(true);
		}
	}

	#[cfg(debug_assertions)]
	{
		if std::env::var(Common::Probe::DebugServer::Variable)
			.map(|v| v != "0" && !v.is_empty())
			.unwrap_or(false)
		{
			// Installed at document start (`initialization_script`), not after
			// load: early script errors, CSP/TrustedTypes violations and
			// unhandled rejections must reach the debug console buffer too.
			WindowBuilder = WindowBuilder.initialization_script(
				r#"(function() {
				if (window.__MOUNTAIN_DEBUG_CONSOLE) { return; }

				window.__MOUNTAIN_DEBUG_CONSOLE = [];

				function pushLog(level, args) {
					var argStrings = Array.prototype.map.call(args, function(arg) {
						if (typeof arg === "object") {
							try { return JSON.stringify(arg); } catch (e) { return String(arg); }
						}
						return String(arg);
					});
					window.__MOUNTAIN_DEBUG_CONSOLE.push({ level: level, messages: argStrings, timestamp: Date.now() });
					if (window.__MOUNTAIN_DEBUG_CONSOLE.length > 1000) {
						window.__MOUNTAIN_DEBUG_CONSOLE = window.__MOUNTAIN_DEBUG_CONSOLE.slice(-1000);
					}
				}

				["log", "error", "warn", "info", "debug"].forEach(function(level) {
					var orig = console[level];
					console[level] = function() {
						pushLog(level, arguments);
						if (orig) { orig.apply(console, arguments); }
					};
				});

				window.addEventListener("error", function(event) {
					pushLog("error", [event.message || String(event.error || "error")]);
				});

				window.addEventListener("unhandledrejection", function(event) {
					var Reason = event.reason;

					// VS Code treats a cancelled promise as an expected outcome
					// (`isCancellationError`): a cancelled search or request must
					// not be reported as a console error.
					if (Reason && Reason.name === "Canceled" && Reason.message === "Canceled") {
						return;
					}

					var Detail =
						Reason && Reason.stack
							? String(Reason) + "\n" + Reason.stack
							: String(Reason);

					pushLog("error", ["Unhandled rejection: " + Detail]);
				});

				window.addEventListener("securitypolicyviolation", function(event) {
					pushLog("error", [
						"Content Security Policy violation: " + event.violatedDirective + " blocked " + event.blockedURI + (event.sample ? " (" + event.sample.slice(0, 80) + ")" : "")
					]);
				});
			})();"#,
			);
		}
	}

	// Build the main window

	// DevTools handling lives in `Binary/Main/AppLifecycle.rs` (opt-in via
	// `Inspect`, gated on `cfg(debug_assertions)`). Do not call
	// `open_devtools()` here as well: that opens a second DevTools window.

	// Dev path: if the webview navigated before the dev server answered the
	// page can stay blank; the first click or key press reloads it once
	// (debounced) when the workbench never mounted.
	if Dev {
		WindowBuilder = WindowBuilder.initialization_script(
			r#"(function() {
				if (window.__LAND_DEV_CLICK_LOAD__) { return; }
				window.__LAND_DEV_CLICK_LOAD__ = true;
				var Last = 0;
				var Retry = function() {
					try {
						if (document.querySelector(".monaco-workbench")) { return; }
						var Now = Date.now();
						if (Now - Last < 2000) { return; }
						Last = Now;
						window.location.reload();
					} catch (e) {}
				};
				document.addEventListener("pointerdown", Retry, true);
				document.addEventListener("keydown", Retry, true);
			})();"#,
		);
	}

	let Window = WindowBuilder.build()?;

	if Dev {
		let _ = Window.show();

		let _ = Window.set_focus();
	}

	Ok(Window)
}

/// Builds the recent-folder query (`folder=<encoded>`), or `""` when
/// `~/.fiddee/workspaces/RecentlyOpened.json` has no entry for the previous
/// session's workspace, the file is missing/malformed, or the path is not a
/// directory.
///
/// The returned string is already URL-encoded and safe to feed to
/// `Route::Initial_URL`.
fn FolderQuery() -> String {
	let Recent =
		M!(Take_Ok_Or(ReadRecentlyOpened(), Value, _, return String::new()));

	let Workspaces = match M!(Recent |> Key("workspaces") |> Listed) {
		Some(Array) if !Array.is_empty() => Array,

		_ => return String::new(),
	};

	// VS Code's Recently-Opened record can store the folder under a few
	// different shapes depending on whether the entry came from the
	// extension host, the workbench, or a `$deltaWorkSpaceFolders`
	// broadcast. Probe them in the same priority order the workbench
	// itself uses in `getRecentlyOpenedWorkSpaces`.
	let Probe = |Entry:&serde_json::Value| -> Option<String> {
		// Mountain's own writer emits `{ uri: "file://...", label }` (see
		// `RecentlyOpened.json` on a freshly closed window). VS Code's
		// historical `folderUri` / `workspace.configPath` shapes are kept
		// as fallbacks so imported profiles and third-party writers keep
		// working.
		M!(Entry
			|> Key("uri")
			|> Texted
			|> Map(str::to_string)
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Child("path")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("workspace")
				|> Child("configPath")
				|> Child("path")
				|> Texted
				|> Map(str::to_string))))
	};

	let FolderPath = M!(Take_Some_Or(
		Workspaces.iter().find_map(Probe),
		Path,
		return String::new()
	));

	// Strip any `file://` scheme so the query param is a plain path
	// the workbench will stringify into a `file:` URI itself; leaving
	// the scheme in doubles up and breaks the URL-decode on the other
	// side (observed as the second `?folder=` boot path appearing as
	// `file:/Volumes/...` in `wb:boot`).
	let WithoutScheme = FolderPath
		.strip_prefix("file://")
		.unwrap_or(FolderPath.as_str())
		.to_string();

	// RecentlyOpened.json stores workspace URIs with a trailing slash
	// (`file:///Volumes/.../Mountain/`). Drop it before encoding into
	// the URL so the workbench-side `URI.revive({ scheme: "file",
	// path: <param> })` produces a folder URI that matches the
	// workbench's own `URI.from(<file>)` results - which never carry
	// a trailing slash on the parent directory. The mismatch caused
	// `IUriIdentityService.extUri.relativePath` to return absolute
	// paths and breadcrumbs / quick-pick / Problems-panel labels to
	// render absolute `/Volumes/<vol>/...` paths instead of the
	// workspace-relative short form. Preserve `/` itself when the path IS
	// root (vanishing edge case but cheap to guard).
	let TrailingTrimmed = WithoutScheme.trim_end_matches('/');

	let Normalised = if TrailingTrimmed.is_empty() {
		"/".to_string()
	} else {
		TrailingTrimmed.to_string()
	};

	if !std::path::Path::new(&Normalised).is_dir() {
		return String::new();
	}

	url::form_urlencoded::Serializer::new(String::new())
		.append_pair("folder", &Normalised)
		.finish()
}
