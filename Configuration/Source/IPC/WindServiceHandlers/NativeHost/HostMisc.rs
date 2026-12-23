//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::HostMisc: remaining nativeHost atoms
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

use std::{
	collections::BTreeMap,
	io::Write,
	path::PathBuf,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
	ArgBool,
	ArgString,
};

/// Live toast ids recorded by `Show_Toast` and cleared by `Clear_Toast` or
/// `Clear_Toasts`.
fn Live_Toasts() -> &'static Mutex<Vec<String>> {
	static Live:OnceLock<Mutex<Vec<String>>> = OnceLock::new();

	Live.get_or_init(|| Mutex::new(Vec::new()))
}

/// Folder locations reported by `Set_Window_Folder_Location`, keyed by window.
fn Window_Folder_Locations() -> &'static Mutex<BTreeMap<String, Value>> {
	static Locations:OnceLock<Mutex<BTreeMap<String, Value>>> = OnceLock::new();

	Locations.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Telemetry assignment contexts reported by `Set_Window_Assignment_Context`,
/// keyed by window.
fn Window_Assignment_Contexts() -> &'static Mutex<BTreeMap<String, Value>> {
	static Contexts:OnceLock<Mutex<BTreeMap<String, Value>>> = OnceLock::new();

	Contexts.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// The window key of a per-window setter call: `options.targetWindowId` (the
/// last object argument that carries one), a numeric `Arguments[0]` window id,
/// or `"main"`.
fn Window_Key(Arguments:&[Value]) -> String {
	let mut Key:Option<String> = None;

	for Each in Arguments {
		if let Some(Options) = Each.as_object() {
			if let Some(ID) = Options.get("targetWindowId") {
				match ID {
					Value::Number(Number) => {
						Key = Some(format!("window-{Number}"));
					},

					Value::String(Text) if !Text.is_empty() => {
						Key = Some(Text.clone());
					},

					_ => {},
				}
			}
		}
	}

	if let Some(Key) = Key {
		return Key;
	}

	if let Some(Value::Number(Number)) = Arguments.first() {
		return format!("window-{Number}");
	}

	String::from("main")
}

/// The payload of a per-window setter call: `Arguments[1]` when `Arguments[0]`
/// is a numeric window id, otherwise `Arguments[0]`.
fn Window_Payload(Arguments:&[Value]) -> Value {
	match Arguments.first() {
		Some(Value::Number(_)) => {
			Arguments.get(1).cloned().unwrap_or(Value::Null)
		},

		Some(First) => First.clone(),

		None => Value::Null,
	}
}

/// Locks one process-local map, recovering from a poisoned lock.
fn Lock_Map<T>(Map:&'static Mutex<T>) -> std::sync::MutexGuard<'static, T> {
	match Map.lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	}
}

/// Escapes text for an XML text node.
#[cfg(windows)]
fn Xml_Escape(Text:&str) -> String {
	Text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('"', "&quot;")
		.replace('\'', "&apos;")
}

/// Shows a Windows toast for `Title`/`Body` through the WinRT notification API
/// and answers whether the PowerShell script exited successfully.
#[cfg(windows)]
fn Windows_Toast(Title:&str, Body:&str) -> bool {
	use base64::{Engine as _, engine::general_purpose::STANDARD};

	let Xml = format!(
		"<toast><visual><binding template=\"ToastText02\"><text id=\"1\">{}</text><text id=\"2\">{}</text></binding></visual></toast>",
		Xml_Escape(Title),
		Xml_Escape(Body)
	);

	let Script = format!(
		"$ErrorActionPreference='Stop'; [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType=WindowsRuntime] > $null; [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType=WindowsRuntime] > $null; $XmlText = @'\n{Xml}\n'@\n$Xml = New-Object Windows.Data.Xml.Dom.XmlDocument; $Xml.LoadXml($XmlText); $Toast = [Windows.UI.Notifications.ToastNotification]::new($Xml); [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('fiddee.editor.binary').Show($Toast)"
	);

	// `-EncodedCommand` takes UTF-16LE base64, so neither the title nor the
	// XML ever passes through a shell command line.
	let Encoded = STANDARD.encode(
		Script
			.encode_utf16()
			.flat_map(|Unit| Unit.to_le_bytes())
			.collect::<Vec<u8>>(),
	);

	std::process::Command::new("powershell")
		.args(["-NoProfile", "-NonInteractive", "-EncodedCommand", &Encoded])
		.output()
		.is_ok_and(|Output| Output.status.success())
}

/// Shows a Linux desktop notification through libnotify's `notify-send` and
/// answers whether the helper exited successfully.
#[cfg(target_os = "linux")]
fn Linux_Toast(Title:&str, Body:&str) -> bool {
	let mut Command = std::process::Command::new("notify-send");

	Command.args(["--app-name", "Land", "--", Title]);

	if !Body.is_empty() {
		Command.arg(Body);
	}

	Command.output().is_ok_and(|Output| Output.status.success())
}

/// Whether `Title`/`Body` were handed to a native notification mechanism.
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
fn Dispatch_Toast(Title:&str, Body:&str) -> bool {
	#[cfg(target_os = "macos")]
	{
		let Script = match Body.is_empty() {
			true => {
				format!(
					"display notification \"\" with title \"{}\"",
					AppleScript_Escape(Title)
				)
			},

			false => {
				format!(
					"display notification \"{}\" with title \"{}\"",
					AppleScript_Escape(Body),
					AppleScript_Escape(Title)
				)
			},
		};

		std::process::Command::new("osascript")
			.args(["-e", &Script])
			.output()
			.is_ok()
	}

	#[cfg(windows)]
	{
		Windows_Toast(Title, Body)
	}

	#[cfg(target_os = "linux")]
	{
		Linux_Toast(Title, Body)
	}
}

/// Escape a string for an AppleScript double-quoted literal.
#[cfg(target_os = "macos")]
fn AppleScript_Escape(Text:&str) -> String {
	Text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `nativeHost:showToast(options)`: on macOS, Windows and Linux dispatches a
/// native notification and tracks the toast id; elsewhere reports unsupported.
pub async fn Show_Toast(Arguments:&[Value]) -> Result<Value, String> {
	let Options = Arguments.first().cloned().unwrap_or(Value::Null);

	let ID =
		Options.get("id").and_then(Value::as_str).unwrap_or("").to_string();

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let Body =
		Options.get("body").and_then(Value::as_str).unwrap_or("").to_string();

	// macOS, Windows and Linux: an empty title is acknowledged without invoking
	// the notification helper, so no banner is shown for an empty toast.
	#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
	{
		if Title.is_empty() {
			return Ok(json!({ "clicked": false, "supported": true }));
		}

		let Supported = Dispatch_Toast(&Title, &Body);

		if Supported && !ID.is_empty() {
			let mut Guard = Lock_Map(Live_Toasts());

			if !Guard.iter().any(|Known| Known == &ID) {
				Guard.push(ID);
			}
		}

		Ok(json!({ "clicked": false, "supported": Supported }))
	}

	#[cfg(all(
		not(target_os = "macos"),
		not(windows),
		not(target_os = "linux")
	))]
	{
		let _ = (ID, Title, Body);

		Ok(json!({ "clicked": false, "supported": false }))
	}
}

/// `nativeHost:clearToast(id)`: forgets one live toast id.
pub fn Clear_Toast(Arguments:&[Value]) -> Result<Value, String> {
	let ID = ArgString(Arguments, 0);

	let mut Guard = match Live_Toasts().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.retain(|Known| Known != &ID);

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:clearToasts`: forgets every live toast id.
pub fn Clear_Toasts() -> Result<Value, String> {
	let mut Guard = match Live_Toasts().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clear();

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// The filesystem path from a URI argument: a string (parsed as a `file://`
/// URL when it has that scheme, otherwise taken as a path) or an object with
/// a string `path`.
fn Path_From_Value(Value:&Value) -> Option<PathBuf> {
	let Raw = match Value {
		Value::String(Text) => Text.clone(),

		Other => Other.get("path")?.as_str()?.to_string(),
	};

	match url::Url::parse(&Raw) {
		Ok(Parsed) if Parsed.scheme() == "file" => {
			Parsed
				.to_file_path()
				.ok()
				.or_else(|| Some(PathBuf::from(Parsed.path())))
		},

		_ => {
			// A VS Code URI object carries its `path` in URI form; on Windows
			// that is `/C:/...`, which is not a filesystem path.
			#[cfg(windows)]
			{
				let Text = Raw.as_str();

				if Text.len() >= 3
					&& Text.starts_with('/')
					&& Text.as_bytes()[1].is_ascii_alphabetic()
					&& Text.as_bytes()[2] == b':'
				{
					return Some(PathBuf::from(&Text[1..]));
				}
			}

			Some(PathBuf::from(Raw))
		},
	}
}

/// `nativeHost:createZipFile(zipPath, files, options?)`: writes each entry
/// (inline `contents` or a `source` URI) into `zipPath` and answers
/// `{ skippedFiles }` for entries with a missing/unreadable source or a
/// refused/failed archive write; entries with an empty path are dropped
/// silently.
///
/// # Errors
///
/// Returns `Err` when argument 0 is not a usable path, when the target file
/// cannot be created, or when finishing the archive fails.
pub fn Create_Zip_File(Arguments:&[Value]) -> Result<Value, String> {
	let Target = Arguments
		.first()
		.and_then(Path_From_Value)
		.ok_or_else(|| String::from("createZipFile requires a zipPath"))?;

	if let Some(Parent) = Target.parent() {
		let _ = std::fs::create_dir_all(Parent);
	}

	let mut Writer = zip::ZipWriter::new(
		std::fs::File::create(&Target).map_err(|Error| {
			format!(
				"createZipFile: creating {} failed: {Error}",
				Target.display()
			)
		})?,
	);

	let Options = zip::write::SimpleFileOptions::default()
		.compression_method(zip::CompressionMethod::Deflated);

	let mut Skipped:Vec<Value> = Vec::new();

	for Entry in {
		let Eliminated:Vec<Value> = Arguments
			.get(1)
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		Eliminated
	} {
		let Path =
			Entry.get("path").and_then(Value::as_str).unwrap_or("").to_string();

		if Path.is_empty() {
			continue;
		}

		let Bytes:Vec<u8> = match Entry.get("contents") {
			Some(Value::String(Text)) => Text.as_bytes().to_vec(),

			_ => {
				let Source = match Entry.get("source").and_then(Path_From_Value)
				{
					Some(Source) => Source,

					None => {
						Skipped.push(
							json!({ "error": "no source", "path": Path }),
						);

						continue;
					},
				};

				match std::fs::read(&Source) {
					Ok(Bytes) => Bytes,

					Err(Error) => {
						Skipped.push(
							json!({ "error": Error.to_string(), "path": Path }),
						);

						continue;
					},
				}
			},
		};

		if Writer.start_file(&Path, Options).is_err() {
			Skipped.push(
				json!({ "error": "archive entry refused", "path": Path }),
			);

			continue;
		}

		if Writer.write_all(&Bytes).is_err() {
			Skipped
				.push(json!({ "error": "archive write failed", "path": Path }));
		}
	}

	Writer.finish().map_err(|Error| {
		format!("createZipFile: finishing archive failed: {Error}")
	})?;

	Ok(json!({ "skippedFiles": Skipped }))
}

/// `nativeHost:cancelZipFile(operationId)`: zips are written synchronously,
/// so there is nothing in flight to cancel.
pub fn Cancel_Zip_File() -> Result<Value, String> {
	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:handleTitleDoubleClick`: toggles the main window's maximise
/// state, matching the platform title-bar double-click.
pub fn Handle_Title_Double_Click(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {
	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		match Window.is_maximized() {
			Ok(true) => {
				let _ = Window.unmaximize();
			},

			_ => {
				let _ = Window.maximize();
			},
		}
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:setWindowIgnoreMouseEvents(ignore)`: forwards to Tauri's
/// cursor-event toggle on the main window.
pub fn Set_Window_Ignore_Mouse_Events(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {
	let Ignore = ArgBool(Arguments, 0);

	if let Some(Window) = ApplicationHandle.get_webview_window("main") {
		let _ = Window.set_ignore_cursor_events(Ignore);
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// Runs a JXA script through `osascript -l JavaScript` and returns its trimmed
/// stdout, or `None` when `osascript` fails.
#[cfg(target_os = "macos")]
fn Run_Osascript_Jxa(Script:&str) -> Option<String> {
	let Output = std::process::Command::new("osascript")
		.args(["-l", "JavaScript", "-e", Script])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	Some(String::from_utf8_lossy(&Output.stdout).trim().to_string())
}

/// Runs an AppleScript through `osascript -e` and returns its trimmed stdout,
/// or `None` when `osascript` fails. Used as the ObjC-bridge fallback when a
/// JXA script cannot run.
#[cfg(target_os = "macos")]
fn Run_Osascript_AppleScript(Script:&str) -> Option<String> {
	let Output = std::process::Command::new("osascript")
		.args(["-e", Script])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	Some(String::from_utf8_lossy(&Output.stdout).trim().to_string())
}

/// The macOS media-access status: `AVCaptureDevice` for camera/microphone and
/// `CGPreflightScreenCaptureAccess` for screen, through JXA; `unknown` when
/// the bridge cannot answer.
#[cfg(target_os = "macos")]
fn Mac_Media_Access_Status(MediaType:&str) -> &'static str {
	if MediaType == "screen" {
		let Script = "ObjC.import('CoreGraphics'); $.CGPreflightScreenCaptureAccess() ? 'granted' : 'not-determined'";

		return match Run_Osascript_Jxa(Script).as_deref() {
			Some("granted") => "granted",

			Some(_) => "not-determined",

			None => "unknown",
		};
	}

	let Constant = match MediaType {
		"microphone" => "$.AVMediaTypeAudio",

		"camera" => "$.AVMediaTypeVideo",

		_ => return "unknown",
	};

	let Script = format!(
		"ObjC.import('AVFoundation'); String($.AVCaptureDevice.authorizationStatusForMediaType({Constant}))"
	);

	// JXA is the primary bridge. When it cannot run (automation refused,
	// framework import failed, no JavaScript support), try the same query
	// through the AppleScript ObjC bridge. A missing framework still yields
	// `unknown` rather than a guessed status.
	let Raw = Run_Osascript_Jxa(&Script).or_else(|| {
		let Fallback = format!(
			"use framework \"AVFoundation\"\nreturn (current application's \
			 AVCaptureDevice's authorizationStatusForMediaType:(current \
			 application's {Constant})) as integer"
		);

		Run_Osascript_AppleScript(&Fallback)
	});

	match Raw.as_deref() {
		Some("0") => "not-determined",

		Some("1") => "restricted",

		Some("2") => "denied",

		Some("3") => "granted",

		_ => "unknown",
	}
}

/// `nativeHost:getMediaAccessStatus(mediaType)`: validates the media type and
/// reports the platform's capture permission status.
///
/// # Errors
///
/// Returns `Err` when `Arguments[0]` is not `microphone`, `camera` or
/// `screen`.
pub fn Get_Media_Access_Status(Arguments:&[Value]) -> Result<Value, String> {
	let MediaType =
		Arguments.first().and_then(Value::as_str).unwrap_or("").to_lowercase();

	match MediaType.as_str() {
		"microphone" | "camera" | "screen" => {},

		_ => {
			return Err(format!(
				"nativeHost:getMediaAccessStatus: unknown media type '{MediaType}' (expected microphone, camera or screen)"
			));
		},
	}

	#[cfg(target_os = "macos")]
	{
		Ok(json!(Mac_Media_Access_Status(&MediaType)))
	}

	#[cfg(not(target_os = "macos"))]
	{
		// Windows and Linux have no per-app screen/microphone capture gate; the
		// OS handles capture without an application-level permission.
		let _ = MediaType;

		Ok(json!("granted"))
	}
}

/// Enumerates visible top-level application windows on Windows through
/// PowerShell; `None` when the script fails.
#[cfg(windows)]
fn Windows_App_Windows() -> Option<Vec<Value>> {
	let OwnPID = std::process::id();

	// The script returns one row per visible titled top-level window in
	// `EnumWindows` order. Each row is
	// `hwnd\x1fpid\x1fleft\x1ftop\x1fwidth\x1fheight\x1ftitle` and is turned
	// into the `INativeAppWindow` JSON shape in PowerShell so the title and
	// icon never pass through a shell command line.
	let Script = r##"$ErrorActionPreference='Stop'
try { [Console]::OutputEncoding = [System.Text.Encoding]::UTF8 } catch { }
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class LandAppWindows {
	public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
	[DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr lParam);
	[DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr hWnd);
	[DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr hWnd, StringBuilder sb, int max);
	[DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowTextLength(IntPtr hWnd);
	[DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
	[DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
	[StructLayout(LayoutKind.Sequential)] struct RECT { public int Left, Top, Right, Bottom; }
	public static string List(int ownPid) {
		var Out = new StringBuilder();
		EnumWindows((h, l) => {
			if (!IsWindowVisible(h)) return true;
			int Len = GetWindowTextLength(h);
			if (Len <= 0) return true;
			uint Pid; GetWindowThreadProcessId(h, out Pid);
			if (Pid == (uint)ownPid) return true;
			var Title = new StringBuilder(Len + 1);
			GetWindowText(h, Title, Title.Capacity);
			if (Title.Length == 0) return true;
			RECT R; GetWindowRect(h, out R);
			Out.Append(h.ToInt64()).Append('\u001f').Append(Pid).Append('\u001f')
				.Append(R.Left).Append('\u001f').Append(R.Top).Append('\u001f')
				.Append(R.Right - R.Left).Append('\u001f').Append(R.Bottom - R.Top).Append('\u001f')
				.Append(Title.ToString().Replace('\u001f', ' ').Replace('\r', ' ').Replace('\n', ' ')).Append('\n');
			return true;
		}, IntPtr.Zero);
		return Out.ToString();
	}
}
'@
$Rows = @()
foreach ($Line in ([LandAppWindows]::List(__OWN__) -split "`n")) {
	if ([string]::IsNullOrWhiteSpace($Line)) { continue }
	$Parts = $Line -split ([char]31)
	if ($Parts.Length -lt 7) { continue }
	$ProcId = [int]$Parts[1]
	$Icon = $null
	try {
		$Proc = Get-Process -Id $ProcId -ErrorAction Stop
		if ($Proc.Path) {
			$Ico = [System.Drawing.Icon]::ExtractAssociatedIcon($Proc.Path)
			if ($Ico) {
				$Bmp = $Ico.ToBitmap()
				$Stream = New-Object System.IO.MemoryStream
				$Bmp.Save($Stream, [System.Drawing.Imaging.ImageFormat]::Png)
				$Icon = 'data:image/png;base64,' + [Convert]::ToBase64String($Stream.ToArray())
				$Stream.Dispose(); $Bmp.Dispose(); $Ico.Dispose()
			}
		}
	} catch { }
	$Row = [ordered]@{
		sourceId = 'window:' + $Parts[0] + ':0'
		title = $Parts[6]
		bounds = [ordered]@{ x = [int]$Parts[2]; y = [int]$Parts[3]; width = [int]$Parts[4]; height = [int]$Parts[5] }
	}
	if ($Icon) { $Row.iconDataUrl = $Icon }
	$Rows += [pscustomobject]$Row
}
ConvertTo-Json -InputObject @($Rows) -Compress -Depth 5"##
	.replace("__OWN__", &OwnPID.to_string());

	let Output = std::process::Command::new("powershell")
		.args(["-NoProfile", "-NonInteractive", "-Command", &Script])
		.output()
		.ok()?;

	if !Output.status.success() {
		return None;
	}

	let Text = String::from_utf8_lossy(&Output.stdout).trim().to_string();

	if Text.is_empty() {
		return Some(Vec::new());
	}

	let Parsed:Value = serde_json::from_str(&Text).ok()?;

	let Rows = match Parsed {
		Value::Array(Rows) => Rows,

		Value::Object(_) => vec![Parsed],

		_ => return None,
	};

	let mut Windows:Vec<Value> = Vec::new();

	for Row in Rows {
		let SourceId = Row
			.get("sourceId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if SourceId.is_empty() {
			continue;
		}

		let mut Entry = json!({
			"sourceId": SourceId,
			"title": Row.get("title").and_then(Value::as_str).unwrap_or(""),
		});

		if let Some(Bounds) = Row.get("bounds").filter(|Each| Each.is_object())
		{
			Entry["bounds"] = Bounds.clone();
		}

		if let Some(Icon) = Row.get("iconDataUrl").and_then(Value::as_str) {
			if !Icon.is_empty() {
				Entry["iconDataUrl"] = json!(Icon);
			}
		}

		Windows.push(Entry);
	}

	Some(Windows)
}

/// `nativeHost:getAppWindows`: on Windows lists other applications' visible
/// main windows; elsewhere the platform picker is the supported shape.
pub fn Get_App_Windows(Arguments:&[Value]) -> Result<Value, String> {
	let _ = Arguments;

	#[cfg(windows)]
	{
		if let Some(Windows) = Windows_App_Windows() {
			return Ok(json!({ "kind": "windows", "windows": Windows }));
		}
	}

	Ok(json!({ "kind": "systemPicker" }))
}

/// `nativeHost:syncSystemWideKeybindings(keybindings)`: this host registers no
/// global shortcuts, so every requested binding is reported as failed.
pub fn Sync_System_Wide_Keybindings(
	Arguments:&[Value],
) -> Result<Value, String> {
	let Requested:Vec<Value> = Arguments
		.first()
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Failed:Vec<Value> = Vec::new();

	for Each in Requested {
		let Label = Each
			.get("userSettingsLabel")
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.or_else(|| Each.get("accelerator").and_then(Value::as_str))
			.unwrap_or("");

		if !Label.is_empty() {
			Failed.push(Value::String(Label.to_string()));
		}
	}

	Ok(json!({ "failed": Failed }))
}

/// `nativeHost:readProxyConfigWithPackage`: reads the macOS system proxy
/// configuration through `scutil --proxy` and answers the
/// `@vscode/os-proxy-resolver` config shape.
///
/// # Errors
///
/// Returns `Err` when `scutil` fails or this host is not macOS.
pub fn Read_Proxy_Config_With_Package() -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		let Output = Scutil_Proxy_Output()?;

		let Fields = Scutil_Proxy_Fields(&Output);

		let Flag = |Key:&str| Fields.get(Key).is_some_and(|Each| Each == "1");

		let Endpoint = |Host_Key:&str, Port_Key:&str, Enable_Key:&str| {
			match Flag(Enable_Key) {
				true => {
					json!({
						"enabled": true,
						"host": Fields.get(Host_Key).cloned().unwrap_or_default(),
						"port": Fields.get(Port_Key).and_then(|Each| Each.parse::<u16>().ok()).unwrap_or(0),
					})
				},

				false => json!({ "enabled": false }),
			}
		};

		Ok(json!({
			"autoDetect": Flag("ProxyAutoDiscoveryEnable"),
			"configuredPac": { "enabled": Flag("ProxyAutoConfigEnable") },
			"environment": {},
			"pac": match Flag("ProxyAutoConfigEnable") {
				true => json!({ "content": null, "url": Fields.get("ProxyAutoConfigURLString").cloned().unwrap_or_default() }),
				false => Value::Null,
			},
			"platform": {
				"http": Endpoint("HTTPProxy", "HTTPPort", "HTTPEnable"),
				"https": Endpoint("HTTPSProxy", "HTTPSPort", "HTTPSEnable"),
				"pac": { "enabled": Flag("ProxyAutoConfigEnable") },
				"socks": Endpoint("SOCKSProxy", "SOCKSPort", "SOCKSEnable"),
			},
			"staticRules": [],
			"wpadDhcp": {},
			"wpadDns": {},
		}))
	}

	#[cfg(not(target_os = "macos"))]
	{
		Err(String::from(
			"nativeHost:readProxyConfigWithPackage is only supported on macOS",
		))
	}
}

/// Runs `scutil --proxy` and returns its stdout.
#[cfg(target_os = "macos")]
fn Scutil_Proxy_Output() -> Result<String, String> {
	let Output = std::process::Command::new("scutil")
		.arg("--proxy")
		.output()
		.map_err(|Error| {
		format!("nativeHost: running scutil --proxy failed: {Error}")
	})?;

	if !Output.status.success() {
		return Err(format!(
			"nativeHost: scutil --proxy exited with {}",
			Output.status
		));
	}

	Ok(String::from_utf8_lossy(&Output.stdout).into_owned())
}

/// Parses `scutil --proxy` output into `Key -> Value` rows
/// (`HTTPEnable : 1` -> `("HTTPEnable", "1")`).
fn Scutil_Proxy_Fields(
	Text:&str,
) -> std::collections::BTreeMap<String, String> {
	let mut Fields = std::collections::BTreeMap::new();

	for Line in Text.lines() {
		let Some((Key, Value_)) = Line.split_once(':') else {
			continue;
		};

		let Key = Key.trim().to_string();

		let Value_ = Value_.trim().to_string();

		if !Key.is_empty() {
			Fields.insert(Key, Value_);
		}
	}

	Fields
}

/// The Chromium-style proxy list for `Url` from parsed `scutil --proxy`
/// fields: `[{ kind: "PROXY", host: "host:port" }]` or `[{ kind: "DIRECT" }]`.
fn Proxy_Entries(
	Fields:&std::collections::BTreeMap<String, String>,

	Url:&str,
) -> Vec<Value> {
	let Flag = |Key:&str| Fields.get(Key).is_some_and(|Each| Each == "1");

	let Entry = |Host_Key:&str, Port_Key:&str| {
		let Host = Fields.get(Host_Key).cloned().unwrap_or_default();

		if Host.is_empty() {
			return None;
		}

		let Port = Fields.get(Port_Key).cloned().unwrap_or_default();

		Some(json!({
			"host": match Port.is_empty() { true => Host, false => format!("{Host}:{Port}") },
			"kind": "PROXY",
		}))
	};

	let HTTPS =
		Flag("HTTPSEnable").then(|| Entry("HTTPSProxy", "HTTPSPort")).flatten();

	let HTTP =
		Flag("HTTPEnable").then(|| Entry("HTTPProxy", "HTTPPort")).flatten();

	let Socks =
		Flag("SOCKSEnable").then(|| Entry("SOCKSProxy", "SOCKSPort")).flatten();

	match match Url.starts_with("https://") {
		true => HTTPS.or(HTTP).or(Socks),

		false => HTTP.or(Socks).or(HTTPS),
	} {
		Some(Entry_) => vec![Entry_],

		None => vec![json!({ "kind": "DIRECT" })],
	}
}

/// `nativeHost:resolveProxyWithPackage(url)`: resolves the macOS system proxy
/// list for `Arguments[0]` through `scutil --proxy`.
///
/// # Errors
///
/// Returns `Err` when `scutil` fails or this host is not macOS.
pub fn Resolve_Proxy_With_Package(Arguments:&[Value]) -> Result<Value, String> {
	#[cfg(target_os = "macos")]
	{
		Ok(json!(Proxy_Entries(
			&Scutil_Proxy_Fields(&Scutil_Proxy_Output()?),
			&Arguments
				.first()
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		)))
	}

	#[cfg(not(target_os = "macos"))]
	{
		let _ = Arguments;

		Err(String::from(
			"nativeHost:resolveProxyWithPackage is only supported on macOS",
		))
	}
}

/// The string value `Name` of a `reg query` output, when its type is
/// `REG_SZ` or `REG_EXPAND_SZ`.
#[cfg(windows)]
fn Reg_Query_Value(Text:&str, Name:&str) -> Option<String> {
	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Some((Left, Right)) = Trimmed.split_once("REG_") else {
			continue;
		};

		let ValueName = Left.trim_end();

		if !ValueName.eq_ignore_ascii_case(Name) {
			continue;
		}

		let TypeEnd = Right.find(char::is_whitespace).unwrap_or(Right.len());

		let Kind = &Right[..TypeEnd];

		if !matches!(Kind, "SZ" | "EXPAND_SZ") {
			return None;
		}

		return Some(Right[TypeEnd..].trim_start().to_string());
	}

	None
}

/// `nativeHost:windowsGetStringRegKey(hive, path, name)`: reads a string
/// registry value through `reg query` on Windows; answers `null` for a missing
/// key/value or a non-string value.
///
/// # Errors
///
/// Returns `Err` on a non-Windows host, an unknown hive, or an empty path or
/// value name.
pub fn Windows_Get_String_Reg_Key(Arguments:&[Value]) -> Result<Value, String> {
	#[cfg(windows)]
	{
		let Hive = Arguments.first().and_then(Value::as_str).unwrap_or("");

		let Path = Arguments.get(1).and_then(Value::as_str).unwrap_or("");

		let Name = Arguments.get(2).and_then(Value::as_str).unwrap_or("");

		let Root = match Hive {
			"HKEY_CURRENT_USER" => "HKCU",

			"HKEY_LOCAL_MACHINE" => "HKLM",

			"HKEY_CLASSES_ROOT" => "HKCR",

			"HKEY_USERS" => "HKU",

			"HKEY_CURRENT_CONFIG" => "HKCC",

			_ => {
				return Err(format!(
					"nativeHost:windowsGetStringRegKey: unknown registry hive '{Hive}'"
				));
			},
		};

		if Path.is_empty() || Name.is_empty() {
			return Err(String::from(
				"nativeHost:windowsGetStringRegKey requires a registry path and value name",
			));
		}

		let Target = format!("{Root}\\{Path}");

		let Output = std::process::Command::new("reg")
			.args(["query", &Target, "/v", Name])
			.output()
			.map_err(|Error| {
				format!(
					"nativeHost:windowsGetStringRegKey: running reg query failed: {Error}"
				)
			})?;

		if !Output.status.success() {
			// `reg query` exits non-zero when the key or value does not exist;
			// the workbench treats that as an absent value.
			return Ok(Value::Null);
		}

		let Text = String::from_utf8_lossy(&Output.stdout);

		Ok(match Reg_Query_Value(&Text, Name) {
			Some(Value_) => Value::String(Value_),

			None => Value::Null,
		})
	}

	#[cfg(not(windows))]
	{
		let _ = Arguments;

		Err(String::from(
			"nativeHost:windowsGetStringRegKey is only supported on Windows",
		))
	}
}

/// `nativeHost:setWindowFolderLocation(location, options?)`: records the
/// window's folder location in the process-local map; a null location clears
/// it.
pub fn Set_Window_Folder_Location(Arguments:&[Value]) -> Result<Value, String> {
	let Key = Window_Key(Arguments);

	let Payload = Window_Payload(Arguments);

	let mut Guard = Lock_Map(Window_Folder_Locations());

	if Payload.is_null() {
		Guard.remove(&Key);
	} else {
		Guard.insert(Key, Payload);
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:setWindowAssignmentContext(context, options?)`: records the
/// window's telemetry assignment context in the process-local map; an absent
/// or empty context clears it.
pub fn Set_Window_Assignment_Context(
	Arguments:&[Value],
) -> Result<Value, String> {
	let Key = Window_Key(Arguments);

	let Payload = Window_Payload(Arguments);

	let mut Guard = Lock_Map(Window_Assignment_Contexts());

	match Payload.as_str() {
		Some(Text) if !Text.is_empty() => {
			Guard.insert(Key, Value::String(Text.to_string()));
		},

		_ => {
			Guard.remove(&Key);
		},
	}

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:startTracing(categories, options?)` / `stopTracing`: no
/// content-tracing backend records a renderer trace, so a start is refused
/// explicitly and a stop with no session is acknowledged.
pub fn Tracing(Command:&str, Arguments:&[Value]) -> Result<Value, String> {
	match Command {
		"nativeHost:startTracing" => {
			let Categories =
				Arguments.first().and_then(Value::as_str).unwrap_or("");

			Err(format!(
				"nativeHost:startTracing is not supported by this host: no content-tracing backend records renderer traces (categories='{Categories}')"
			))
		},

		"nativeHost:stopTracing" => {
			Store::Discard::Ack(Store::Discard::Reason::New(
				"NativeHost:HostMisc",
			))
		},

		_ => Err(format!("nativeHost: unknown tracing command '{Command}'")),
	}
}

/// `nativeHost:profileRenderer(session, duration)`: no V8 CPU-profiling
/// backend is attached to the webview, so the request is refused explicitly.
pub fn Profile_Renderer(Arguments:&[Value]) -> Result<Value, String> {
	let Session = Arguments.first().and_then(Value::as_str).unwrap_or("");

	let Duration = Arguments.get(1).and_then(Value::as_u64).unwrap_or(0);

	Err(format!(
		"nativeHost:profileRenderer is not supported by this host: no V8 CPU-profiling backend is attached to the webview (session='{Session}', duration={Duration})"
	))
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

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
