//! # LibraryMountain::Command::Bootstrap: native command registration
//!
//! ## Contract
//!
//! - `RegisterNativeCommands(<AppHandle>, <ApplicationState>, <Relay>) ->
//!   Result<(), Error_Common::Enum>`: registers the local
//!   `mountain.helloWorld`/`mountain.openFile` handlers, the routes from
//!   `Registry::Routes()` (`Knowledge.redb`) and the explorer tree-view
//!   provider under `workbench.view.explorer`.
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
//! - Tree-view registration ignores the `insert` result; a duplicate view id
//!   overwrites silently.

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
	LanguageFeature::Registry,
	UserInterface::ShowOpenDialog,
	Workspace::ApplyEdit,
};
use serde_json::{Value, json};
use tauri::{AppHandle, WebviewWindow, Wry};
use url::Url;

use crate::{
	ApplicationState::{
		DTO::TreeViewStateDTO::TreeViewStateDTO,
		State::ApplicationState::ApplicationState,
	},
	Environment::CommandProvider::CommandHandler,
	FileSystem::Struct as FileExplorerViewProvider,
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

/// `vscode.open(uri, columnOrOptions?)` - the built-in command every
/// extension uses to jump to a file or open an external URL.
///
/// A `file:` or absolute-path URI is emitted as
/// `sky://window/showTextDocument` so Sky opens the editor; anything else is
/// opened by the platform opener (`open`, `cmd.exe /c start`, `xdg-open`),
/// mirroring `NativeHost.OpenExternal`.
fn CommandVSCodeOpen(
	ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		use tauri::Emitter;

		let URIRaw = if Argument.is_array() {
			M!(Argument |> Key(0) |> Clone |> Null)
		} else {
			Argument.clone()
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
													crate::IPC::URIComponents::FromFilePath::URL(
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

		if URIString.starts_with("file:") || URIString.starts_with('/') {
			match ApplicationHandle.emit(
				"sky://window/showTextDocument",
				json!({ "uri": URIString }),
			) {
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
		} else {
			// Fall through to platform open. Mirrors `NativeHost.OpenExternal`.

			match {
				let Eliminated:Option<(&str, Vec<String>)> =
					if cfg!(target_os = "macos") {
						Some(("open", vec![URIString.clone()]))
					} else if cfg!(target_os = "windows") {
						Some((
							"cmd.exe",
							vec![
								"/c".into(),
								"start".into(),
								String::new(),
								URIString.clone(),
							],
						))
					} else {
						Some(("xdg-open", vec![URIString.clone()]))
					};

				Eliminated
			} {
				Some((Bin, Args)) => {
					let _ =
						tokio::process::Command::new(Bin).args(&Args).spawn();
				},

				_ => {},
			}

			Ok(json!(true))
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

	// Local commands (not VS Code's catalogue): authored here.
	//
	// An extension's own commands are not listed here either - the extension
	// registers them through Cocoon's `registerCommand` and Mountain serves
	// them as `Proxied` routes. Pre-registering one would shadow the
	// extension's registration, so `mountain_routes_come_from_store` refuses
	// it by name.
	for (Command, Handler) in [
		("mountain.helloWorld", CommandHandler::Native(CommandHelloWorld)),
		("mountain.openFile", CommandHandler::Native(CommandOpenFile)),
	] {
		let _ = ApplicationState
			.Extension
			.Registry
			.CommandRegistry
			.insert(Command.to_string(), Handler);
	}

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

	// --- Tree View Provider Registration ---
	dev_log!(
		"commands",
		"[Bootstrap] Registering native tree view providers..."
	);

	let ExplorerViewID = "workbench.view.explorer".to_string();

	let _ = ApplicationState.Feature.TreeViews.ActiveTreeViews.insert(
		ExplorerViewID.clone(),
		TreeViewStateDTO {
			Badge:None,

			CanSelectMany:true,

			// This is a native provider
			Description:None,

			HasHandleDrag:false,

			HasHandleDrop:false,

			IsVisible:false,

			Message:None,

			Provider:Some(Arc::new(FileExplorerViewProvider::New(
				AppHandle.clone(),
			))),

			SideCarIdentifier:None,

			Title:Some("Explorer".to_string()),

			ViewIdentifier:ExplorerViewID,
		},
	);

	let mut TreeViewRegistry = 0usize;

	let _ = ApplicationState
		.Feature
		.TreeViews
		.ActiveTreeViews
		.scan::<String, ()>(.., |_, _| {
			TreeViewRegistry += 1;

			std::ops::ControlFlow::Continue(())
		});

	dev_log!(
		"commands",
		"[Bootstrap] {} native tree view providers registered.",
		TreeViewRegistry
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
	}
}
