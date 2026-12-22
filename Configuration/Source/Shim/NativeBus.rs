//! # LibraryMountain::Shim::NativeBus: direct handlers for swallowed IPC methods
//!
//! ## Contract
//!
//! - `handle(&AppHandle, &str, &[Value]) -> Result<Value, String>`: routes a
//!   swallowed IPC method to a direct native handler.
//! - `file:{read,write,stat,delete,mkdir,readdir}` MUST use `tokio::fs`;
//!   `terminal:write` and `terminal:resize` MUST use the runtime terminal
//!   provider; `statusbar:set` MUST emit `sky:statusbar:set`; `telemetry:*`
//!   MUST return `null` and be discarded.
//! - `search:*` MUST return an empty result set.
//! - `dialog:showOpenDialog` MUST delegate to `NativeDialog::ShowOpenDialog`
//!   and unwrap `filePaths` to a bare array; `dialog:showSaveDialog` MUST
//!   delegate to `NativeHost::ShowSaveDialogUI` (bare path or `null`);
//!   `dialog:showMessageBox` MUST delegate to `NativeHost::ShowMessageBox`; any
//!   other `dialog:*` submethod acknowledges with `null`.
//! - Refuses an unknown method with `Err` (mechanism: `match` fallthrough);
//!   refuses missing parameters and handler failures with `Err(String)`.
//!
//! ## Limits
//!
//! - Search stays an empty ack here; the `SearchRouter` owns real search.
//! - Dialog submethods other than open/save/message-box are acknowledged with
//!   `null` rather than dispatched.
//! - Does not convert handler failures into structured errors; every error is a
//!   `String`.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use Common::{Terminal, Terminal::Provider::Trait as _};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Route a swallowed IPC method to a direct native handler.
///
/// Returns the JSON response to send back to Wind/Sky.
///
/// # Errors
///
/// Returns `Err` for an unknown method, missing parameters (`terminal:*`,
/// `search:*` and `statusbar:*` require a first argument), or a failed file,
/// terminal or open operation.
pub async fn handle(
	_app_handle:&AppHandle,

	method:&str,

	args:&[Value],
) -> Result<Value, String> {
	match method {
		// ── File System - direct tokio::fs ──
		// `file:readdir` is matched before `file:read` because the wire name
		// `file:read` is a prefix of `file:readdir`; the generic read arm must
		// not swallow the directory listing.
		m if m.starts_with(Store::Vocabulary::IPC::File_Readdir) => {
			HandleFileReaddir(args).await
		},

		m if m.starts_with(Store::Vocabulary::IPC::File_Read) => {
			HandleFileRead(args).await
		},

		m if m.starts_with(Store::Vocabulary::IPC::File_Write) => {
			HandleFileWrite(args).await
		},

		m if m.starts_with(Store::Vocabulary::IPC::File_Stat) => {
			HandleFileStat(args).await
		},

		m if m.starts_with(Store::Vocabulary::IPC::File_Delete) => {
			HandleFileDelete(args).await
		},

		m if m.starts_with(Store::Vocabulary::IPC::File_Mkdir) => {
			HandleFileMkdir(args).await
		},

		// ── Terminal - direct PTY ──
		m if m.starts_with("terminal:") => {
			HandleTerminal(
				_app_handle,
				method,
				args.first().ok_or("terminal: missing params")?,
			)
			.await
		},

		// ── Search - direct ripgrep ──
		m if m.starts_with("search:") => {
			HandleSearch(args.first().ok_or("search: missing params")?).await
		},

		// ── Dialog - Mountain native ──
		m if m.starts_with("dialog:") => {
			HandleDialog(_app_handle, method, args).await
		},

		// ── Status bar - emit to Sky directly ──
		m if m.starts_with("statusbar:") => {
			HandleStatusBar(
				_app_handle,
				method,
				args.first().ok_or("statusbar: missing params")?,
			)
		},

		// ── Telemetry - discard ──
		m if m.starts_with("telemetry:") => {
			Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
		},

		// ── Unknown swallowed method ──
		_ => {
			Err(format!(
				"NativeBus: no handler for swallowed method {}",
				method
			))
		},
	}
}

// ── File System Handlers ────────────────────────────────────────

/// Reads the file at arg 0 and returns `{ "buffer": "<base64>" }`.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or the read fails.
async fn HandleFileRead(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:read missing path")?)?;

	dev_log!("nativebus", "file:read {}", path);

	Ok(json!({ "buffer": B64.encode(&tokio::fs::read(&path)
		.await
		.map_err(|e| format!("file:read failed for {}: {}", path, e))?) }))
}

/// Writes the content at arg 1 (decoded by `Utilities::BufferBytes`: string,
/// byte array or `{ buffer }`) to the path at arg 0 and returns `null`.
///
/// # Errors
///
/// Returns `Err` when the path or contents are missing or unsupported, or the
/// write fails.
async fn HandleFileWrite(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:write missing path")?)?;

	let Bytes = crate::IPC::WindServiceHandlers::Utilities::BufferBytes::Fn(
		args.get(1).ok_or("file:write missing contents")?,
	)?;

	dev_log!("nativebus", "file:write {} ({} bytes)", path, Bytes.len());

	// Create the parent directory best-effort, like the native `file:write`
	// handler: VS Code's log service writes into `logs/<ts>/window1/output_*`
	// directories it expects the host to have created.
	if let Some(Parent) = std::path::Path::new(&path).parent() {
		tokio::fs::create_dir_all(Parent).await.ok();
	}

	tokio::fs::write(&path, &Bytes)
		.await
		.map_err(|e| format!("file:write failed for {}: {}", path, e))?;

	Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
}

/// Returns metadata for the path at arg 0: timestamps, size, type flags,
/// `readonly`, and Unix `permissions`.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or metadata fails.
async fn HandleFileStat(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:stat missing path")?)?;

	dev_log!("nativebus", "file:stat {}", path);

	let metadata = tokio::fs::metadata(&path).await.map_err(|e| {
		if e.kind() == std::io::ErrorKind::NotFound {
			format!("file:stat: {} resource not found (path: {})", e, path)
		} else {
			format!("file:stat failed for {}: {}", path, e)
		}
	})?;

	let is_file = metadata.is_file();

	let is_dir = metadata.is_dir();

	#[cfg(unix)]
	let is_symlink = metadata.is_symlink();

	#[cfg(not(unix))]
	let is_symlink = false;

	let size = metadata.len();

	let modified = metadata
		.modified()
		.map(|t| {
			t.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_millis() as u64)
				.unwrap_or(0)
		})
		.unwrap_or(0);

	let created = metadata
		.created()
		.map(|t| {
			t.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_millis() as u64)
				.unwrap_or(0)
		})
		.unwrap_or(0);

	#[cfg(unix)]
	let (readonly, permissions) = {
		use std::os::unix::fs::PermissionsExt;

		let mode = metadata.permissions().mode();

		(mode & 0o222 == 0, Some(mode & 0o777))
	};

	#[cfg(not(unix))]
	let (readonly, permissions) =
		(metadata.permissions().readonly(), None::<u32>);

	let mut result = json!({
		// Canonical VS Code `IStat` shape (same as the native `file:stat`
		// handler): Wind's provider reads `type` (1 file, 2 directory,
		// 64 symlink).
		"ctime": created,
		"isDirectory": is_dir,
		"isFile": is_file,
		"isSymlink": is_symlink,
		"mtime": modified,
		"readonly": readonly,
		"size": size,
		"type": if is_symlink { 64 } else if is_dir { 2 } else { 1 },
	});

	match permissions {
		Some(perm) => {
			result["permissions"] = json!(perm);
		},

		None => {},
	}

	Ok(result)
}

/// Deletes the file or directory tree at arg 0; a missing path succeeds
/// silently.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or removal fails.
async fn HandleFileDelete(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:delete missing path")?)?;

	dev_log!("nativebus", "file:delete {}", path);

	match tokio::fs::metadata(&path).await.ok() {
		Some(meta) => {
			if meta.is_dir() {
				tokio::fs::remove_dir_all(&path).await.map_err(|e| {
					format!("file:delete dir failed for {}: {}", path, e)
				})?;
			} else {
				tokio::fs::remove_file(&path).await.map_err(|e| {
					format!("file:delete file failed for {}: {}", path, e)
				})?;
			}
		},

		None => {},
	}

	// If the file doesn't exist, silently succeed (idempotent delete)

	Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
}

/// Creates the directory at arg 0 and any missing parents.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or creation fails.
async fn HandleFileMkdir(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:mkdir missing path")?)?;

	dev_log!("nativebus", "file:mkdir {}", path);

	tokio::fs::create_dir_all(&path)
		.await
		.map_err(|e| format!("file:mkdir failed for {}: {}", path, e))?;

	Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
}

/// Lists the directory at arg 0 with `name`, `isDirectory` and `isSymlink`
/// per entry.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or the directory cannot
/// be read.
async fn HandleFileReaddir(args:&[Value]) -> Result<Value, String> {
	let path = extract_path(args.first().ok_or("file:readdir missing path")?)?;

	dev_log!("nativebus", "file:readdir {}", path);

	let mut entries = tokio::fs::read_dir(&path)
		.await
		.map_err(|e| format!("file:readdir failed for {}: {}", path, e))?;

	let mut result:Vec<(String, u64)> = Vec::new();

	while let Ok(Some(entry)) = entries.next_entry().await {
		let file_name = entry.file_name();

		let name = M!(file_name |> Lossy);

		// Use synchronous metadata to get file type (faster, avoids
		// another async call per entry; the OS already has the inode
		// cached from readdir).
		let file_type = entry.path().metadata().ok().map(|m| m.file_type());

		let is_dir = file_type.as_ref().map(|t| t.is_dir()).unwrap_or(false);

		#[cfg(unix)]
		let is_symlink =
			file_type.as_ref().map(|t| t.is_symlink()).unwrap_or(false);

		#[cfg(not(unix))]
		let is_symlink = false;

		result.push((
			name,
			(if is_symlink {
				64
			} else if is_dir {
				2
			} else {
				1
			}),
		));
	}

	// `read_dir` yields filesystem order; sort by name so the reply is
	// deterministic across filesystems.
	result.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(json!(
		result
			.into_iter()
			.map(|(Name, FileType)| json!([Name, FileType]))
			.collect::<Vec<_>>()
	))
}

// ── Terminal Handler ────────────────────────────────────────────

/// Handles `terminal:write` and `terminal:resize` against the runtime
/// terminal provider.
///
/// # Errors
///
/// Returns `Err` for an unknown terminal method, a missing id, or a failed
/// write; resize failures are logged and swallowed.
async fn HandleTerminal(
	app_handle:&AppHandle,

	method:&str,

	params:&Value,
) -> Result<Value, String> {
	match method {
		"terminal:write" => {
			let pty_id = M!(params |> Key("id") |> Numbered)
				.ok_or("terminal:write missing id")?;

			let data = M!(params |> Key("data") |> Texted |> Or(""));

			dev_log!(
				"nativebus",
				"terminal:write id={} len={}",
				pty_id,
				data.len()
			);

			let runtime:Arc<ApplicationRunTime> =
				app_handle.state::<Arc<ApplicationRunTime>>().inner().clone();

			M!(runtime
				.Environment
				.SendTextToTerminal(pty_id, data.to_string())
				.await
				|> Text)?;

			Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
		},

		"terminal:resize" => {
			let pty_id = M!(params |> Key("id") |> Numbered)
				.ok_or("terminal:resize missing id")?;

			let cols = M!(params |> Key("cols") |> Numbered |> Or(80)) as u16;

			let rows = M!(params |> Key("rows") |> Numbered |> Or(24)) as u16;

			// Clamp to ≥ 1 - portable-pty crashes on 0x0
			let cols = if cols == 0 { 1 } else { cols };

			let rows = if rows == 0 { 1 } else { rows };

			dev_log!(
				"nativebus",
				"terminal:resize id={} {}x{}",
				pty_id,
				cols,
				rows
			);

			// Resize on a disposed terminal is a common race; log and swallow
			match {
				let Eliminated:Arc<ApplicationRunTime> = app_handle
					.state::<Arc<ApplicationRunTime>>()
					.inner()
					.clone();

				Eliminated
			}
			.Environment
			.ResizeTerminal(pty_id, cols, rows)
			.await
			{
				Err(e) => {
					dev_log!(
						"nativebus",
						"terminal:resize failed for id={}: {}",
						pty_id,
						e
					);
				},

				Ok(_) => {},
			}

			Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
		},

		_ => Err(format!("NativeBus: unknown terminal method {}", method)),
	}
}

// ── Search Handler ──────────────────────────────────────────────

/// Acknowledges a search request with an empty result set.
///
/// # Errors
///
/// Never returns `Err`; the signature matches the other handlers.
async fn HandleSearch(params:&Value) -> Result<Value, String> {
	// Search operations are not handled here; this returns an empty result
	// set.
	let _ = params; // Parameters are accepted but not read.

	dev_log!("nativebus", "search: ack (empty results)");

	Ok(json!({
		"matches": 0,
		"results": [],
	}))
}

// ── Dialog Handler ──────────────────────────────────────────────

/// Dispatches `dialog:*` to the native dialog handlers.
///
/// `dialog:showOpenDialog` mirrors `DispatchMatch`'s
/// `UserInterface.ShowOpenDialog` arm: it unwraps the native
/// `{ canceled, filePaths }` reply to a bare `string[]`.
/// `dialog:showSaveDialog` mirrors `UserInterface.ShowSaveDialog` and returns
/// the chosen path or `null`. `dialog:showMessageBox` returns the native `{
/// response }` object. Other dialog submethods are acknowledged with `null`.
///
/// # Errors
///
/// Propagates the delegate's `Err` (dialog worker join failure).
async fn HandleDialog(
	app_handle:&AppHandle,

	method:&str,

	args:&[Value],
) -> Result<Value, String> {
	match method {
		"dialog:showOpenDialog" | "showOpenDialog" => {
			let Response =
				crate::IPC::WindServiceHandlers::NativeDialog::ShowOpenDialog::Fn(
					app_handle.clone(),

					args.to_vec(),
				)
				.await?;

			let Paths = M!(Response
				|> Key("filePaths")
				|> Listed
				|> Map(|V| V.clone())
				|> Default);

			Ok(Value::Array(Paths))
		},

		"dialog:showSaveDialog" | "showSaveDialog" => {
			crate::IPC::WindServiceHandlers::NativeHost::ShowSaveDialogUI::Fn(
				app_handle.clone(),
				args.to_vec(),
			)
			.await
		},

		"dialog:showMessageBox" | "showMessageBox" => {
			crate::IPC::WindServiceHandlers::NativeHost::ShowMessageBox::Fn(
				app_handle.clone(),
				args.to_vec(),
			)
			.await
		},

		_ => {
			dev_log!("nativebus", "dialog: {} ack (unsupported)", method);

			Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
		},
	}
}

// ── Status Bar Handler ──────────────────────────────────────────

/// Emits `sky:statusbar:set` for `statusbar:set` and acknowledges other
/// statusbar methods.
///
/// # Errors
///
/// Returns `Err` when the emit fails.
fn HandleStatusBar(
	app_handle:&AppHandle,

	method:&str,

	params:&Value,
) -> Result<Value, String> {
	match method {
		"statusbar:set" => {
			dev_log!("nativebus", "statusbar:set emitting to sky");

			M!(app_handle
				.emit("sky:statusbar:set", params.clone())
				|> Text)?;
		},

		_ => {
			dev_log!("nativebus", "statusbar: {} (ack)", method);
		},
	}

	Store::Discard::Ack(Store::Discard::Reason::New("Shim:NativeBus"))
}
