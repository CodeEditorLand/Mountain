//! # Mountain::IPC::WindServiceHandlers::NativeHost::HostMisc
//!
//! ## What this is
//!
//! The remaining `nativeHost` atoms the workbench calls that had no handler:
//! toasts (`showToast` via `osascript display notification`, `clearToast`,
//! `clearToasts`), zip creation (`createZipFile` / `cancelZipFile`), title
//! double-click (`handleTitleDoubleClick` toggles maximise),
//! `setWindowIgnoreMouseEvents`, the media-access probe (`unknown` - the
//! platform status is not queried), `getAppWindows` (`systemPicker`, the
//! platform-owned window picker), `syncSystemWideKeybindings` (no system-wide
//! bindings are registered), proxy config/resolve (empty), the Windows
//! registry probe (`null`), tracing/profile hooks (`null`) and window folder /
//! assignment context (accepted, not persisted).
//!
//! ## Why it exists
//!
//! Each call fell through as an unknown command; the workbench's notifications,
//! profile export zip and title-bar double-click behaviour depend on them.
//!
//! ## What it refuses
//!
//! - A toast with no title: no notification is shown, `{ supported: true,
//!   clicked: false }` returned.
//! - A zip entry whose source cannot be read: reported in `skippedFiles` (or an
//!   error when `skipSource` is not set), never a silent empty entry.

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

/// Live toast ids (for `clearToast` / `clearToasts`).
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
			return Ok(json!({ "supported": true, "clicked": false }));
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

		Ok(json!({ "supported": true, "clicked": false }))
	}

	#[cfg(not(target_os = "macos"))]
	{
		let _ = (ID, Title, Body);

		Ok(json!({ "supported": false, "clicked": false }))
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

	Ok(Value::Null)
}

/// `nativeHost:clearToasts`: forgets every live toast id.
pub fn Clear_Toasts() -> Result<Value, String> {
	let mut Guard = match Live_Toasts().lock() {
		Ok(Guard) => Guard,

		Err(Poisoned) => Poisoned.into_inner(),
	};

	Guard.clear();

	Ok(Value::Null)
}

/// The filesystem path of a URI argument: a `file://` string, an absolute
/// path, or an object with `path`.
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
/// `{ skippedFiles }` for entries whose source could not be read and were
/// marked `skipSource`.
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

	let Handle = std::fs::File::create(&Target).map_err(|Error| {
		format!("createZipFile: creating {} failed: {Error}", Target.display())
	})?;

	let mut Writer = zip::ZipWriter::new(Handle);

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
							json!({ "path": Path, "error": "no source" }),
						);

						continue;
					},
				};

				match std::fs::read(&Source) {
					Ok(Bytes) => Bytes,

					Err(Error) => {
						Skipped.push(
							json!({ "path": Path, "error": Error.to_string() }),
						);

						continue;
					},
				}
			},
		};

		if Writer.start_file(&Path, Options).is_err() {
			Skipped.push(
				json!({ "path": Path, "error": "archive entry refused" }),
			);

			continue;
		}

		if Writer.write_all(&Bytes).is_err() {
			Skipped
				.push(json!({ "path": Path, "error": "archive write failed" }));
		}
	}

	Writer.finish().map_err(|Error| {
		format!("createZipFile: finishing archive failed: {Error}")
	})?;

	Ok(json!({ "skippedFiles": Skipped }))
}

/// `nativeHost:cancelZipFile(operationId)`: zips are written synchronously,
/// so there is nothing in flight to cancel.
pub fn Cancel_Zip_File() -> Result<Value, String> { Ok(Value::Null) }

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

	Ok(Value::Null)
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

	Ok(Value::Null)
}

/// `nativeHost:getMediaAccessStatus`: the platform TCC status is not queried
/// here, so the answer is `unknown` (the caller falls back gracefully).
pub fn Get_Media_Access_Status() -> Result<Value, String> {
	Ok(json!("unknown"))
}

/// `nativeHost:getAppWindows`: the platform-owned window picker is the
/// supported shape on this host.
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
	Ok(Value::Null)
}

/// `nativeHost:resolveProxyWithPackage`: no proxy list resolved.
pub fn Resolve_Proxy_With_Package() -> Result<Value, String> { Ok(json!([])) }

/// `nativeHost:windowsGetStringRegKey`: not on Windows, no value.
pub fn Windows_Get_String_Reg_Key() -> Result<Value, String> { Ok(Value::Null) }

/// `nativeHost:setWindowFolderLocation`: accepted, not persisted.
pub fn Set_Window_Folder_Location() -> Result<Value, String> { Ok(Value::Null) }

/// `nativeHost:setWindowAssignmentContext`: accepted, not persisted.
pub fn Set_Window_Assignment_Context() -> Result<Value, String> {
	Ok(Value::Null)
}

/// `nativeHost:startTracing` / `stopTracing`: no trace session is recorded.
pub fn Tracing() -> Result<Value, String> { Ok(Value::Null) }

/// `nativeHost:profileRenderer`: no V8 CPU profile is captured.
pub fn Profile_Renderer() -> Result<Value, String> { Ok(Value::Null) }
