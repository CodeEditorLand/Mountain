//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen::CommandVSCodeOpen: vscode.open command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: `vscode.open(uri,
//!   columnOrOptions?, label?)` - the built-in command every extension uses to
//!   jump to a file or open an external URL.
//! - `columnOrOptions` may be a VS Code `ViewColumn` number or an options
//!   object (`{ viewColumn, preserveFocus, preview, selection, position }`).
//!   External schemes (`http`, `https`, `mailto`, ...) go to
//!   `NativeHost::OpenExternal`; `file`, `untitled` and other schemes emit
//!   `sky://window/showTextDocument` with the requested view column, focus,
//!   selection and pin state so Sky opens the editor. State machine:
//!   `OpenRequested` -> `Routed(External|Editor)` -> `Opened`.
//! - Refuses an empty URI with `"vscode.open requires a URI"` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - External-open and emit failures are logged and swallowed; the command
//!   still answers.

/// `vscode.open(uri, columnOrOptions?, label?)` - the built-in command every
/// extension uses to jump to a file or open an external URL.
///
/// `columnOrOptions` may be a VS Code `ViewColumn` number or an options object
/// (`{ viewColumn, preserveFocus, preview, selection, position }`). External
/// schemes (`http`, `https`, `mailto`, ...) go to
/// `NativeHost::OpenExternal`; `file`, `untitled` and other schemes emit
/// `sky://window/showTextDocument` with the requested view column, focus,
/// selection and pin state so Sky opens the editor. State machine:
/// `OpenRequested` -> `Routed(External|Editor)` -> `Opened`.
pub(in crate::Command::Bootstrap) fn Fn(
	ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		let URIRaw = if Argument.is_array() {
			M!(Argument |> Key(0) |> Clone |> Null)
		} else {
			Argument.clone()
		};

		let ColumnRaw = if Argument.is_array() {
			Argument.get(1).cloned().unwrap_or(Value::Null)
		} else {
			Value::Null
		};

		// `columnOrOptions` is either a VS Code `ViewColumn` number or an
		// options object (`{ viewColumn, preserveFocus, preview, selection,
		// position }`; `position` is the ext-host 0-based group column).
		let (ViewColumn, PreserveFocus, Selection, Pinned):(
			Option<i64>,

			bool,

			Option<Value>,

			Option<bool>,
		) = match &ColumnRaw {
			Value::Number(Number) => (Number.as_i64(), false, None, None),

			Value::Object(Object) => {
				let PreserveFocus = Object
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				(
					Object.get("viewColumn").and_then(Value::as_i64).or_else(
						|| {
							Object
								.get("position")
								.and_then(Value::as_i64)
								.and_then(VSCodeOpenViewColumnFromPosition::Fn)
						},
					),

					PreserveFocus,

					Object
						.get("selection")
						.cloned()
						.filter(|Each| !Each.is_null()),

					Object.get("pinned").and_then(Value::as_bool).or_else(
						|| {
							Object
								.get("preview")
								.and_then(Value::as_bool)
								.map(|Preview| !Preview)
						},
					),
				)
			},

			_ => (None, false, None, None),
		};

		// Resolve the URI to a real wire string. Cocoon may forward a raw
		// string, a serialised `vscode.URI` POJO (`{scheme, authority,
		// path, query, fragment}`), or a `{external, path}` shape used by
		// older rendering paths. Reconstruct the full URI rather than
		// picking a single field - extracting bare `path` from a non-file
		// URI (e.g. `rust-analyzer-diagnostics-view:/diag/foo`) drops the
		// scheme and Sky then tries to open `/diag/foo` as a file, which
		// either 404s or renders as "[object Object]" in the editor tab
		// when the workbench falls back to `String(uri)` on a bad input.
		let URIString = match &URIRaw {
			Value::String(S) => S.clone(),
			Value::Object(Object) => {
				match M!(Object |> Key("external") |> Texted) {
					Some(External) => External.to_string(),

					None => {
						match M!(Object |> Key("scheme") |> Texted) {
							Some(Scheme) if !Scheme.is_empty() => {
								Hosted::URL::Build::Fn(
									Scheme,

									M!(Object |> Key("authority") |> Texted |> Or("")),

									M!(Object |> Key("path") |> Texted |> Or("")),

									M!(Object |> Key("query") |> Texted |> Or("")),

									M!(Object |> Key("fragment") |> Texted |> Or("")),
								)
							},

							_ => {
								match M!(Object |> Key("fsPath") |> Texted) {
									Some(FSPath) => {
										match FSPath.starts_with('/') {
											true => {
												Hosted::URL::File::Fn(FSPath)
											},

											false => {
												// A Windows `fsPath` is an
												// absolute native path
												// (`C:\...`), not a URL; turn
												// it into one so the
												// `file:` check below opens it
												// in the editor instead of the
												// platform opener.
												if Hosted::Platform::Is_Windows::Const
													&& std::path::Path::new(
														FSPath,
													)
													.is_absolute()

												{
													crate::VSCode::base::common::uri::URI::file::URL::Fn(
														std::path::Path::new(FSPath),
													)
												} else {
													FSPath.to_string()
												}
											},
										}
									},

									None => {
										match M!(Object
											|> Key("path")
											|> Texted)

										{
											Some(Path) => Path.to_string(),

											None => String::new(),
										}
									},
								}
							},
						}
					},
				}
			},
			Value::Null => String::new(),
			_ => URIRaw.to_string(),
		};

		if URIString.is_empty() {
			return Err("vscode.open requires a URI".to_string());
		}

		let Scheme = VSCodeOpenScheme::Fn(&URIString);

		use tauri::Emitter;

		if IsExternalVSCodeOpenScheme::Fn(&Scheme) {
			// Routed(External): mirrors `NativeHost.OpenExternal` (registered
			// openers first, platform opener fallback).
			match crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Dispatch::Fn::Fn(
				RunTime.clone(),

				vec![Value::String(URIString)],
			)
			.await
			{
				Ok(Value::Bool(Opened)) => Ok(json!(Opened)),

				Ok(_) => Ok(json!(true)),

				Err(Error) => {
					dev_log!(
						"commands",

						"warn: [vscode.open] external open failed: {}",

						Error
					);

					Ok(json!(false))
				},
			}
		} else {
			// Routed(Editor): file, untitled and custom schemes open in the
			// workbench with the requested view column, focus, selection and
			// pin state.
			let mut Payload = json!({
				"preserveFocus": PreserveFocus,
				"uri": URIString,
				"viewColumn": ViewColumn,
			});

			if let Some(Selection) = Selection {
				Payload["selection"] = Selection;
			}

			if let Some(Pinned) = Pinned {
				Payload["pinned"] = serde_json::Value::Bool(Pinned);
			}

			match ApplicationHandle
				.emit("sky://window/showTextDocument", Payload)

			{
				Err(Error) => {
					dev_log!(
						"commands",

						"warn: [vscode.open] sky://window/showTextDocument \
						 emit failed: {}",
						Error
					);
				},

				Ok(_) => {},
			}

			Ok(json!(true))
		}
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use super::{
	IsExternalVSCodeOpenScheme,
	VSCodeOpenScheme,
	VSCodeOpenViewColumnFromPosition,
};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
