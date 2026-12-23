//! # LibraryMountain::Command::Bootstrap: native command registration
//!
//! ## Contract
//!
//! - `RegisterNativeCommands(<AppHandle>, <ApplicationState>, <Relay>) ->
//!   Result<(), Error_Common::Enum>`: registers the local
//!   `mountain.helloWorld`/`mountain.openFile` handlers, the native
//!   `_workbench.pickWorkspaceFolder` picker, the routes from
//!   `Registry::Routes()` (`Knowledge.redb`). The former native explorer
//!   tree-view provider registration (`workbench.view.explorer`) was removed as
//!   unreachable dead scaffolding: the workbench owns its Explorer view and no
//!   Sky/IPC route ever pulls a tree view with that id.
//! - `MUST` register the workbench-internal `_workbench.*` commands (other than
//!   the native `_workbench.pickWorkspaceFolder`) as relay routes only where
//!   `Capability/CommandRelay` is composed and `Relay` is `Some` (mechanism:
//!   `#[Rail::when]` plus `RegisterWorkbenchRelayCommands`).
//! - `MUST` skip a route whose capability this composition lacks, whose handler
//!   is unknown or whose store state is `Refused` (mechanism:
//!   `match`/`continue`).
//! - `MUST` register relay-owned routes (`CloseDocument`, `OpenWalkthrough`)
//!   only when `Relay` is `Some` (mechanism: `match` on `Relay.as_ref()`).
//! - Always returns `Ok(())`: the body has no `Err` path.
//!
//! ## Limits
//!
//! - `ValidateCommandParameters` runs at execution time in
//!   `Environment::CommandProvider::ExecuteCommand`; the registration step
//!   validates nothing beyond the handler table.
//! - Native command registration only seeds the command registry; execution and
//!   validation live in `Environment::CommandProvider`.

// ## VSCode Reference:
// - vs/workbench/services/actions/common/menuService.ts
// - vs/workbench/browser/actions.ts
// - vs/platform/actions/common/actions.ts
//
// ============================================================================

use std::{future::Future, pin::Pin, sync::Arc};

use Common::{
	DTO::Struct,
	Document::Open,
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC::SkyEvent,
	LanguageFeature::Registry,
	UserInterface::ShowOpenDialog,
	Workspace::ApplyEdit,
};
use serde_json::{Value, json};
use tauri::{AppHandle, WebviewWindow, Wry};
use url::Url;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::CommandProvider::CommandHandler,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

// --- Command Implementations ---

/// A simple native command that logs a message and returns a greeting string.
fn CommandHelloWorld(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Hello from Mountain!");

		Ok(json!("Hello from Mountain's native command!"))
	})
}

/// A native command that orchestrates the "Open File" dialog flow.
fn CommandOpenFile(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Open File...");

		match RunTime
			.Run(ShowOpenDialog::Fn(None))
			.await
			.map_err(|Error| Error.to_string())?
		{
			Some(Paths) => {
				match Paths.first() {
					Some(Path) => {
						// We have a path, now open the document.

						RunTime
							.Run(Open::Fn(
								json!({ "external": Url::from_file_path(Path)
							.map_err(|_| "Invalid file path".to_string())?.to_string() }),
								None,
								None,
							))
							.await
							.map_err(|Error| Error.to_string())?;
					},

					None => {},
				}
			},

			None => {},
		}

		Store::Discard::Ack(Store::Discard::Reason::New("Command:Bootstrap"))
	})
}

/// A native command that orchestrates the "Format Document" action.
fn CommandFormatDocument(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Format Document...");

		let URIString = (&RunTime.Environment.ApplicationState)
			.Workspace
			.GetActiveDocumentURI()
			.clone()
			.ok_or("No active document URI found in state".to_string())?;

		let URI = Url::parse(&URIString)
			.map_err(|_| "Invalid URI in window state".to_string())?;

		// Example formatting options
		let Options = json!({ "insertSpaces": true, "tabSize": 4 });

		// 1. Get the formatting edits from the language feature provider.

		match {
			let Eliminated:Arc<dyn Registry::Trait> =
				RunTime.Environment.Require();

			Eliminated
		}
		.ProvideDocumentFormattingEdits(URI.clone(), Options)
		.await
		.map_err(|Error| Error.to_string())?
		{
			Some(Edits) => {
				if Edits.is_empty() {
					dev_log!(
						"commands",
						"[Native Command] No formatting changes to apply."
					);

					return Store::Discard::Ack(Store::Discard::Reason::New(
						"Command:Bootstrap",
					));
				}

				// 2. Convert the text edits into a WorkspaceEdit.

				// 3. Apply the workspace edit.
				dev_log!(
					"commands",
					"[Native Command] Applying formatting edits..."
				);

				RunTime
					.Run(ApplyEdit::Fn(Struct {
						Edits:vec![(
							serde_json::to_value(&URI)
								.map_err(|Error| Error.to_string())?,
							Edits
								.into_iter()
								.map(serde_json::to_value)
								.collect::<Result<Vec<_>, _>>()
								.map_err(|Error| Error.to_string())?,
						)],
					}))
					.await
					.map_err(|Error| Error.to_string())?;
			},

			None => {
				dev_log!(
					"commands",
					"[Native Command] No formatting provider found for this \
					 document."
				);
			},
		}

		Store::Discard::Ack(Store::Discard::Reason::New("Command:Bootstrap"))
	})
}

/// A native command for saving the current document.
///
/// Mirrors the `Workspace.Save` Track effect: fires `document.willSave` at
/// Cocoon (bounded at 1500 ms), round-trips the save through Sky's
/// `sky://workspace/save` request (the editor owns the dirty model), then
/// notifies `$acceptModelSaved` so `onDidSaveTextDocument` fires. An explicit
/// URI in the argument wins over the active-document state; a Sky error
/// falls back to the input URI.
fn CommandSaveDocument(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Save Document...");

		let ArgumentURI = match &Argument {
			Value::String(S) if !S.is_empty() => Some(S.clone()),
			Value::Array(Item) => {
				M!(Item |> First |> Texted |> Map(str::to_owned))
			},
			Value::Object(Object) => {
				M!(Object
					|> Key("external")
					|> Texted
					|> Map(str::to_owned)
					|> Or_Else(|| M!(Object
						|> Key("uri")
						|> Texted
						|> Map(str::to_owned))))
			},
			_ => None,
		};

		let URIVal = json!(M!(Take_Some_Or(ArgumentURI, URI, {
			RunTime
				.Environment
				.ApplicationState
				.Workspace
				.GetActiveDocumentURI()
				.clone()
				.ok_or("No active document URI found in state".to_string())?
		})));

		// Give extensions their onWillSaveTextDocument window, bounded so a
		// hung extension host can't block the user's save gesture.
		let _ = tokio::time::timeout(
			std::time::Duration::from_millis(1500),
			crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"document.willSave".to_string(),
				json!({ "reason": 1, "uri": URIVal }),
			),
		)
		.await;

		let SaveResult = match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
			&RunTime.Environment,

			"sky://workspace/save",

			URIVal.clone(),
		)
		.await
		{
			Ok(Result) => {
				if Result.is_null() {
					URIVal.clone()
				} else {
					Result
				}
			},
			Err(Error) => {
				dev_log!("commands", "warn: [Save Document] Sky did not answer ({:?}); ok", Error);

				URIVal.clone()
			},
		};

		let _ = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptModelSaved".to_string(),
			json!({ "uri": URIVal }),
		)
		.await;

		Ok(SaveResult)
	})
}

/// Native no-op for VS Code's built-in `setContext` command.
///
/// Extensions call `vscode.commands.executeCommand('setContext', key, value)`
/// to set UI context-key state used for when-clauses. Wind/Sky owns the
/// actual context-key service; Mountain logs the value at `commands-verbose`
/// and returns null so CommandProvider does not raise "not found". Returns
/// null because the real VS Code command returns void.
fn CommandSetContext(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		// setContext fires on every UI state change (focus, view toggle,
		// gitlens mode, SCM repo change). ~130 calls per session. Route
		// to `commands-verbose` so per-keypress context changes don't
		// flood the default log.
		dev_log!(
			"commands-verbose",
			"[Native Command] setContext: {}",
			Argument
		);

		Store::Discard::Ack(Store::Discard::Reason::New("Command:Bootstrap"))
	})
}

/// A native command for reloading the window.
///
/// Evaluates `location.reload()` in the window; a failed eval is logged and
/// `{ "success": true }` is returned either way.
fn CommandReloadWindow(
	_ApplicationHandle:AppHandle<Wry>,

	Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Reload Window...");

		// Drive the real webview reload so extensions, settings, and locale
		// changes take effect without restarting the process. Swallow the
		// error - VS Code's contract returns `{ success: true }` on
		// best-effort reload and extensions don't inspect it further.
		match Window.eval("location.reload()") {
			Err(Error) => {
				dev_log!(
					"commands",
					"warn: [Native Command] Reload Window eval failed: {}",
					Error
				);
			},

			Ok(_) => {},
		}

		Ok(json!({ "success": true }))
	})
}

/// External schemes `vscode.open` sends to the OS opener instead of the editor.
/// Keep in sync with `IsExternalOpenScheme` in
/// `Track/Effect/CreateEffectForRequest/WindowUI.rs` and
/// `EditorOpenExternalSchemes` in Sky's `Bridge/InstallEditorAndOutput.ts`.
fn IsExternalVSCodeOpenScheme(Scheme:&str) -> bool {
	matches!(
		Scheme,
		"http"
			| "https"
			| "mailto"
			| "ftp"
			| "ftps"
			| "tel"
			| "callto"
			| "sms"
			| "ssh"
			| "slack"
			| "teams"
			| "zoommtg"
			| "x-github-client"
			| "github-windows"
			| "vsls"
	)
}

/// Lowercase scheme of a URI string (text before the first `:`).
fn VSCodeOpenScheme(URI:&str) -> String {
	URI.splitn(2, ':').next().unwrap_or("").trim().to_lowercase()
}

/// Maps the ext-host 0-based `position` (`EditorGroupColumn`) to Mountain's
/// 1-based view column (`-2` = `Beside`, `-1` = active group).
fn VSCodeOpenViewColumnFromPosition(Position:i64) -> Option<i64> {
	if Position >= 0 {
		Some(Position + 1)
	} else if Position == -2 {
		Some(-2)
	} else {
		None
	}
}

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
fn CommandVSCodeOpen(
	ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		use tauri::Emitter;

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
				let ViewColumn = Object
					.get("viewColumn")
					.and_then(Value::as_i64)
					.or_else(|| {
						Object
							.get("position")
							.and_then(Value::as_i64)
							.and_then(VSCodeOpenViewColumnFromPosition)
					});

				let PreserveFocus = Object
					.get("preserveFocus")
					.and_then(Value::as_bool)
					.unwrap_or(false);

				let Selection = Object
					.get("selection")
					.cloned()
					.filter(|Each| !Each.is_null());

				let Pinned = Object
					.get("pinned")
					.and_then(Value::as_bool)
					.or_else(|| {
						Object
							.get("preview")
							.and_then(Value::as_bool)
							.map(|Preview| !Preview)
					});

				(ViewColumn, PreserveFocus, Selection, Pinned)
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
												if cfg!(windows)
													&& std::path::Path::new(
														FSPath,
													)
													.is_absolute()
												{
													crate::VSCode::base::common::uri::URI::file::URL(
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

		let Scheme = VSCodeOpenScheme(&URIString);

		if IsExternalVSCodeOpenScheme(&Scheme) {
			// Routed(External): mirrors `NativeHost.OpenExternal` (registered
			// openers first, platform opener fallback).
			match crate::IPC::WindServiceHandlers::NativeHost::OpenExternal::Fn(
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

/// Extracts the quick-pick options object from the nested command argument.
///
/// `extHostQuickOpen.showWorkspaceFolderPick` calls
/// `_workbench.pickWorkspaceFolder` with `[options]`, and the MainThread
/// positional shape can wrap that once more, so unwrap arrays until an object
/// is reached.
fn PickWorkspaceFolderOptions(Argument:&Value) -> Value {
	let mut Current = Argument;

	for _ in 0..4 {
		match Current {
			Value::Array(Items) => {
				match Items.first() {
					Some(Next) => Current = Next,

					None => return json!({}),
				}
			},

			Value::Object(_) => return Current.clone(),

			_ => return json!({}),
		}
	}

	match Current {
		Value::Object(_) => Current.clone(),

		_ => json!({}),
	}
}

/// Returns the parent path of a folder URI for the quick-pick description.
fn WorkspaceFolderParent(URI:&Url) -> Option<String> {
	let Trimmed = URI.path().trim_end_matches('/');

	let (Parent, _) = Trimmed.rsplit_once('/')?;

	if Parent.is_empty() { None } else { Some(Parent.to_string()) }
}

/// Native implementation of VS Code's `_workbench.pickWorkspaceFolder`.
///
/// Reads the open folders from `ApplicationState.Workspace`, asks Sky for a
/// quick-pick selection through the shared `sky://quickpick/show`
/// request/reply channel, and returns the picked folder as
/// `{ uri: URI, name, index }`. Returns `null` when no folders are
/// open, the user cancels, or the picker fails; `extHostQuickOpen` maps that
/// to `undefined`.
fn CommandPickWorkspaceFolder(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Picking a workspace folder...");

		let Folders = RunTime
			.Environment
			.ApplicationState
			.Workspace
			.GetWorkSpaceFolders();

		if Folders.is_empty() {
			return Ok(Value::Null);
		}

		let Items:Vec<Value> = Folders
			.iter()
			.map(|Folder| {
				let mut Item = serde_json::Map::new();

				Item.insert(
					"label".to_string(),
					json!(Folder.GetDisplayName()),
				);

				// The URI is unique even when two folders share a display
				// name, so carry it as `detail` for the reply lookup below.
				Item.insert(
					"detail".to_string(),
					json!(Folder.URI.to_string()),
				);

				if let Some(Parent) = WorkspaceFolderParent(&Folder.URI) {
					Item.insert("description".to_string(), json!(Parent));
				}

				Value::Object(Item)
			})
			.collect();

		let RequestOptions = PickWorkspaceFolderOptions(&Argument);

		let PlaceHolder = RequestOptions
			.get("placeHolder")
			.or_else(|| RequestOptions.get("placeholder"))
			.or_else(|| RequestOptions.get("PlaceHolder"))
			.and_then(Value::as_str)
			.unwrap_or("Select workspace folder");

		let mut Options = serde_json::Map::new();

		Options.insert("canPickMany".to_string(), json!(false));

		Options.insert("matchOnDescription".to_string(), json!(true));

		Options.insert("placeHolder".to_string(), json!(PlaceHolder));

		if let Some(Title) = RequestOptions
			.get("title")
			.or_else(|| RequestOptions.get("Title"))
			.and_then(Value::as_str)
		{
			Options.insert("title".to_string(), json!(Title));
		}

		if let Some(IgnoreFocusOut) = RequestOptions
			.get("ignoreFocusOut")
			.or_else(|| RequestOptions.get("IgnoreFocusOut"))
			.and_then(Value::as_bool)
		{
			Options.insert("ignoreFocusOut".to_string(), json!(IgnoreFocusOut));
		}

		let Response = match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
			&RunTime.Environment,

			SkyEvent::Enum::QuickPickShow.AsStr(),

			json!({ "items": Items, "options": Value::Object(Options) }),
		)
		.await
		{
			Ok(Value) => Value,

			Err(Error) => {
				dev_log!(
					"commands",

					"warn: [Native Command] Workspace folder pick failed: \
					 {}",
					Error
				);

				return Ok(Value::Null);
			},
		};

		if Response.is_null() {
			return Ok(Value::Null);
		}

		let SelectedLabel = match &Response {
			Value::String(Label) => Some(Label.as_str()),

			Value::Object(Object) => {
				Object.get("label").and_then(Value::as_str)
			},

			_ => None,
		};

		let SelectedDetail = match &Response {
			Value::Object(Object) => {
				Object.get("detail").and_then(Value::as_str)
			},

			_ => None,
		};

		let Picked = Folders.iter().find(|Folder| {
			if let Some(Detail) = SelectedDetail {
				if Folder.URI.as_str() == Detail {
					return true;
				}
			}

			match SelectedLabel {
				Some(Label) => Folder.GetDisplayName() == Label,

				None => false,
			}
		});

		match Picked {
			Some(Folder) => {
				Ok(json!({
					"index": Folder.Index,
					"name": Folder.GetDisplayName(),
					"uri": crate::VSCode::base::common::uri::URI::parse::Fn(Folder.URI.as_str()),
				}))
			},

			None => Ok(Value::Null),
		}
	})
}

/// Validates the argument shape of a native command before its handler runs.
///
/// `CommandProvider::ExecuteCommand` calls this for every `Native` handler and
/// refuses invalid arguments with `CommandExecution` naming the command.
///
/// # Errors
///
/// Returns a message naming the command and the expected argument shape when
/// the argument does not satisfy the command's contract.
pub(crate) fn ValidateCommandParameters(
	CommandName:&str,

	Argument:&Value,
) -> Result<(), String> {
	match CommandName {
		super::Registry::ID::vscode_open | super::Registry::ID::vscode_openFolder => {
			match Argument {
				Value::String(Text) if !Text.is_empty() => Ok(()),

				Value::Object(Object) => {

					if [
						"external",

						"path",

						"scheme",

						"authority",

						"query",

						"fragment",
					]
					.iter()
					.any(|Key| {
						Object
							.get(*Key)
							.is_some_and(|Each| Each.is_string() || Each.is_null())
					}) {
						Ok(())
					} else {
						Err(format!(
							"{} requires a URI (non-empty string or URI \
							 components object with external/path/scheme)",
							CommandName
						))
					}
				},

				_ => {
					Err(format!(
						"{} requires a URI (non-empty string or URI components \
						 object)",
						CommandName
					))
				},
			}
		},

		super::Registry::ID::setContext => match Argument {
			Value::String(Key) if !Key.is_empty() => Ok(()),

			_ => {
				Err("setContext requires a non-empty string context key".to_string())
			},
		},

		super::Registry::ID::workbench_action_files_save => match Argument {
			Value::Null => Ok(()),

			Value::String(Text) if !Text.is_empty() => Ok(()),

			Value::Array(Items) => match Items.first() {
				None | Some(Value::String(_)) => Ok(()),

				_ => Err(
					"workbench.action.files.save requires a URI string argument"
						.to_string(),
				),
			},

			Value::Object(Object) => {

				if ["external", "uri", "path"]
					.iter()
					.any(|Key| Object.get(*Key).is_some_and(Value::is_string)) {
					Ok(())
				} else {
					Err(
						"workbench.action.files.save requires \
						 { external | uri | path }"
							.to_string(),
					)
				}
			},

			_ => {
				Err(
					"workbench.action.files.save requires a URI string, [uri] \
					 or { external | uri }"
						.to_string(),
				)
			},
		},

		// Parameterless native commands: any argument is ignored.
		"mountain.helloWorld"
		| "mountain.openFile"
		| super::Registry::ID::workbench_action_files_openFile
		| super::Registry::ID::editor_action_formatDocument
		| super::Registry::ID::workbench_action_reloadWindow => Ok(()),

		// Unknown/proxied commands have no local parameter contract; the
		// registry lookup decides whether a handler exists.
		_ => Ok(()),
	}
}

/// Registers the workbench-internal commands that Sky's own command service
/// owns as relay routes.
///
/// Only compiled and called where `Capability/CommandRelay` is composed: the
/// relay handler variant does not exist in a headless build. A composition
/// that supplies no relay registers nothing, so absence stays absence.
#[Rail::when("Capability/CommandRelay")]
fn RegisterWorkbenchRelayCommands(
	ApplicationState:&Arc<ApplicationState>,

	Relay:Option<&Arc<dyn super::Relay::CommandRelay>>,
) {
	let Some(Relay) = Relay else {
		return;
	};

	for Command in [
		super::Registry::ID::_workbench_action_chat_localModel_noticeAction,

		super::Registry::ID::_workbench_action_chat_localModel_readyOfferLoad,

		super::Registry::ID::_workbench_action_chat_localModel_readyOfferNotNow,

		super::Registry::ID::_workbench_action_openCopilotSurvey,

		super::Registry::ID::_workbench_open,

		super::Registry::ID::_workbench_diff,

		super::Registry::ID::_workbench_openWith,

		super::Registry::ID::_workbench_getRecentlyOpened,

		super::Registry::ID::_workbench_getUntitledDocumentId,

		super::Registry::ID::_workbench_fetchJSON,

		super::Registry::ID::_workbench_changes,

		super::Registry::ID::_workbench_openUserSettingsEditor,

		super::Registry::ID::_workbench_openMultiDiffEditor,

		super::Registry::ID::_workbench_openScmMultiDiffEditor,

		super::Registry::ID::_workbench_editSessions_actions_continueEditSession,

		super::Registry::ID::_workbench_editSessions_actions_continueEditSession_openLocalFolder,

		super::Registry::ID::_workbench_editor_configureDefaultEditor,

		super::Registry::ID::_workbench_extensions_action_cleanUpExtensionsFolder,

		super::Registry::ID::_workbench_whenAccountPolicySettled,

		super::Registry::ID::_workbench_action_openFolderSettings,

		super::Registry::ID::_workbench_revertAllDirty,

		super::Registry::ID::_workbench_addToRecentlyOpened,

		super::Registry::ID::_workbench_removeFromRecentlyOpened,

		super::Registry::ID::_workbench_captureSyntaxTokens,

		super::Registry::ID::_workbench_colorizeTextMateTokens,

		super::Registry::ID::_workbench_captureTreeSitterSyntaxTokens,
	] {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(
				Command.to_string(),

				CommandHandler::Relay(Arc::clone(Relay)),
			);
	}
}

// --- Registration Function ---

/// Registers the native commands, generated routes and explorer tree-view
/// provider with the application state.
///
/// Always returns `Ok(())`; unknown capabilities or handlers and `Refused`
/// routes are skipped.
#[Rail::gated]
pub fn RegisterNativeCommands(
	AppHandle:&AppHandle<Wry>,

	ApplicationState:&Arc<ApplicationState>,

	Relay:super::Composition::Relay,
) -> Result<(), Error_Common::Enum> {
	// --- Command Registration ---
	dev_log!("commands", "[Bootstrap] Registering native commands...");

	// Local commands (not VS Code's catalogue): authored here. The one
	// exception is `_workbench.pickWorkspaceFolder`, a VS Code catalogue id
	// implemented natively because the picker needs the workspace state and
	// the quick-pick request/reply channel.
	//
	// An extension's own commands are not listed here either - the extension
	// registers them through Cocoon's `registerCommand` and Mountain serves
	// them as `Proxied` routes. Pre-registering one would shadow the
	// extension's registration, so `mountain_routes_come_from_store` refuses
	// it by name.
	for (Command, Handler) in [
		("mountain.helloWorld", CommandHandler::Native(CommandHelloWorld)),
		("mountain.openFile", CommandHandler::Native(CommandOpenFile)),
		(
			super::Registry::ID::_workbench_pickWorkspaceFolder,
			CommandHandler::Native(CommandPickWorkspaceFolder),
		),
	] {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler);
	}

	// Workbench-internal commands are owned by Sky's own command service.
	// Register them as relay routes so extension calls get Sky's result back
	// instead of a fire-and-forget ack or `CommandNotFound`. The helper is
	// compiled only where the relay capability exists and does nothing when
	// the composition supplies no relay.
	#[Rail::when("Capability/CommandRelay")]
	let _ = RegisterWorkbenchRelayCommands(ApplicationState, Relay.as_ref());

	// VS Code commands come from Store::Route (Knowledge.redb): command ->
	// handler, owner, required capability. A route whose capability this
	// composition does not provide is not registered - absence stays absence,
	// never a fake success.
	for (Command, Handler, Capability, State) in super::Registry::Routes() {
		// `Refused` is the store's decision not to serve this command in any
		// composition; honour it rather than registering it as if routed.
		if State == "Refused" {
			continue;
		}

		if !(match Capability {
			"" => true,

			#[Rail::when("Capability/CommandRelay")]
			"CommandRelay" => Relay.is_some(),

			Other => {
				dev_log!(
					"commands",
					"[Bootstrap] route `{}` names unknown capability `{}`",
					Command,
					Other
				);

				false
			},
		}) {
			continue;
		}

		let Handler_Enum = match Handler {
			"OpenFile" => CommandHandler::Native(CommandOpenFile),

			"SaveDocument" => CommandHandler::Native(CommandSaveDocument),

			"FormatDocument" => CommandHandler::Native(CommandFormatDocument),

			"ReloadWindow" => CommandHandler::Native(CommandReloadWindow),

			#[Rail::when("Capability/CommandRelay")]
			"CloseDocument" | "OpenWalkthrough" => {
				match Relay.as_ref() {
					Some(Relay) => CommandHandler::Relay(Arc::clone(Relay)),

					None => continue,
				}
			},

			"SetContext" => CommandHandler::Native(CommandSetContext),

			"VSCodeOpen" => CommandHandler::Native(CommandVSCodeOpen),

			Other => {
				dev_log!(
					"commands",
					"[Bootstrap] route `{}` names unknown handler `{}`",
					Command,
					Other
				);

				continue;
			},
		};

		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler_Enum);
	}

	let mut CommandCount = 0usize;

	let _ = ApplicationState
		.Extension
		.Registry
		.CommandRegistry
		.scan::<String, ()>(.., |_, _| {
			CommandCount += 1;

			std::ops::ControlFlow::Continue(())
		});

	dev_log!(
		"commands",
		"[Bootstrap] {} native commands registered.",
		CommandCount
	);

	// --- Command Validation ---
	dev_log!(
		"commands",
		"[Bootstrap] Command validation runs at execution time \
		 (ValidateCommandParameters); {} native commands registered.",
		CommandCount
	);

	Ok(())
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Validate_Command_Parameters_Enforces_Argument_Shapes() {
		use crate::Command::Registry::ID;

		assert_eq!(
			ValidateCommandParameters(
				ID::vscode_open,
				&json!("file:///tmp/a.rs")
			),
			Ok(())
		);

		assert_eq!(
			ValidateCommandParameters(
				ID::vscode_open,
				&json!({ "external": "file:///tmp/a.rs" })
			),
			Ok(())
		);

		assert!(
			ValidateCommandParameters(ID::vscode_open, &json!("")).is_err()
		);

		assert!(
			ValidateCommandParameters(ID::vscode_open, &json!(null)).is_err()
		);

		assert!(
			ValidateCommandParameters(ID::vscode_open, &json!({})).is_err()
		);

		assert_eq!(
			ValidateCommandParameters(ID::setContext, &json!("inDebugMode")),
			Ok(())
		);

		assert!(ValidateCommandParameters(ID::setContext, &json!("")).is_err());

		assert!(ValidateCommandParameters(ID::setContext, &json!(42)).is_err());

		assert_eq!(
			ValidateCommandParameters(
				ID::workbench_action_files_save,
				&json!(null)
			),
			Ok(())
		);

		assert_eq!(
			ValidateCommandParameters(
				ID::workbench_action_files_save,
				&json!({ "external": "file:///tmp/a.rs" })
			),
			Ok(())
		);

		assert!(
			ValidateCommandParameters(
				ID::workbench_action_files_save,
				&json!(7)
			)
			.is_err()
		);

		assert_eq!(
			ValidateCommandParameters(
				ID::editor_action_formatDocument,
				&json!(null)
			),
			Ok(())
		);

		assert_eq!(
			ValidateCommandParameters("mountain.helloWorld", &json!({})),
			Ok(())
		);

		assert_eq!(
			ValidateCommandParameters(
				ID::_workbench_pickWorkspaceFolder,
				&json!([[{ "placeHolder": "Choose" }]])
			),
			Ok(())
		);
	}

	#[test]
	fn Pick_Workspace_Folder_Options_Unwraps_Nested_Arguments() {
		let Options = json!({ "placeHolder": "Choose a folder" });

		let Nested = json!([[Options.clone()]]);

		assert_eq!(PickWorkspaceFolderOptions(&Nested), Options);

		assert_eq!(PickWorkspaceFolderOptions(&Options), Options);

		assert_eq!(PickWorkspaceFolderOptions(&json!(null)), json!({}));

		assert_eq!(PickWorkspaceFolderOptions(&json!([[[]]])), json!({}));
	}

	#[test]
	fn Workspace_Folder_Parent_Is_The_Containing_Path() {
		assert_eq!(
			WorkspaceFolderParent(
				&Url::parse("file:///workspace/project").unwrap()
			),
			Some("/workspace".to_string())
		);

		assert_eq!(
			WorkspaceFolderParent(&Url::parse("file:///project").unwrap()),
			None
		);
	}
}
