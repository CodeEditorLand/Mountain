//! # LibraryMountain::Binary::Build::Builder::WindowBuild::WindowBuild: main window construction
//!
//! ## Contract
//!
//! - `Fn(<Application>, <LocalhostURL>, <ServerURL>, <Route>) ->
//!   Result<WebviewWindow<Wry>, Box<dyn Error>>`: builds the `main` webview
//!   window at the route's initial target (`WebviewURL::App` for
//!   `Workbench=Embedded`, the vanilla server URL for `Workbench=Server`,
//!   otherwise the localhost URL - or `LandDevURL` when set, see
//!   `Route::URL::Initial_URL::Fn`). In debug builds the implicit
//!   `build.devUrl` fallback is published only when that URL accepts a TCP
//!   connection, so a static debug build with no dev server loads the embedded
//!   frontend instead of an unreachable dev URL; an explicit `LandDevURL` still
//!   wins unconditionally. Installs the Tauri IPC diagnostic script in debug
//!   builds and the Cmd+Z/Cmd+Y guard on macOS, applies the macOS overlay
//!   titlebar or Windows/Linux borderless decoration, and enables devtools
//!   hooks when `Inspect`
//!   (`Common::Probe::Diagnostics::Disable::Variable_Inspect::Const`) or
//!   `DebugServer` (`Common::Probe::DebugServer::Constants::Variable::Const`)
//!   is set in debug builds. On Windows, WebView2 remote debugging (CDP) is
//!   enabled by `CdpPort` (`1`/`true` = 9222, a numeric port, `0` disables);
//!   debug builds default to 9222 and release builds leave it off unless
//!   requested. With `LandDevURL` set (the live dev server path) the window is
//!   created visible and focused (`visible(!Dev)`, `focused(Dev)`), built
//!   incognito (`incognito(Dev)` - non-persistent `WKWebsiteDataStore`, no
//!   WebView HTTP cache across dev launches), shown + focused right after
//!   build, and the first click or key press reloads the page once if the
//!   workbench never mounted (the dev server may still have been starting when
//!   the webview navigated); otherwise it is hidden-until-ready and
//!   `AppLifecycle` reveals it on phase 3 / the 3 s safety timer.
//! - Installs the WebView2 permission policy: debug builds allow every
//!   permission by default so a local run never blocks on a prompt
//!   (`LandTrustAllPermissions=0` restores the narrow policy); the narrow
//!   policy allows local fonts only.
//! - Makes the webview an application shell rather than a browser: the builder
//!   runs through `WebviewNative::Configure::Fn` (browser accelerator keys off
//!   so F5/Ctrl+R/Ctrl+P/Ctrl+Shift+P/F1/Ctrl+F/Ctrl+Shift+F/Ctrl+W reach the
//!   VS Code workbench, native zoom hotkeys off, DevTools gated by
//!   `WebviewNative::DevTools_Allowed::Fn`), and after build
//!   `WebviewNative::Harden::Fn` disables WebView2's default context menus
//!   (Print/Reload/Save As/Inspect/View Source), status bar and zoom control
//!   and re-applies the DevTools gate through the live `ICoreWebView2Settings`.
//!   Debug builds keep DevTools enabled for CDP and `Inspect=1`; release builds
//!   disable `AreDevToolsEnabled` unless `Inspect` is set.
//! - Keeps workbench timers and renderer priority at full speed while the
//!   window is minimized, occluded or hidden to the tray:
//!   `background_throttling(BackgroundThrottlingPolicy::Disabled)` maps to
//!   `WKInactiveSchedulingPolicy::None` on macOS 14+ and, through the vendored
//!   Wry, to `--disable-background-timer-throttling`,
//!   `--disable-backgrounding-occluded-windows` and
//!   `--disable-renderer-backgrounding` on Windows. Linux WebKitGTK ignores the
//!   policy.
//! - On `Transport=VinegRPC|VinegRPCWeb` routes, installs an
//!   `initialization_script` that sets `window.__LAND_GRPC_ENDPOINT__`
//!   (`http(s)://127.0.0.1:<MountainPort>`, `https` when
//!   `MOUNTAIN_ENABLE_TLS`), `window.__LAND_GRPC_TOKEN__`
//!   (`Vine::Security::Token::SessionToken::Fn()`) and
//!   `window.__LAND_GRPC_SHELL__` before any page script runs, so Sky's
//!   `LoadgRPCRendererClient` can construct `CreategRPCChannelClient({
//!   Endpoint, Token, Shell })`. The `window.__LAND_GRPC_*` property names are
//!   frozen renderer wire globals (`__LAND_*` SCREAMING_SNAKE_CASE preserved
//!   verbatim; `GRPC` is uppercase by convention like `MOUNTAIN_GRPC_*`),
//!   shared with Sky's `InstallHost`/`CreategRPCBridge` and Wind's
//!   `gRPCChannelClient`; rename only with a coordinated producer/consumer
//!   compatibility migration.
//! - `FolderQuery::Fn() -> String`: returns `workspace=<encoded file: URI>` for
//!   a boot-resolved `.code-workspace` file, else `folder=<encoded>` for the
//!   boot-resolved initial folder (CLI `--Folder` / `Open` env / recent list /
//!   CWD / HOME) when the path resolves to a directory, else `""`;
//!   `Route::URL::Initial_URL::Fn` turns it into the route-specific URL, and
//!   the `Embedded` branch appends it to `WebviewUrl::App` as a query-only
//!   reference (`?workspace=...` or `?folder=...`) so the asset protocol boots
//!   straight into the restored workspace instead of an empty window.
//! - Refuses a missing or malformed recent-folder record by falling back to
//!   plain `index.html` (mechanism: `match`/early return); propagates URL parse
//!   and window build errors (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not show the window in the hidden-until-ready path, open DevTools
//!   automatically, or wait for the frontend ready signal; `AppLifecycle` owns
//!   those steps (the `LandDevURL` dev path shows + focuses the window here).
//! - `FolderQuery` reads only the first resolvable single-folder entry; a
//!   multi-root workspace is carried as its `.code-workspace` file URI.
//!
//! Implementation detail: `FolderQuery` is used only by `WindowBuild::Fn`.

/// Creates and configures the hidden main application window.
///
/// # Platform-Specific Behavior
///
/// - macOS: overlay title bar with hidden title, decorations enabled, content
///   protected around the traffic lights.
/// - Windows/Linux: `decorations(false)` so the workbench draws its own chrome.
/// - All platforms: browser accelerator keys and native zoom hotkeys are
///   disabled through `WebviewNative::Configure::Fn`; DevTools is enabled only
///   in debug builds or when `Inspect` is truthy.
/// - Windows: `WebviewNative::Harden::Fn` disables WebView2 default context
///   menus, status bar and zoom control after build.
/// - Debug builds: installs `TauriDiag`; `DebugServer` installs an on-page-load
///   console capture script. The dev-only `DevClickReload` script, HTTPS
///   certificate bypass and CDP no-focus check are compiled out of release
///   builds. `UndoRedo` is installed on macOS only (WKWebView's native
///   responder-chain undo).
///
/// # Errors
///
/// Returns an error when the initial URL cannot be parsed or the Tauri window
/// builder fails.
pub fn Fn(
	Application:&mut App,

	LocalhostURL:String,

	ServerURL:String,

	Route:&crate::Route::Record::RouteRecordRow,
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
	let Query = super::FolderQuery::Fn();

	// A normal `tauri dev` session sets `build.devUrl` and Tauri waits for it
	// to accept TCP connections before launching the app; `LandDevURL` remains
	// the explicit override. A static debug build still carries the same config
	// value, but no dev server is listening, so only publish the implicit
	// fallback when it is actually reachable. Otherwise the route resolves to
	// the embedded localhost frontend instead of an ERR_CONNECTION_REFUSED
	// page.
	// The reachability probe below blocks the main thread for its whole
	// timeout when no dev server is listening (a refused Windows loopback
	// connect retries for ~2 s), so only run it when its result can be used:
	// an explicit `LandDevURL` already wins over the implicit `build.devUrl`.
	let ExplicitDevURL = crate::Route::URL::Dev_URL::Fn();

	let ConfiguredDevURL = if cfg!(debug_assertions)

		&& ExplicitDevURL.is_empty()

	{
		match Application.config().build.dev_url.as_ref() {
			Some(URL) if super::Dev_URL_Reachable::Fn(URL.as_str()) => {
				URL.to_string()
			},

			Some(URL) => {
				log::info!(
					"[WindowBuild] build.devUrl {} is not accepting connections; using the embedded frontend",

					URL
				);

				String::new()
			},

			None => String::new(),
		}
	} else {
		String::new()
	};

	if ExplicitDevURL.is_empty() && !ConfiguredDevURL.trim().is_empty() {
		crate::Route::URL::Set_Dev_URL::Fn(ConfiguredDevURL.trim());
	}

	let DevURL = crate::Route::URL::Dev_URL::Fn();

	// The live dev server (`LandDevURL`) is already serving the page, so the
	// hidden-until-ready dance (phase 3 / 3 s safety timer) is skipped: the
	// dev window is created visible and focused immediately.
	let Dev = !DevURL.is_empty();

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
	let mut WindowBuilder = WebviewWindowBuilder::new(
		Application,

		"main",

		if crate::Route::Branch::Predicate::Embedded_Branch::Fn(Route) {
			#[cfg(feature = "RouteEmbedded")]
			{
				// Embedded loads the Tauri asset protocol directly. Carry the
				// `?folder=` query just like the bundled routes: a bare
				// `index.html` drops the restored workspace, boots the empty
				// window, and later folder opens have to navigate/reload the
				// document (losing dirty editors). `Embedded_App_Path` turns a
				// non-empty query into a query-only relative reference that
				// resolves against the app origin (`/` on Windows,
				// `tauri://localhost/` elsewhere, the dev URL in dev builds).
				WebviewUrl::App(
					crate::Route::URL::Initial_URL_With_Dev::Embedded_App_Path(
						&Query,
					)
					.into(),
				)
			}

			#[cfg(not(feature = "RouteEmbedded"))]
			{
				return Err(
				"Route Workbench=Embedded requires the RouteEmbedded feature"
					.into(),
			);
			}
		} else {
			let InitialURL = crate::Route::URL::Initial_URL::Fn(
				Route,

				&LocalhostURL,

				&ServerURL,

				&Query,
			);

			WebviewUrl::External(InitialURL.parse::<tauri::Url>()?)
		},
	)
	.use_https_scheme(false)
	.on_permission_request(|_, Kind| {
		if super::Trust_All_Permissions::Fn() {
			tauri::webview::PermissionResponse::Allow
		} else {
			match Kind {
				tauri::webview::PermissionKind::LocalFonts => {
					tauri::webview::PermissionResponse::Allow
				},

				_ => tauri::webview::PermissionResponse::Default,
			}
		}
	})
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
	.focused(Dev)

	// Terminals, tasks, file watchers and the extension host keep running in
	// this webview while the window is minimized, occluded or hidden to the
	// tray; browser throttling would clamp their timers to roughly 1 Hz.
	.background_throttling(
		tauri::utils::config::BackgroundThrottlingPolicy::Disabled,
	);

	// Diagnostic Tauri IPC bridge capture. Runs at `document_start`, BEFORE
	// any page <script> tag executes, so a missing injection (forked Tauri
	// runtime, mis-scoped capability, race condition) is detectable from the
	// captured DevTools console + `window.__MOUNTAIN_TAURI_DIAG` snapshot
	// without depending on the rest of the bundle loading. Diagnostic-only:
	// debug builds only, so the release product carries no diagnostic global
	// or script.
	#[cfg(debug_assertions)]
	{
		WindowBuilder = WindowBuilder.initialization_script(Script!(
			"Binary/Build/Builder/WindowBuild/TauriDiag"
		));
	}

	// Capture-phase keydown listener that fires BEFORE WKWebView dispatches
	// undo:/redo: via doCommandBySelector:. Even without a native menu entry
	// WKWebView binds Cmd+Z to NSUndoManager through its internal responder
	// chain. preventDefault() at the capture phase stops that dispatch so
	// Monaco's own keydown handler handles the undo stack exclusively.
	// Cmd+Y (redo) is included for completeness. Monaco's handlers still fire
	// and process the keystroke normally - only the native NSUndoManager path
	// is blocked. Platform-only: WKWebView is the only backend with the
	// native responder-chain undo, so non-macOS builds omit the script.
	#[cfg(target_os = "macos")]
	{
		WindowBuilder = WindowBuilder.initialization_script(Script!(
			"Binary/Build/Builder/WindowBuild/UndoRedo"
		));
	}

	// Native shell policy: VS Code owns every accelerator and context menu.
	// Wry defaults to WebView2's browser accelerator keys enabled, so
	// Ctrl+Shift+P / Ctrl+P / F5 / Ctrl+R / F1 / Ctrl+F would otherwise be
	// consumed by WebView2's native Print/Reload/Find actions before the
	// workbench sees them. Disable them at creation; the post-build Harden step
	// covers the settings Tauri's builder does not expose.
	WindowBuilder = WebviewNative::Configure::Fn(WindowBuilder);

	// WebView2 browser arguments. Wry normally supplies its default
	// `--disable-features=...` list itself, but calling
	// `additional_browser_args` replaces that list, so include it explicitly
	// whenever we need any extra flag.
	#[cfg(target_os = "windows")]
	{
		let mut Args = String::from(
			"--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection",
		);

		let mut HasExtra = false;

		// The Rest live provider is HTTPS with a loopback self-signed
		// certificate. Allow the local certificate in dev so `pnpm tauri dev`
		// works without a shell-level env override.
		#[cfg(debug_assertions)]
		if Dev && DevURL.trim().to_ascii_lowercase().starts_with("https://") {
			Args.push_str(
				" --autoplay-policy=no-user-gesture-required --ignore-certificate-errors",
			);

			HasExtra = true;
		}

		// Static-build CDP: Chromium exposes its DevTools protocol on this
		// loopback port, letting an external client inspect the real embedded
		// app without `tauri dev` or the live dev server.
		if let Some(Port) = super::CdpPort::Fn() {
			let _ = write!(
				Args,

				" --remote-debugging-port={} --remote-allow-origins=*",

				Port
			);

			HasExtra = true;
		}

		if let Some(Extra) = Hosted::Environment::Read::String(
			"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
		) {
			let Extra = Extra.trim();

			if !Extra.is_empty() {
				Args.push(' ');

				Args.push_str(Extra);

				HasExtra = true;
			}
		}

		if HasExtra {
			WindowBuilder = WindowBuilder.additional_browser_args(&Args);
		}
	}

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

	// DevTools (`AreDevToolsEnabled` / WKWebView.isInspectable) is applied by
	// `WebviewNative::Configure::Fn`: enabled in debug builds (CDP and the
	// Inspect=1 auto-open path) and in release builds only when `Inspect` is
	// truthy.

	#[cfg(debug_assertions)]
	{
		if Hosted::Environment::Read::String(
			Common::Probe::DebugServer::Constants::Variable::Const,
		)
		.map(|v| v != "0" && !v.is_empty())
		.unwrap_or(false)

		{
			// Installed at document start (`initialization_script`), not after
			// load: early script errors, CSP/TrustedTypes violations and
			// unhandled rejections must reach the debug console buffer too.
			WindowBuilder = WindowBuilder.initialization_script(Script!(
				"Binary/Build/Builder/WindowBuild/DebugConsole"
			));
		}
	}

	// Build the main window

	// DevTools handling lives in `Binary/Main/AppLifecycle.rs` (opt-in via
	// `Inspect`, gated on `cfg(debug_assertions)`). Do not call
	// `open_devtools()` here as well: that opens a second DevTools window.

	// Dev path: if the webview navigated before the dev server answered the
	// page can stay blank; the first click or key press reloads it once
	// (debounced) when the workbench never mounted.
	#[cfg(debug_assertions)]
	if Dev {
		WindowBuilder = WindowBuilder.initialization_script(Script!(
			"Binary/Build/Builder/WindowBuild/DevClickReload"
		));
	}

	// Renderer gRPC configuration: `ConnectWeb` runs inside this WebView and
	// cannot read Mountain's process environment. Inject the loopback endpoint,
	// the per-session auth token and the route shell before any page script
	// runs; Sky's `LoadgRPCRendererClient` reads these globals.
	if matches!(
		Route.Transport,

		crate::Route::Dimension::Transport::Enum::DimensionTransportEnum::VinegRPC
			| crate::Route::Dimension::Transport::Enum::DimensionTransportEnum::VinegRPCWeb
	) {
		// Precompiled template + textual JSON substitution: this is a release
		// path executed once per main-window build, so it must not pull the
		// OXC parse/bind/emit pipeline (`Script::Bind`) into the runtime link.
		// The `*_VALUE__` placeholders appear only in expression position in
		// gRPCConfig.ts; the `window.__LAND_GRPC_*__` property names are
		// distinct, stay untouched and are frozen renderer wire globals
		// (`__LAND_*` SCREAMING_SNAKE_CASE, preserved verbatim; `GRPC` is
		// uppercase by convention like `MOUNTAIN_GRPC_*`).
		let gRPCEndpoint = format!(
			"{}://127.0.0.1:{}",

			if Vine::Security::TLS::TLSEnabled::Fn() {
				"https"
			} else {
				"http"
			},

			Vine::Policy::Endpoint::MountainPort::Const
		);

		let gRPCShell = crate::Route::Dimension::Shell::As_Str::Fn(Route.Shell);

		let gRPCToken = Vine::Security::Token::SessionToken::Fn();

		WindowBuilder = WindowBuilder.initialization_script(
			Script!("Binary/Build/Builder/WindowBuild/gRPCConfig")
				.replace(
					"__LAND_GRPC_ENDPOINT_VALUE__",

					&serde_json::to_string(&gRPCEndpoint)
						.unwrap_or_else(|_| String::from("null")),
				)
				.replace(
					"__LAND_GRPC_SHELL_VALUE__",

					&serde_json::to_string(&gRPCShell)
						.unwrap_or_else(|_| String::from("null")),
				)
				.replace(
					"__LAND_GRPC_TOKEN_VALUE__",

					&serde_json::to_string(&gRPCToken)
						.unwrap_or_else(|_| String::from("null")),
				),
		);
	}

	let Window = WindowBuilder.build()?;

	// WebView2's default context menus, status bar and zoom control are browser
	// chrome, not workbench UI. VS Code renders its own DOM context menus and
	// handles zoom through `window:setZoom`; disable the native surfaces on the
	// live controller. No-op on non-Windows targets.
	WebviewNative::Harden::Fn(&Window);

	#[cfg(debug_assertions)]
	if Dev {
		// Automated debug launches (CDP test agents) must not steal focus or
		// flash on the user's primary monitor. An external test launcher may
		// place the window on a secondary display and show it with
		// SW_SHOWNOACTIVATE.
		let Automated = Hosted::Environment::Read::String("CdpPort")
			.map(|Value| !Value.is_empty() && Value != "0")
			.unwrap_or(false);

		if !Automated {
			let _ = Window.show();

			let _ = Window.set_focus();
		}
	}

	Ok(Window)
}

use std::fmt::Write as _;

use tauri::{App, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Wry};

use crate::Binary::Build::Support::WebviewNative;
