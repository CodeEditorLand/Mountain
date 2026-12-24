//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc: remaining nativeHost atoms
//!
//! ## Contract
//!
//! - `Show_Toast(Arguments) -> Result<Value, String>`: on macOS runs `osascript
//!   display notification` from the `title`/`body` options; on Windows it shows
//!   a WinRT toast through `powershell` under the app's `fiddee.editor.binary`
//!   AppUserModelID; on Linux it runs `notify-send --app-name Land -- <title>
//!   [body]` (libnotify) when `notify-send` is on PATH. A non-empty `id` is
//!   recorded in `Live_Toasts` when the notification was dispatched; answers `{
//!   "supported": <dispatched>, "clicked": false }`. Other hosts, and Linux
//!   without a working `notify-send`, answer `{ "supported": false, "clicked":
//!   false }`.
//! - `Clear_Toast(Arguments)` / `Clear_Toasts()`: remove one / all recorded
//!   toast ids.
//! - `Create_Zip_File(Arguments)`: writes entries (inline `contents` or a
//!   `source` URI) into argument 0 (`zipPath`) as a deflated zip and answers `{
//!   "skippedFiles": [...] }`; `Cancel_Zip_File()` returns `null`.
//! - `Handle_Title_Double_Click(ApplicationHandle)`: toggles the `main`
//!   window's maximize state. `Set_Window_Ignore_Mouse_Events` forwards
//!   `ArgBool(Arguments, 0)` to the main window's cursor-event toggle.
//! - `Get_Media_Access_Status(Arguments)`: validates `Arguments[0]` as
//!   `microphone`, `camera` or `screen` (refuses anything else) and answers
//!   `"granted"` on non-macOS hosts (no per-app capture gate). On macOS it asks
//!   `AVCaptureDevice.authorizationStatusForMediaType` for camera and
//!   microphone through `osascript -l JavaScript` (JXA ObjC bridge), falling
//!   back to an `osascript -e` AppleScript ObjC-bridge call when JXA fails, and
//!   `CGPreflightScreenCaptureAccess` for screen, mapping `0/1/2/3` to
//!   `not-determined`/`restricted`/`denied`/`granted` and answering `unknown`
//!   when the script cannot run.
//! - `Get_App_Windows(Arguments)`: on Windows enumerates visible top-level
//!   application windows through `EnumWindows` (front-to-back z-order,
//!   excluding the host process) in `powershell` and answers `{ "kind":
//!   "windows", "windows": [{ "sourceId": "window:<hwnd>:0", "title": ...,
//!   "bounds": { "x", "y", "width", "height" }, "iconDataUrl":
//!   "data:image/png;base64,..." }] }`; `iconDataUrl` is omitted when the
//!   process path or icon cannot be read. A failed script, or any non-Windows
//!   host, answers `{ "kind": "systemPicker" }`.
//! - `Sync_System_Wide_Keybindings(Arguments)`: this host registers no global
//!   shortcuts, so every requested binding in `Arguments[0]` is reported in `{
//!   "failed": [<userSettingsLabel or accelerator>] }`; an empty list answers
//!   `{ "failed": [] }`.
//! - `Windows_Get_String_Reg_Key(Arguments)`: on Windows reads `Arguments[0]`
//!   (`HKEY_*` hive), `Arguments[1]` (subkey path) and `Arguments[2]` (value
//!   name) through `reg query` and answers the `REG_SZ`/`REG_EXPAND_SZ` string,
//!   or `null` when the key/value is missing or is not a string value; refuses
//!   an unknown hive, an empty path/name or a non-Windows host with `Err`.
//! - `Set_Window_Folder_Location(Arguments)` / `Set_Window_Assignment_Context(
//!   Arguments)`: record the location / non-empty assignment context per window
//!   in the process-local `Window_Folder_Locations` /
//!   `Window_Assignment_Contexts` maps, keyed by `options.targetWindowId`, a
//!   numeric `Arguments[0]` window id or `"main"`; a null location or an
//!   absent/empty context removes the entry.
//! - `Tracing(Command, Arguments)`: refuses `nativeHost:startTracing` with an
//!   explicit unsupported error (no content-tracing backend records a renderer
//!   trace) and acknowledges `nativeHost:stopTracing` (no session is in
//!   progress).
//! - `Profile_Renderer(Arguments)`: refuses with an explicit unsupported error
//!   (no V8 CPU-profiling backend is attached to the webview).
//! - `Read_Proxy_Config_With_Package()`: on macOS runs `scutil --proxy` and
//!   answers `{ environment: {}, autoDetect, wpadDhcp: {}, wpadDns: {},
//!   configuredPac: {}, pac: null, staticRules: [], platform: { http, https,
//!   socks, pac } }`; refuses a `scutil` failure and is unsupported on other
//!   hosts.
//! - `Resolve_Proxy_With_Package(Arguments)`: parses `scutil --proxy` and
//!   answers the Chromium-style proxy list for the URL in `Arguments[0]`: `[{
//!   kind: "PROXY", host: "host:port" }]` (HTTPS/HTTP/SOCKS by scheme and
//!   availability) or `[{ kind: "DIRECT" }]`; refuses a `scutil` failure and is
//!   unsupported on other hosts.
//! - `MUST` return `{ "supported": true, "clicked": false }` without invoking
//!   the platform notification helper when `title` is empty on macOS, Windows
//!   or Linux (mechanism: early return on `Title.is_empty()`).
//! - `MUST NOT` report a toast as clicked; every toast answer carries `clicked:
//!   false`.
//! - Refuses a missing `zipPath` when ... returns `Err("createZipFile requires
//!   a zipPath")` (mechanism: `ok_or_else`); file create and archive finish
//!   failures also return `Err`.
//! - Refuses an entry with an empty `path` when ... silently skipped and not
//!   listed in `skippedFiles` (mechanism: `continue`).
//! - Refuses an entry with a missing/unreadable source or an archive entry that
//!   cannot be written when ... listed in `skippedFiles` and the zip continues
//!   (mechanism: `match`/`continue`); `skipSource` is not consulted.
//!
//! ## Limits
//!
//! - Notifications are fire-and-forget: `osascript` output is ignored and
//!   `clicked` is always `false`.
//! - Zip creation is synchronous, so `Cancel_Zip_File` is a no-op.
//! - Windows toasts need an installed Start-menu shortcut carrying the
//!   `fiddee.editor.binary` AppUserModelID (the NSIS installer creates one);
//!   when PowerShell fails the call reports `supported: false`. Linux toasts
//!   need a working `notify-send` plus a notification daemon/DBus session; when
//!   the binary is missing or exits non-zero the call reports `supported:
//!   false` and records no toast id.
//! - macOS media status depends on the JXA ObjC bridge; a missing framework or
//!   a refused automation prompt yields `unknown`. Camera/microphone fall back
//!   to the AppleScript ObjC bridge (`use framework "AVFoundation"`) when JXA
//!   fails; screen has no AppleScript fallback because
//!   `CGPreflightScreenCaptureAccess` is a C function the bridge may not
//!   expose, so a JXA failure there stays `unknown`.
//! - Windows window enumeration follows `EnumWindows` z-order (front to back);
//!   the list can include multiple windows of one process and excludes
//!   minimized/hidden windows without a title. Bounds are `GetWindowRect`
//!   physical pixels (a minimized window can report off-screen coordinates).
//!   Icons are extracted best-effort through `System.Drawing` and are absent
//!   when the process path is unavailable, the process exited, or the icon
//!   cannot be decoded; icon extraction runs once per window and is not cached.
//! - System-wide keybindings are never registered: every requested binding is
//!   reported as failed rather than silently accepted.
//! - Folder locations and assignment contexts are process-local and are not
//!   persisted across an application restart.
//! - Proxy parsing covers the `scutil --proxy` keys (HTTP/HTTPS/SOCKS enable,
//!   host, port, PAC enable/URL, auto-discovery enable); environment proxy
//!   variables and WPAD discovery results are not reported.
//!
//! Cohesive mechanism: HostMisc groups the remaining nativeHost atoms and
//! their private toast state (`Live_Toasts`) and script/path helpers
//! (`AppleScript_Escape`, `Path_From_Value`), which share the toast registry
//! and zip/URI handling.

pub mod State;

pub mod Notification;

pub mod Platform;

pub mod Window;

pub mod Zip;

pub mod Media;

pub mod Proxy;

pub mod System;

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{
		State::Live_Toasts::Fn as Live_Toasts,
		State::Window_Folder_Locations::Fn as Window_Folder_Locations,
		State::Window_Assignment_Contexts::Fn as Window_Assignment_Contexts,
		State::Lock_Map::Fn as Lock_Map,
		Notification::Dispatch_Toast::Fn as Dispatch_Toast,
		Notification::Show_Toast::Fn as Show_Toast,
		Notification::Clear_Toast::Fn as Clear_Toast,
		Notification::Clear_Toasts::Fn as Clear_Toasts,
		Platform::Xml_Escape::Fn as Xml_Escape,
		Platform::Windows_Toast::Fn as Windows_Toast,
		Platform::Linux_Toast::Fn as Linux_Toast,
		Platform::AppleScript_Escape::Fn as AppleScript_Escape,
		Window::Window_Key::Fn as Window_Key,
		Window::Window_Payload::Fn as Window_Payload,
		Window::Handle_Title_Double_Click::Fn as Handle_Title_Double_Click,
		Window::Set_Window_Ignore_Mouse_Events::Fn as Set_Window_Ignore_Mouse_Events,
		Window::Set_Window_Folder_Location::Fn as Set_Window_Folder_Location,
		Window::Set_Window_Assignment_Context::Fn as Set_Window_Assignment_Context,
		Zip::Path_From_Value::Fn as Path_From_Value,
		Zip::Create_Zip_File::Fn as Create_Zip_File,
		Zip::Cancel_Zip_File::Fn as Cancel_Zip_File,
		Media::Run_Osascript_Jxa::Fn as Run_Osascript_Jxa,
		Media::Run_Osascript_AppleScript::Fn as Run_Osascript_AppleScript,
		Media::Mac_Media_Access_Status::Fn as Mac_Media_Access_Status,
		Media::Get_Media_Access_Status::Fn as Get_Media_Access_Status,
		Media::Windows_App_Windows::Fn as Windows_App_Windows,
		Media::Get_App_Windows::Fn as Get_App_Windows,
		Proxy::Read_Proxy_Config_With_Package::Fn as Read_Proxy_Config_With_Package,
		Proxy::Scutil_Proxy_Output::Fn as Scutil_Proxy_Output,
		Proxy::Scutil_Proxy_Fields::Fn as Scutil_Proxy_Fields,
		Proxy::Proxy_Entries::Fn as Proxy_Entries,
		Proxy::Resolve_Proxy_With_Package::Fn as Resolve_Proxy_With_Package,
		Proxy::Reg_Query_Value::Fn as Reg_Query_Value,
		Proxy::Windows_Get_String_Reg_Key::Fn as Windows_Get_String_Reg_Key,
		System::Sync_System_Wide_Keybindings::Fn as Sync_System_Wide_Keybindings,
		System::Tracing::Fn as Tracing,
		System::Profile_Renderer::Fn as Profile_Renderer,
	};

	#[test]
	fn Proxy_Fields_And_Entries_Resolve() {
		let Fields = Scutil_Proxy_Fields(
			"\
<dictionary> {
  HTTPEnable : 1
  HTTPPort : 8080
  HTTPProxy : 10.0.0.1
  HTTPSEnable : 1
  HTTPSPort : 8443
  HTTPSProxy : proxy.local
  ProxyAutoConfigEnable : 0
  ProxyAutoDiscoveryEnable : 1
  SOCKSEnable : 0
}",
		);

		assert_eq!(
			Fields.get("HTTPProxy").map(String::as_str),
			Some("10.0.0.1")
		);

		assert_eq!(
			Proxy_Entries(&Fields, "https://example.com"),
			vec![json!({ "host": "proxy.local:8443", "kind": "PROXY" })]
		);

		assert_eq!(
			Proxy_Entries(&Fields, "http://example.com"),
			vec![json!({ "host": "10.0.0.1:8080", "kind": "PROXY" })]
		);

		assert_eq!(
			Proxy_Entries(
				&Scutil_Proxy_Fields("HTTPEnable : 0\n"),
				"https://example.com"
			),
			vec![json!({ "kind": "DIRECT" })]
		);
	}
}
