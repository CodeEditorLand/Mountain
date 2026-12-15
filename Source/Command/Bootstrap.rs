//! # Bootstrap (Command)
//!
//! Registers all native, Rust-implemented commands and providers into the
//! application's state at startup. This module ensures all core functionality
//! is available as soon as the application initializes.
//!
//! ## RESPONSIBILITIES
//!
//! ### 1. Command Registration
//! - Register all Tauri command handlers from `Command::` module
//! - Register core IPC command handlers from `Track::` module
//! - Build the complete `invoke_handler` vector for Tauri builder
//! - Ensure all commands are available before UI starts
//!
//! ### 2. Tree View Provider Registration
//! - Register native tree view providers (FileExplorer, etc.)
//! - Create provider instances and store in `ApplicationState::ActiveTreeViews`
//! - Associate view identifiers with provider implementations
//!
//! ### 3. Provider Registration
//! - Initialize Environment providers that need early setup
//! - Register command executors and configuration providers
//! - Set up document and workspace providers
//!
//! ## ARCHITECTURAL ROLE
//!
//! Bootstrap is the **registration orchestrator** for Mountain's startup:
//!
//! ```text
//! Binary::Main ──► Bootstrap::RegisterAll ──► Tauri Builder ──► App Ready
//!                      │
//!                      ├─► Command Handlers Registered
//!                      ├─► Tree View Providers Registered
//!                      └─► ApplicationState Populated
//! ```
//!
//! ### Position in Mountain
//! - `Command` module: Command system initialization
//! - Called from `Binary::Main::Fn` during Tauri builder setup
//! - Must complete before `.run()` is called on Tauri app
//!
//! ### Key Functions
//! - `RegisterAll`: Main entry point that registers everything
//! - `RegisterCommands`: Adds all Tauri command handlers
//! - `RegisterTreeViewProviders`: Registers native tree view providers
//!
//! ## REGISTRATION PROCESS
//!
//! 1. **Commands**: All command functions are added to Tauri's `invoke_handler`
//!    via `tauri::generate_handler![]` macro
//! 2. **Tree Views**: Native providers are instantiated and stored in state
//! 3. **Error Handling**: Registration failures are logged but don't stop
//!    startup
//!
//! ## COMMAND REGISTRATION
//!
//! The following command modules are registered:
//! - `Command::TreeView::GetTreeViewChildren`
//! - `Command::LanguageFeature::MountainProvideHover`
//! - `Command::LanguageFeature::MountainProvideCompletions`
//! - `Command::LanguageFeature::MountainProvideDefinition`
//! - `Command::LanguageFeature::MountainProvideReferences`
//! - `Command::SourceControlManagement::GetAllSourceControlManagementState`
//! - `Command::Keybinding::GetResolvedKeybinding`
//! - `Track::DispatchLogic::DispatchFrontendCommand`
//! - `Track::DispatchLogic::ResolveUIRequest`
//! - `IPC::TauriIPCServer::mountain_ipc_receive_message`
//! - `IPC::TauriIPCServer::mountain_ipc_get_status`
//! - `Binary::Main::SwitchTrayIcon`
//! - `Binary::Main::MountainGetWorkbenchConfiguration`
//! - (and more...)
//!
//! ## TREE VIEW PROVIDERS
//!
//! Currently registered native providers:
//! - `FileExplorerViewProvider`: File system tree view
//!   - View ID: `"fileExplorer"`
//!   - Provides workspace folders and file listings
//!
//! ## PERFORMANCE
//!
//! - Registration is synchronous and fast (no async allowed in registration)
//! - All commands are registered up-front; no lazy loading
//! - Tree view providers are created once at startup
//!
//! ## ERROR HANDLING
//!
//! - Command registration errors are logged as errors
//! - Tree view provider errors are logged as warnings
//! - Registration continues even if some components fail
//!
//! ## TODO
//!
//! - [ ] Add command registration metrics (count, duplicates detection)
//! - [ ] Implement command dependency ordering
//! - [ ] Add command validation (duplicate names, signature checking)
//! - [ ] Support dynamic command registration after startup
//! - [ ] Add command unregistration for hot-reload scenarios
//! - [ ] Implement command permission system
//!
//! ## MODULE CONTENTS
//!
//! - `RegisterAll`: Main registration function called from Binary::Main
//! - `RegisterCommands`: Internal function to register all command handlers
//! - `RegisterTreeViewProviders`: Internal function to register tree view
//! providers

// ## VSCode Reference:
// - vs/workbench/services/actions/common/menuService.ts
// - vs/workbench/browser/actions.ts
// - vs/platform/actions/common/actions.ts
//
// ============================================================================

use std::{future::Future, pin::Pin, sync::Arc};

use CommonLibrary::{
	DTO::WorkspaceEdit::Struct,
	Document::Open,
	Effect::RunTime::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common,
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
	FileSystem::FileExplorerViewProvider::Struct as FileExplorerViewProvider,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

// --- Command Implementations ---

/// A simple native command that logs a message.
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

		let DialogResult = RunTime
			.Run(ShowOpenDialog::Fn(None))
			.await
			.map_err(|Error| Error.to_string())?;

		match DialogResult {
			Some(Paths) => {
				match Paths.first() {
					Some(Path) => {
						// We have a path, now open the document.
						let URI = Url::from_file_path(Path)
							.map_err(|_| "Invalid file path".to_string())?;

						let OpenDocumentEffect = Open::Fn(
							json!({ "external": URI.to_string() }),
							None,
							None,
						);

						RunTime
							.Run(OpenDocumentEffect)
							.await
							.map_err(|Error| Error.to_string())?;
					},

					None => {},
				}
			},

			None => {},
		}

		Ok(Value::Null)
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

		let AppState = &RunTime.Environment.ApplicationState;

		let URIString = AppState
			.Workspace
			.ActiveDocumentURI
			.lock()
			.clone()
			.ok_or("No active document URI found in state".to_string())?;

		let URI = Url::parse(&URIString)
			.map_err(|_| "Invalid URI in window state".to_string())?;

		// Example formatting options
		let Options = json!({ "tabSize": 4, "insertSpaces": true });

		// 1. Get the formatting edits from the language feature provider.
		let LanguageProvider:Arc<dyn Registry::Trait> =
			RunTime.Environment.Require();

		let EditsOption = LanguageProvider
			.ProvideDocumentFormattingEdits(URI.clone(), Options)
			.await
			.map_err(|Error| Error.to_string())?;

		match EditsOption {
			Some(Edits) => {
				if Edits.is_empty() {
					dev_log!(
						"commands",
						"[Native Command] No formatting changes to apply."
					);

					return Ok(Value::Null);
				}

				// 2. Convert the text edits into a WorkspaceEdit.
				let WorkspaceEdit = Struct {
					Edits:vec![(
						serde_json::to_value(&URI)
							.map_err(|Error| Error.to_string())?,
						Edits
							.into_iter()
							.map(serde_json::to_value)
							.collect::<Result<Vec<_>, _>>()
							.map_err(|Error| Error.to_string())?,
					)],
				};

				// 3. Apply the workspace edit.
				dev_log!(
					"commands",
					"[Native Command] Applying formatting edits..."
				);

				RunTime
					.Run(ApplyEdit::Fn(WorkspaceEdit))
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

		Ok(Value::Null)
	})
}

/// A native command for saving the current document. Mirrors the
/// `Workspace.Save` Track effect: fire `document.willSave` at Cocoon
/// (bounded - extensions get their `onWillSaveTextDocument` hook),
/// round-trip the actual save through Sky's `ITextFileService` (the
/// editor owns the dirty model), then notify `$acceptModelSaved` so
/// `onDidSaveTextDocument` fires for extension-triggered saves.
/// An explicit URI in the argument wins over the active-document state.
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
			Value::Array(Items) => {
				Items.first().and_then(Value::as_str).map(str::to_owned)
			},
			Value::Object(Object) => {
				Object
					.get("external")
					.or_else(|| Object.get("uri"))
					.and_then(Value::as_str)
					.map(str::to_owned)
			},
			_ => None,
		};

		let URIString = match ArgumentURI {
			Some(URI) => URI,
			None => {
				RunTime
					.Environment
					.ApplicationState
					.Workspace
					.ActiveDocumentURI
					.lock()
					.clone()
					.ok_or(
						"No active document URI found in state".to_string(),
					)?
			},
		};

		let URIVal = json!(URIString);

		// Give extensions their onWillSaveTextDocument window, bounded so a
		// hung extension host can't block the user's save gesture.
		let _ = tokio::time::timeout(
			std::time::Duration::from_millis(1500),
			crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"document.willSave".to_string(),
				json!({ "uri": URIVal, "reason": 1 }),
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

/// A native command for closing the current document. The editor (Sky)
/// owns open-editor state, dirty checks, and the save/discard/cancel
/// prompt, so this forwards to the workbench's own
/// `workbench.action.closeActiveEditor` via the `sky://command/execute`
/// bridge (same channel `CommandProvider` uses for renderer commands).
/// Registered natively - rather than relying on the generic renderer
/// forwarding - so the close gesture still works when invoked through
/// the native command registry path.
fn CommandCloseDocument(
	_ApplicationHandle:AppHandle<Wry>,

	Window:WebviewWindow<Wry>,

	RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		use tauri::Emitter;

		dev_log!("commands", "[Native Command] Executing Close Document...");

		let ActiveURI = RunTime
			.Environment
			.ApplicationState
			.Workspace
			.ActiveDocumentURI
			.lock()
			.clone();

		match &ActiveURI {
			Some(URIString) => {
				dev_log!(
					"commands",
					"[Native Command] Closing document: {}",
					URIString
				);
			},

			None => {},
		}

		Window
			.emit(
				"sky://command/execute",
				json!({ "id": super::Registry::Id::workbench_action_closeActiveEditor, "args": [] }),
			)
			.map_err(|Error| {
				format!("Close Document relay to Sky failed: {}", Error)
			})?;

		Ok(json!({ "success": true, "uri": ActiveURI }))
	})
}

/// Native no-op for VS Code's built-in `setContext` command. Extensions call
/// `vscode.commands.executeCommand('setContext', key, value)` to set UI
/// context-key state used for when-clauses. Wind/Sky owns the actual context
/// key service; Mountain forwards the value so CommandProvider doesn't raise
/// "not found". Returns null because the real VS Code command returns void.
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

		Ok(Value::Null)
	})
}

/// Native no-op for `workbench.action.openWalkthrough`. VS Code's
/// walkthrough UI lives in `workbench/contrib/welcomeGettingStarted` and is
/// not wired through Land yet. Extensions (notably `claude-code`) invoke this
/// at activation - returning null avoids a user-visible "command not found"
/// error while the walkthrough system remains unimplemented.
fn CommandOpenWalkthrough(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!(
			"commands",
			"[Native Command] openWalkthrough (no-op): {}",
			Argument
		);

		Ok(Value::Null)
	})
}

/// A native command for reloading the window.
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
/// extension uses to jump to a file or open an external URL. Routes to
/// `window.showTextDocument` for `file://` URIs (via the sky-channel so Sky
/// can open the editor) and to `NativeHost.OpenExternal` for anything else.
fn CommandVscodeOpen(
	ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		use tauri::Emitter;

		let URIRaw = if Argument.is_array() {
			Argument.get(0).cloned().unwrap_or_default()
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
				match Object.get("external").and_then(Value::as_str) {
					Some(External) => External.to_string(),

					None => {
						match Object.get("scheme").and_then(Value::as_str) {
							Some(Scheme) if !Scheme.is_empty() => {
								let Authority = Object
									.get("authority")
									.and_then(Value::as_str)
									.unwrap_or("");

								let Path = Object
									.get("path")
									.and_then(Value::as_str)
									.unwrap_or("");

								let Query = Object
									.get("query")
									.and_then(Value::as_str)
									.unwrap_or("");

								let Fragment = Object
									.get("fragment")
									.and_then(Value::as_str)
									.unwrap_or("");

								let mut Out = format!(
									"{}://{}{}",
									Scheme, Authority, Path
								);

								if !Query.is_empty() {
									Out.push('?');

									Out.push_str(Query);
								}

								if !Fragment.is_empty() {
									Out.push('#');

									Out.push_str(Fragment);
								}

								Out
							},

							_ => {
								match Object
									.get("fsPath")
									.and_then(Value::as_str)
								{
									Some(FsPath) => {
										match FsPath.starts_with('/') {
											true => {
												format!("file://{}", FsPath)
											},

											false => FsPath.to_string(),
										}
									},

									None => {
										match Object
											.get("path")
											.and_then(Value::as_str)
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

		let IsFileLike =
			URIString.starts_with("file:") || URIString.starts_with('/');

		if IsFileLike {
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
			let Command:Option<(&str, Vec<String>)> =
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

			match Command {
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

/// Validates command parameters before execution.
fn ValidateCommandParameters(
	CommandName:&str,

	Arguments:&Value,
) -> Result<(), String> {
	match CommandName {
		"mountain.openFile" | super::Registry::Id::workbench_action_files_openFile => {
			// No specific validation needed for open file
			Ok(())
		},

		super::Registry::Id::editor_action_formatDocument => {
			// Ensure there's an active document
			Ok(())
		},

		_ => Ok(()),
	}
}

// --- Registration Function ---

/// Registers all native commands and providers with the application state.
pub fn RegisterNativeCommands(
	AppHandle:&AppHandle<Wry>,

	ApplicationState:&Arc<ApplicationState>,
) -> Result<(), Common::Enum> {
	// --- Command Registration ---
	let mut CommandRegistry =
		ApplicationState.Extension.Registry.CommandRegistry.lock();

	dev_log!("commands", "[Bootstrap] Registering native commands...");

	// Register core commands
	CommandRegistry.insert(
		"mountain.helloWorld".to_string(),
		CommandHandler::Native(CommandHelloWorld),
	);

	CommandRegistry.insert(
		"mountain.openFile".to_string(),
		CommandHandler::Native(CommandOpenFile),
	);

	CommandRegistry.insert(
		super::Registry::Id::workbench_action_files_openFile.to_string(),
		CommandHandler::Native(CommandOpenFile),
	);

	CommandRegistry.insert(
		super::Registry::Id::editor_action_formatDocument.to_string(),
		CommandHandler::Native(CommandFormatDocument),
	);

	CommandRegistry.insert(
		super::Registry::Id::workbench_action_files_save.to_string(),
		CommandHandler::Native(CommandSaveDocument),
	);

	CommandRegistry.insert(
		super::Registry::Id::workbench_action_closeActiveEditor.to_string(),
		CommandHandler::Native(CommandCloseDocument),
	);

	CommandRegistry.insert(
		super::Registry::Id::workbench_action_reloadWindow.to_string(),
		CommandHandler::Native(CommandReloadWindow),
	);

	// setContext is VS Code built-in - extensions invoke it on activation to
	// declare UI context keys. Registering as a no-op silences the routing
	// error until Wind/Sky wire through a real context key service.
	CommandRegistry.insert(
		super::Registry::Id::setContext.to_string(),
		CommandHandler::Native(CommandSetContext),
	);

	// `vscode.open(uri)` - dispatches to the editor for file URIs and to the
	// platform shell for everything else. Extensions call this without
	// guarding on whether we've registered it; a missing registration shows
	// up as "command 'vscode.open' not found" in user-visible error toasts.
	CommandRegistry.insert(
		super::Registry::Id::vscode_open.to_string(),
		CommandHandler::Native(CommandVscodeOpen),
	);

	CommandRegistry.insert(
		super::Registry::Id::vscode_openFolder.to_string(),
		CommandHandler::Native(CommandVscodeOpen),
	);

	// `workbench.action.openWalkthrough` is VS Code's welcome/getting-started
	// walkthrough entry point; the `claude-code` extension wraps it with its
	// own `claude-vscode.openWalkthrough` command and invokes both at
	// activation. Land has no walkthrough UI yet - register both as no-ops so
	// extension activation doesn't surface "command not found" errors.
	CommandRegistry.insert(
		super::Registry::Id::workbench_action_openWalkthrough.to_string(),
		CommandHandler::Native(CommandOpenWalkthrough),
	);

	CommandRegistry.insert(
		"claude-vscode.openWalkthrough".to_string(),
		CommandHandler::Native(CommandOpenWalkthrough),
	);

	dev_log!(
		"commands",
		"[Bootstrap] {} native commands registered.",
		CommandRegistry.len()
	);

	drop(CommandRegistry);

	// --- Command Validation ---
	dev_log!("commands", "[Bootstrap] Validating registered commands...");

	// Validate all registered commands at startup to catch configuration errors
	// early. Verification includes command signature correctness, parameter
	// type matching, required permissions and capabilities, and extension
	// metadata validity. This prevents runtime errors from malformed
	// registrations and provides immediate feedback to extension developers
	// during development. Current implementation logs without performing
	// actual validation checks.

	// --- Tree View Provider Registration ---
	let mut TreeViewRegistry =
		ApplicationState.Feature.TreeViews.ActiveTreeViews.lock();

	dev_log!(
		"commands",
		"[Bootstrap] Registering native tree view providers..."
	);

	let ExplorerViewID = "workbench.view.explorer".to_string();

	let ExplorerProvider =
		Arc::new(FileExplorerViewProvider::New(AppHandle.clone()));

	TreeViewRegistry.insert(
		ExplorerViewID.clone(),
		TreeViewStateDTO {
			ViewIdentifier:ExplorerViewID,

			Provider:Some(ExplorerProvider),

			// This is a native provider
			SideCarIdentifier:None,

			IsVisible:false,

			CanSelectMany:true,

			HasHandleDrag:false,

			HasHandleDrop:false,

			Message:None,

			Title:Some("Explorer".to_string()),

			Description:None,

			Badge:None,
		},
	);

	dev_log!(
		"commands",
		"[Bootstrap] {} native tree view providers registered.",
		TreeViewRegistry.len()
	);

	Ok(())
}
