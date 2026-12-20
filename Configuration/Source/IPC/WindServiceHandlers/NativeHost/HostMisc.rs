//! # Mountain::IPC::WindServiceHandlers::NativeHost::HostMisc: remaining nativeHost atoms
//!
//! ## Contract
//!
//! - `Show_Toast(Arguments) -> Result<Value, String>`: on macOS runs `osascript
//!   display notification` from the `title`/`body` options and records a
//!   non-empty `id` in `Live_Toasts`; answers `{ "supported": true, "clicked":
//!   false }`. Other hosts answer `{ "supported": false, "clicked": false }`.
//! - `Clear_Toast(Arguments)` / `Clear_Toasts()`: remove one / all recorded
//!   toast ids.
//! - `Create_Zip_File(Arguments)`: writes entries (inline `contents` or a
//!   `source` URI) into argument 0 (`zipPath`) as a deflated zip and answers `{
//!   "skippedFiles": [...] }`; `Cancel_Zip_File()` returns `null`.
//! - `Handle_Title_Double_Click(ApplicationHandle)`: toggles the `main`
//!   window's maximize state. `Set_Window_Ignore_Mouse_Events` forwards
//!   `ArgBool(Arguments, 0)` to the main window's cursor-event toggle.
//! - `Get_Media_Access_Status`, `Get_App_Windows`,
//!   `Sync_System_Wide_Keybindings`, `Read_Proxy_Config_With_Package`,
//!   `Resolve_Proxy_With_Package`, `Windows_Get_String_Reg_Key`,
//!   `Set_Window_Folder_Location`, `Set_Window_Assignment_Context`, `Tracing`,
//!   `Profile_Renderer`: fixed stub answers (`"unknown"`, `{ "kind":
//!   "systemPicker" }`, `{ "failed": [] }`, `[]`, and `null` for the remaining
//!   calls).
//! - `MUST` return `{ "supported": true, "clicked": false }` without running
//!   `osascript` when `title` is empty on macOS (mechanism: early return on
//!   `Title.is_empty()`).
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
//! - Non-macOS toast support is not implemented.
//! - The stub atoms do not query the platform.
//!
//! Cohesive mechanism: HostMisc groups the remaining nativeHost atoms and
//! their private toast state (`Live_Toasts`) and script/path helpers
//! (`AppleScript_Escape`, `Path_From_Value`), which share the toast registry
//! and zip/URI handling.

use std::{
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

/// Escape a string for an AppleScript double-quoted literal.
#[cfg(target_os = "macos")]
fn AppleScript_Escape(Text:&str) -> String {

	Text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// `nativeHost:showToast(options)`: on macOS shows a notification banner and
/// tracks the toast id; elsewhere reports unsupported.
pub async fn Show_Toast(Arguments:&[Value]) -> Result<Value, String> {

	let Options = Arguments.first().cloned().unwrap_or(Value::Null);

	let ID =
		Options.get("id").and_then(Value::as_str).unwrap_or("").to_string();

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let Body =
		Options.get("body").and_then(Value::as_str).unwrap_or("").to_string();

	#[cfg(target_os = "macos")]
	{
		if Title.is_empty() {
			return Ok(json!({ "clicked": false, "supported": true }));
		}

		let Script = match Body.is_empty() {
			true => {
				format!(
					"display notification \"\" with title \"{}\"",

					AppleScript_Escape(&Title)
				)
			},

			false => {
				format!(
					"display notification \"{}\" with title \"{}\"",

					AppleScript_Escape(&Body),

					AppleScript_Escape(&Title)
				)
			},
		};

		let _ = tokio::process::Command::new("osascript")
			.args(["-e", &Script])
			.output()
			.await;

		if !ID.is_empty() {
			let mut Guard = match Live_Toasts().lock() {
				Ok(Guard) => Guard,

				Err(Poisoned) => Poisoned.into_inner(),
			};

			if !Guard.iter().any(|Known| Known == &ID) {
				Guard.push(ID);
			}
		}

		Ok(json!({ "clicked": false, "supported": true }))
	}

	#[cfg(not(target_os = "macos"))]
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

		_ => Some(PathBuf::from(Raw)),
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

	let Files:Vec<Value> =
		Arguments.get(1).and_then(Value::as_array).cloned().unwrap_or_default();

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

	for Entry in Files {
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

/// `nativeHost:getMediaAccessStatus`: the platform TCC status is not queried
/// here, so the answer is `unknown` (the caller falls back gracefully).
pub fn Get_Media_Access_Status() -> Result<Value, String> {

	Ok(json!("unknown"))
}

/// `nativeHost:getAppWindows`: answers `{ "kind": "systemPicker" }`; the
/// platform-owned window picker is the supported shape on this host.
pub fn Get_App_Windows() -> Result<Value, String> {

	Ok(json!({ "kind": "systemPicker" }))
}

/// `nativeHost:syncSystemWideKeybindings`: no system-wide bindings are
/// registered, so none failed.
pub fn Sync_System_Wide_Keybindings() -> Result<Value, String> {

	Ok(json!({ "failed": [] }))
}

/// `nativeHost:readProxyConfigWithPackage`: no package-level proxy config.
pub fn Read_Proxy_Config_With_Package() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:resolveProxyWithPackage`: no proxy list resolved.
pub fn Resolve_Proxy_With_Package() -> Result<Value, String> { Ok(json!([])) }

/// `nativeHost:windowsGetStringRegKey`: no registry value is read; always
/// `null`.
pub fn Windows_Get_String_Reg_Key() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:setWindowFolderLocation`: accepted, not persisted.
pub fn Set_Window_Folder_Location() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:setWindowAssignmentContext`: accepted, not persisted.
pub fn Set_Window_Assignment_Context() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:startTracing` / `stopTracing`: no trace session is recorded.
pub fn Tracing() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}

/// `nativeHost:profileRenderer`: no V8 CPU profile is captured.
pub fn Profile_Renderer() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("NativeHost:HostMisc"))
}
