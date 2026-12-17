//! IPC dispatch match - the main command routing table for Wind IPC.
//!
//! This file contains the `mountain_ipc_invoke` function and all its helper
//! functions, macros, and the giant match block that routes every IPC command
//! to its handler. It was extracted from `mod.rs` to keep that file as a pure
//! module declaration registry.
//!
//! Do NOT add new dispatch arms here - extract them into subsystem atoms
//! under the appropriate `WindServiceHandlers/<Subsystem>/` directory and
//! delegate from here with `SubsystemAtom::Fn(...).await`.

// Re-export everything from the parent module so that all sibling module
// imports (Cocoon::, Configuration::, etc.) resolve correctly.
// Additional imports needed for the dispatch logic
// this file's scope so the dispatch match arms below can call
// `handle_foo(...)` unqualified. Local `use` is scoped to this file only;
// external callers must spell the full path
// (`WindServiceHandlers::Utilities::foo`).

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use CommonLibrary::{
	Command::{Executor, Executor::Trait as _},
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
	Error::Common,
	ExtensionManagement,
	ExtensionManagement::Service::Trait as _,
	FileSystem::{Reader, Writer},
	IPC::SkyEvent,
	LanguageFeature::{DTO::Position, Registry::Trait as _},
	Storage::Provider::Trait as _,
};
use Sky::ReplayEvents::Fn as SkyReplayEvents;
use TreeView::GetChildren::Fn as TreeGetChildren;
use Update::{
	ApplyUpdate::Fn as UpdateApplyUpdate,
	CheckForUpdates::Fn as UpdateCheckForUpdates,
	DownloadUpdate::Fn as UpdateDownloadUpdate,
	GetInitialState::Fn as UpdateGetInitialState,
	IsLatestVersion::Fn as UpdateIsLatestVersion,
	QuitAndInstall::Fn as UpdateQuitAndInstall,
};
use Commands::{Execute::Fn as CommandsExecute, GetAll::Fn as CommandsGetAll};
use Encryption::{Decrypt::Fn as Decrypt, Encrypt::Fn as Encrypt};
use Extensions::{
	ExtensionsGet::Fn as ExtensionsGet,
	ExtensionsGetAll::Fn as ExtensionsGetAll,
	ExtensionsGetInstalled::Fn as ExtensionsGetInstalled,
	ExtensionsIsActive::Fn as ExtensionsIsActive,
};
use FileSystem::{
	Managed::{
		FileCopy::Fn as FileCopy,
		FileDelete::Fn as FileDelete,
		FileExists::Fn as FileExists,
		FileMkdir::Fn as FileMkdir,
		FileMove::Fn as FileMove,
		FileRead::Fn as FileRead,
		FileReadBinary::Fn as FileReadBinary,
		FileReaddir::Fn as FileReaddir,
		FileStat::Fn as FileStat,
		FileWrite::Fn as FileWrite,
		FileWriteBinary::Fn as FileWriteBinary,
	},
	Native::{
		FileCloneNative::Fn as FileCloneNative,
		FileCloseFd::Fn as FileCloseFd,
		FileDeleteNative::Fn as FileDeleteNative,
		FileExistsNative::Fn as FileExistsNative,
		FileMkdirNative::Fn as FileMkdirNative,
		FileOpenFd::Fn as FileOpenFd,
		FileReadFd::Fn as FileReadFd,
		FileReadNative::Fn as FileReadNative,
		FileReaddirNative::Fn as FileReaddirNative,
		FileRealpath::Fn as FileRealpath,
		FileRenameNative::Fn as FileRenameNative,
		FileStatNative::Fn as FileStatNative,
		FileUnwatch::Fn as FileUnwatch,
		FileWatch::Fn as FileWatch,
		FileWriteFd::Fn as FileWriteFd,
		FileWriteNative::Fn as FileWriteNative,
	},
};
use NativeHost::{
	ClipboardHas::Fn as NativeHasClipboard,
	ClipboardReadBuffer::Fn as NativeReadClipboardBuffer,
	ClipboardReadFindText::Fn as NativeReadClipboardFindText,
	ClipboardReadImage::Fn as NativeReadImage,
	ClipboardReadText::Fn as NativeReadClipboardText,
	ClipboardTriggerPaste::Fn as NativeTriggerPaste,
	ClipboardWriteBuffer::Fn as NativeWriteClipboardBuffer,
	ClipboardWriteFindText::Fn as NativeWriteClipboardFindText,
	ClipboardWriteText::Fn as NativeWriteClipboardText,
	Exit::Fn as Exit,
	FindFreePort::Fn as NativeFindFreePort,
	GetColorScheme::Fn as NativeGetColorScheme,
	GetEnvironmentPaths::Fn as NativeGetEnvironmentPaths,
	InstallShellCommand::Fn as InstallShellCommand,
	IsRunningUnderARM64Translation::Fn as NativeIsRunningUnderARM64Translation,
	KillProcess::Fn as KillProcess,
	MoveItemToTrash::Fn as NativeMoveItemToTrash,
	OSProperties::Fn as NativeOSProperties,
	OSStatistics::Fn as NativeOSStatistics,
	OpenDevTools::Fn as OpenDevTools,
	OpenExternal::Fn as OpenExternal,
	PickFolder::Fn as NativePickFolder,
	Quit::Fn as Quit,
	Relaunch::Fn as Relaunch,
	Reload::Fn as Reload,
	ShowItemInFolder::Fn as ShowItemInFolder,
	ShowMessageBox::Fn as NativeShowMessageBox,
	ShowOpenDialog::Fn as NativeShowOpenDialog,
	ShowSaveDialog::Fn as NativeShowSaveDialog,
	ShowSaveDialogUI::Fn as UserInterfaceShowSaveDialog,
	ToggleDevTools::Fn as ToggleDevTools,
	UninstallShellCommand::Fn as UninstallShellCommand,
};
use Search::{
	FindFiles::Fn as SearchFindFiles,
	FindInFiles::Fn as SearchFindInFiles,
};
use UI::{
	DecorationsClear::Fn as DecorationsClear,
	DecorationsGet::Fn as DecorationsGet,
	DecorationsGetMany::Fn as DecorationsGetMany,
	DecorationsSet::Fn as DecorationsSet,
	KeybindingAdd::Fn as KeybindingAdd,
	KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
	KeybindingGetAll::Fn as KeybindingGetAll,
	KeybindingLookup::Fn as KeybindingLookup,
	KeybindingRemove::Fn as KeybindingRemove,
	KeybindingResolve::Fn as KeybindingResolve,
	ProgressBegin::Fn as ProgressBegin,
	ProgressEnd::Fn as ProgressEnd,
	ProgressReport::Fn as ProgressReport,
	QuickInputShowInputBox::Fn as QuickInputShowInputBox,
	QuickInputShowQuickPick::Fn as QuickInputShowQuickPick,
	ThemesGetActive::Fn as ThemesGetActive,
	ThemesList::Fn as ThemesList,
	ThemesSet::Fn as ThemesSet,
	WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
	WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
	WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
	WorkingCopySetDirty::Fn as WorkingCopySetDirty,
};
use Utilities::{
	ApplicationRoot::{
		Get::Fn as get_static_application_root,
		Set::Fn as set_static_application_root,
	},
	ChannelPriority::Fn as ResolveChannelPriority,
	FiddeeRoot::Fn as FiddeeRoot,
	JSONValueHelpers::{
		Fn as v_str,
		arg_bool,
		arg_bool_true,
		arg_f64,
		arg_i64,
		arg_str,
		arg_string,
		arg_string_or,
		arg_u64,
		arg_u64_or,
		arg_val,
		req_string,
	},
	MetadataEncoding::Fn as metadata_to_istat,
	PathExtraction::{Fn as extract_path_from_arg, percent_decode},
	RecentlyOpened::{
		Mutate::Fn as MutateRecentlyOpened,
		Path::Fn as RecentlyOpenedPath,
		Read::Fn as ReadRecentlyOpened,
	},
	UserdataDir::{
		Ensure::Fn as ensure_userdata_dirs,
		Get::Fn as get_userdata_base_dir,
		Set::Fn as set_userdata_base_dir,
	},
};
use Echo::Task::Priority::Enum as EchoPriority;
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use super::{
	Configuration::{
		EnvironmentGet::Fn as EnvironmentGet,
		Get::Fn as ConfigurationGet,
		Update::Fn as ConfigurationUpdate,
		Workbench::Fn as WorkbenchConfiguration,
	},
	Keybinding::Router::route as KeybindingRoute,
	Model::ModelUpdateContent::ContentReplacedEventData,
	Storage::{
		StorageDelete::Fn as StorageDelete,
		StorageGet::Fn as StorageGet,
		StorageGetItems::Fn as StorageGetItems,
		StorageKeys::Fn as StorageKeys,
		StorageSet::Fn as StorageSet,
		StorageUpdateItems::Fn as StorageUpdateItems,
	},
	Themes::Router::route as ThemesRoute,
	*,
};
use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

fn cocoon_payload(args:Vec<Value>) -> Value {
	match args.len() {
		0 => Value::Null,

		1 => args.into_iter().next().unwrap_or(Value::Null),

		_ => Value::Array(args),
	}
}

/// Dirty state to report to Cocoon for a Sky content push.
///
/// The stored document is the only record Mountain keeps of "differs from
/// disk", so the event carries that flag. A URI Mountain does not track is
/// not known to be dirty - claiming otherwise is a literal, not state.
fn ContentChangedIsDirty(
	Document:Option<
		&crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	>,
) -> bool {
	Document.map(|D| D.IsDirty).unwrap_or(false)
}

macro_rules! forward_to_cocoon {
	($tag:literal, $command:ident, $Arguments:ident) => {{
		dev_log!("ipc", "{}: {} (→ Cocoon)", $tag, $command);

		let Payload = cocoon_payload($Arguments);

		// Non-blocking check - `IsClientConnected` is a cheap read of the
		// shared connection-pool map (no RPC). When Cocoon is gone we
		// return the fallback immediately instead of paying the old
		// 3-second WaitForClientConnection that serialized boot-time RPC
		// and left dead-channel SendRequest running against a disconnected
		// endpoint.
		if crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
			Ok(crate::Vine::Client::SendRequest::Fn(
				"cocoon-main",
				$command.clone(),
				Payload,
				10_000,
			)
			.await
			.unwrap_or(Value::Null))
		} else {
			dev_log!(
				"ipc",
				"{}: Cocoon disconnected - returning Null fallback",
				$tag
			);

			Ok(Value::Null)
		}
	}};
}

/// Internal dispatcher for the single front-end Tauri command
/// `MountainIPCInvoke` (registered in `Binary/Main/Entry.rs::invoke_handler!`,
/// implemented in `Binary/IPC/InvokeCommand.rs`). The outer Tauri command
/// receives `(method: String, params: Value)`, unwraps `params` into a
/// `Vec<Value>`, then delegates here.
///
/// Is **not** a Tauri command itself - removing the previously
/// present `#[tauri::command]` attribute avoids the false impression that
/// `mountain_ipc_invoke` is reachable from the webview under its snake-case
/// name. All front-end callers (Wind, Sky, Output) must `invoke(
/// "MountainIPCInvoke", { method, params })` through `InvokeCommand::
/// MountainIPCInvoke`; this inner function is pure Rust-side plumbing.
///
/// The local parameter names (`command` / `Arguments`) are preserved for diff
/// minimality; the frontend-facing contract (`method` / `params`) lives
/// entirely in `InvokeCommand.rs`.
// Compile-time tier baselines baked by build.rs::EmitTierDefaults. Each
// dispatch arm reads the matching const and routes Mountain-native vs.
// Cocoon Node.js per the `.env.Land` (or flavor overlay) value. When a
// dev override is needed without a rebuild, the `tier_runtime!` macro
// below picks up the process env var first so a single shell export
// (`export TierStorage=Node`) flips routing immediately.
const TIER_TERMINAL:&str = env!("TierTerminal", "Mountain");

const TIER_SCM:&str = env!("TierSCM", "Mountain");

const TIER_DEBUG:&str = env!("TierDebug", "Mountain");

const TIER_LANGUAGE_FEATURES:&str = env!("TierLanguageFeatures", "Mountain");

const TIER_SEARCH:&str = env!("TierSearch", "Mountain");

const TIER_OUTPUT_CHANNEL:&str = env!("TierOutputChannel", "Mountain");

const TIER_NATIVE_HOST:&str = env!("TierNativeHost", "Mountain");

const TIER_TREE_VIEW:&str = env!("TierTreeView", "Mountain");

const TIER_STORAGE:&str = env!("TierStorage", "Mountain");

const TIER_MODEL:&str = env!("TierModel", "Mountain");

// Split from TierModel so `TierModel=Node` does not route raw file I/O
// (open/read/write/delete/stat) to Cocoon, which has no disk provider.
const TIER_FILE_SYSTEM:&str = env!("TierFileSystem", "Mountain");

const TIER_TASKS:&str = env!("TierTasks", "Node");

const TIER_AUTH:&str = env!("TierAuth", "Node");

const TIER_ENCRYPTION:&str = env!("TierEncryption", "Mountain");

const TIER_WEBSOCKET:&str = env!("TierWebSocket", "Disabled");

/// Resolved routing tier for a subsystem prefix (Routing-Schema.md
/// "Tier resolution" table).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RouteTier {
	/// Mountain-native Rust handlers (the default for most prefixes).
	Mountain,

	/// Every call in the family forwards to Cocoon (Node) - the
	/// Mountain-native arms below never match.
	Node,

	/// Mountain arms serve the commands they implement; family members
	/// with no Mountain arm defer to Cocoon via the unknown-command
	/// catch-all (same machinery as `TierIPC=NodeDeferred`).
	NodeDeferred,
}

/// Process env var wins over the compile-time baked value so a single
/// shell export (`export TierStorage=Node`) flips routing without a
/// rebuild. Unrecognised values resolve to Mountain - the safe default
/// is the native Rust path.
fn resolve_route_tier(
	BakedConst:&'static str,

	EnvironmentKey:&str,
) -> RouteTier {
	let Resolved = std::env::var(EnvironmentKey)
		.unwrap_or_else(|_| BakedConst.to_string());

	match Resolved.as_str() {
		"Node" => RouteTier::Node,

		"NodeDeferred" => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	}
}

#[inline]
fn tier_routes_to_node(BakedConst:&'static str, EnvironmentKey:&str) -> bool {
	resolve_route_tier(BakedConst, EnvironmentKey) == RouteTier::Node
}

pub async fn mountain_ipc_invoke(
	ApplicationHandle:AppHandle,

	command:String,

	Arguments:Vec<Value>,

	CorrelationID:Option<String>,
) -> Result<Value, String> {
	// Determine high-frequency status first - used to skip OTLP timing,
	// dev-logs, span emission, and PostHog capture for noisy calls.
	let IsHighFrequencyCommand = matches!(
		command.as_str(),
		"logger:log"
			| "logger:info"
			| "logger:debug"
			| "logger:trace"
			| "logger:warn"
			| "logger:error"
			| "logger:critical"
			| "logger:flush"
			| "logger:setLevel"
			| "logger:getLevel"
			| "logger:registerLogger"
			| "logger:createLogger"
			| "logger:deregisterLogger"
			| "logger:getRegisteredLoggers"
			| "logger:setVisibility"
			| "log:registerLogger"
			| "log:createLogger"
			// File system - high-frequency VS Code workbench calls
			| "file:stat"
			| "file:readFile"
			| "file:readdir"
			| "file:writeFile"
			| "file:delete"
			| "file:rename"
			| "file:realpath"
			| "file:read"
			| "file:write"
			// fd-table ops - called per-file during project open cascades
			| "file:open"
			| "file:close"
			// Auto-save intent - fires once/second per dirty file
			| "textFile:save"
			// Storage - polled constantly by VS Code services
			| "storage:getItems"
			| "storage:updateItems"
			| "storage:keys"
			// Configuration - scoped-lookup hot path
			| "configuration:lookup"
			| "configuration:inspect"
			// Themes - queried on every decoration/token change
			| "themes:getColorTheme"
			// Output/Progress - emitted in tight loops
			| "output:append"
			| "progress:report"
			// Menubar - updated on every editor/selection change
			| "menubar:updateMenubar"
			// Ack-only event stubs - zero-cost dispatch
			| "storage:onDidChangeItems"
			| "storage:logStorage"
			// Storage lifecycle Null-acks - listed in the short-circuit
			// match below; without these gate entries those arms were
			// unreachable and the calls paid full Echo dispatch
			| "storage:isUsed"
			| "storage:close"
			| "configuration:onDidChange"
			| "workspaces:onDidChangeWorkspaceFolders"
			| "workspaces:onDidChangeWorkspaceName"
			// Command registry stubs
			| "commands:registerCommand"
			| "commands:unregisterCommand"
			| "commands:onDidRegisterCommand"
			| "commands:onDidExecuteCommand"
			// Editor model + view events - per-keystroke/scroll frequency
			| "sky:model:contentChanged"
			| "sky:editor:selectionChanged"
			| "sky:editor:activeChanged"
			| "sky:editor:visibleChanged"
			| "sky:editor:tabsChanged"
			| "sky:editor:visibleRangesChanged"
			| "sky:editor:optionsChanged"
			| "sky:editor:diffInformationChanged"
			| "sky:editor:viewColumnChanged"
	);

	let OTLPStart = if IsHighFrequencyCommand {
		0
	} else {
		crate::IPC::DevLog::NowNano::Fn()
	};

	// Silence the per-call invoke log for high-frequency methods that are
	// not useful in forensic review. The workbench emits thousands of
	// `logger:log` invocations per boot (every `console.*` call inside VS
	// Code code becomes an IPC round-trip); keeping those lines only
	// expands log volume without adding signal. The actual dispatch below
	// still runs - this just skips the `[DEV:IPC] invoke:` line.

	if !IsHighFrequencyCommand {
		dev_log!("ipc", "invoke: {} args_count={}", command, Arguments.len());
	}

	// Ensure userdata directories exist on first IPC call
	ensure_userdata_dirs();

	// Get the application RunTime - deref the Tauri State into an owned Arc
	// so we can hand it to an Echo scheduler task below (State<T> isn't
	// Send across task boundaries).
	let RunTime:Arc<ApplicationRunTime> =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	// Shim interception pre-check (gated behind TierShim)
	match crate::Shim::Gate::Enabled::Fn() {
		true => {
			match crate::Shim::SwallowMap::should_swallow(&command) {
				true => {
					let target =
						crate::Shim::SwallowMap::redirect_target(&command);

					match target {
						crate::Shim::SwallowMap::RedirectTarget::Mountain => {
							// Handle directly in Rust - bypass Cocoon gRPC
							match crate::Shim::NativeBus::handle(
								&ApplicationHandle,
								&command,
								&Arguments,
							)
							.await
							{
								Ok(result) => return Ok(result),

								Err(e) => {
									dev_log!(
										"shim",
										"NativeBus error for {}: {}",
										command,
										e
									);

									return Ok(Value::Null);
								},
							}
						},

						crate::Shim::SwallowMap::RedirectTarget::None => {
							// Discard silently
							return Ok(Value::Null);
						},

						_ => {
							// Passthrough - fall through to original dispatch
						},
					}
				},

				false => {},
			}
		},

		false => {},
	}

	// Short-circuit known no-op commands BEFORE Echo scheduler submission
	// to avoid oneshot channel allocation, String clone, and scheduler
	// overhead for calls that return Ok(Value::Null) unconditionally.
	// These account for the bulk of high-frequency IPC traffic (logger,
	// file watch, storage events, command registration).
	if IsHighFrequencyCommand {
		match command.as_str() {

			// Logger: forward error/warn/critical to dev_log; drop the rest.
			// `logger:log` (info/debug/trace) fires thousands of times per boot
			// from VS Code console.* calls - we gate those to `vscode-log`
			// which is opt-in. Errors and warnings are always surfaced.
			"logger:error" | "logger:critical" => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[ERROR] {}", Message),

					true => {},
				}

				return Ok(Value::Null);
				},

				"logger:warn" => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[WARN] {}", Message),

					true => {},
				}

				return Ok(Value::Null);
			},

			"logger:log" | "logger:info" | "logger:debug" | "logger:trace"
			| "logger:flush" | "logger:setLevel"
			| "logger:createLogger" | "logger:registerLogger"
			| "logger:deregisterLogger" | "logger:getRegisteredLoggers"
			| "logger:setVisibility"
			// Legacy log-service stubs: VS Code 1.87+ calls `log:registerLogger`
			// / `log:createLogger` (short prefix) in addition to the `logger:*`
			// family. Both are registered in Channel.rs so the "registered but no
			// dispatch arm" error fired on every boot. Stub-ack here alongside the
			// logger:* group.
			| "log:registerLogger" | "log:createLogger"
			// Command registry stubs: side effects handled via gRPC
			| "commands:registerCommand" | "commands:unregisterCommand"
			| "commands:onDidRegisterCommand" | "commands:onDidExecuteCommand"
			// Configuration event stub
			| "configuration:onDidChange"
			// Workspace event stubs: change delivery via Tauri events
			| "workspaces:onDidChangeWorkspaceFolders"
			| "workspaces:onDidChangeWorkspaceName" => {

				return Ok(Value::Null);
			},

			// Storage event + lifecycle Null-acks (storage:optimize
			// excluded - it must flush pending writes). Tier-guarded:
			// under `TierStorage=Node` the storage backing lives in
			// Cocoon, and `close`/`isUsed` carry real lifecycle
			// semantics there - fall through to the Echo path so the
			// family gate forwards them instead of swallowing the ack.
			"storage:onDidChangeItems" | "storage:logStorage"
			| "storage:isUsed" | "storage:close"
				if !tier_routes_to_node(TIER_STORAGE, "TierStorage") => {

				// Emit `sky://storage/changed` so Wind's listen() bridge
				// receives storage events for reactive consumers.
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				return Ok(Value::Null);
			},

			// Menubar: acknowledged with atomic counter in the Echo path,
			// but fast-path here to save scheduler overhead per call.
			"menubar:updateMenubar" => {

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				static MENUBAR_CALLS_FAST:AtomicU64 = AtomicU64::new(0);

				let N = MENUBAR_CALLS_FAST.fetch_add(1, AO::Relaxed) + 1;

				match (N == 1) || (N % 100 == 0) {
					true => dev_log!("menubar", "menubar:updateMenubar (fast-path call #{})", N),

					false => {},
				}

				return Ok(Value::Null);
			},

			_ => {}, // fall through to Echo dispatch for real work
		}
	}

	// Tag the pending IPC with its priority lane and submit the entire
	// Tags match the route prefix: vfs, config, storage, extensions,
	// terminal, output, textfile, notification, progress, quickinput,
	// workspaces, themes, search, decorations, workingcopy, keybinding,
	// lifecycle, label, model, history, commands, nativehost, window,
	// exthost, encryption, menubar, update, url, grpc.
	// Activate: Trace=all   or   Trace=vfs,ipc,config
	//
	// Atom O1 + O3: every invoke flows through `SubmitToEcho` below so the
	// Echo work-stealing scheduler picks a lane based on `Channel::Priority()`.
	// The dispatch match still runs inline - Echo's real value is queuing
	// decisions under load, not moving a single future across threads. This
	// keeps the 4900-line match legible while guaranteeing every inbound
	// IPC hits the scheduler's priority machinery on its way out.
	// =========================================================================

	// Tag the pending IPC with its priority lane and submit the entire
	// dispatch future to Echo. Results flow back through a oneshot channel
	// so the Tauri caller still awaits a plain `Result<Value, String>`.
	// Cancellation admission. `CorrelationID` is the id the sender stamped on
	// the invoke; the `Cancel` envelope names the same id. The gate refuses a
	// request the envelope already tombstoned, and registers the rest so the
	// dispatch task can stop at its first boundary and a handler can bind its
	// internal id (see `IPC::Cancellation`). The high-frequency stubs above
	// return before this point: they have no tail to cancel, and registering
	// thousands of `logger:log` calls per boot would churn the table for
	// nothing.
	let Cancellation = crate::IPC::Cancellation::Admit(
		&ApplicationHandle,
		CorrelationID.as_deref(),
		&command,
	);

	if Cancellation.Refused {
		return Err("IPC request was cancelled before dispatch".to_string());
	}

	let DispatchCorrelation = Cancellation.CorrelationID.clone();

	let DispatchToken = Cancellation.Token.clone();

	let DispatchLogCorrelation = DispatchCorrelation.clone();

	let CommandPriority = ResolveChannelPriority(&command);

	let Scheduler = RunTime.Scheduler.clone();

	let (ResultSender, ResultReceiver) =
		tokio::sync::oneshot::channel::<Result<Value, String>>();

	let DispatchAppHandle = ApplicationHandle.clone();

	let DispatchRuntime = RunTime.clone();

	let DispatchCommand = command.clone();

	let DispatchArgs = Arguments;

	// Bound to a name so the cancellation scope can wrap it without
	// re-indenting the match below.
	let DispatchFuture = async move {
		let ApplicationHandle = DispatchAppHandle;

		let RunTime = DispatchRuntime;

		let command = DispatchCommand;

		let Arguments = DispatchArgs;

		// First cancellation boundary: a `Cancel` that arrived while the
		// task sat in the scheduler queue stops the work before the match
		// runs. Everything admitted after this point is a genuine
		// mid-flight cancel, which only a family with its own stop verb
		// can act on.
		if crate::IPC::Cancellation::IsCancelled(&DispatchToken) {
			dev_log!(
				"ipc",
				"invoke: {} cancelled before the handler started (id={:?})",
				command,
				DispatchLogCorrelation
			);

			let _ = ResultSender.send(Err("IPC request was cancelled before \
			                               the handler started"
				.to_string()));

			return;
		}

		// Defined here (not at module level) so macro hygiene resolves
		// `RunTime`, `ApplicationHandle`, and `command` from this scope.
		macro_rules! call {
			(rt, $tag:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", command);

				$Fn(RunTime.clone(), $Arguments).await
			}};

			(rt, $tag:literal, $Fn:path) => {{
				dev_log!($tag, "{}", command);

				$Fn(RunTime.clone()).await
			}};

			(rt, $tag:literal, $msg:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, $msg);

				$Fn(RunTime.clone(), $Arguments).await
			}};

			(rt, $tag:literal, $msg:literal, $Fn:path) => {{
				dev_log!($tag, $msg);

				$Fn(RunTime.clone()).await
			}};

			(app, $tag:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", command);

				$Fn(ApplicationHandle.clone(), $Arguments).await
			}};

			(app, $tag:literal, $msg:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, $msg);

				$Fn(ApplicationHandle.clone(), $Arguments).await
			}};

			(app, $tag:literal, $msg:literal, $Fn:path) => {{
				dev_log!($tag, $msg);

				$Fn(ApplicationHandle.clone()).await
			}};
		}

		let MatchResult = match command.as_str() {
			// =============================================================
			// Tier gates - one prefix guard per subsystem family, evaluated
			// BEFORE any Mountain-native arm so `Tier<Family>=Node` cleanly
			// reroutes the whole family to Cocoon (Routing-Schema.md "Tier
			// resolution" table; keep that file in lockstep). Defaults are
			// Mountain (Rust-native); tasks/auth default Node so their
			// gates route to Cocoon out of the box. `NodeDeferred` keeps the
			// Mountain arms and lets unimplemented family members defer to
			// Cocoon via the unknown-command catch-all. The storage and
			// git gates live with their family arms (predate this block);
			// same semantics. Guard cost is one short `starts_with` per
			// family per call - nanoseconds, even on the file:* hot path.
			// =============================================================
			_ if (command.starts_with("terminal:")
				|| command.starts_with("localPty:"))
				&& tier_routes_to_node(TIER_TERMINAL, "TierTerminal") =>
			{
				forward_to_cocoon!("terminal", command, Arguments)
			},

			_ if command.starts_with("output:")
				&& tier_routes_to_node(
					TIER_OUTPUT_CHANNEL,
					"TierOutputChannel",
				) =>
			{
				forward_to_cocoon!("output", command, Arguments)
			},

			_ if command.starts_with("search:")
				&& tier_routes_to_node(TIER_SEARCH, "TierSearch") =>
			{
				forward_to_cocoon!("search", command, Arguments)
			},

			_ if (command.starts_with("tree:")
				|| command.starts_with("tree."))
				&& tier_routes_to_node(TIER_TREE_VIEW, "TierTreeView") =>
			{
				forward_to_cocoon!("tree", command, Arguments)
			},

			// `file:*` has its own gate (`TierFileSystem`) - routing raw file
			// I/O to Cocoon would break disk access since Cocoon has no
			// disk provider. Keep `model:` / `textFile:` under `TierModel`.
			_ if command.starts_with("file:")
				&& tier_routes_to_node(TIER_FILE_SYSTEM, "TierFileSystem") =>
			{
				forward_to_cocoon!("file", command, Arguments)
			},

			_ if (command.starts_with("model:")
				|| command.starts_with("textFile:"))
				&& tier_routes_to_node(TIER_MODEL, "TierModel") =>
			{
				forward_to_cocoon!("model", command, Arguments)
			},

			_ if (command.starts_with("language:")
				|| command.starts_with("languages:"))
				&& tier_routes_to_node(
					TIER_LANGUAGE_FEATURES,
					"TierLanguageFeatures",
				) =>
			{
				forward_to_cocoon!("language", command, Arguments)
			},

			_ if (command.starts_with("debug:")
				|| command.starts_with("extensionhostdebugservice:")
				|| command.starts_with("extensionHostStarter:"))
				&& tier_routes_to_node(TIER_DEBUG, "TierDebug") =>
			{
				forward_to_cocoon!("debug", command, Arguments)
			},

			_ if command.starts_with("tasks:")
				&& tier_routes_to_node(TIER_TASKS, "TierTasks") =>
			{
				forward_to_cocoon!("tasks", command, Arguments)
			},

			_ if command.starts_with("auth:")
				&& tier_routes_to_node(TIER_AUTH, "TierAuth") =>
			{
				forward_to_cocoon!("auth", command, Arguments)
			},

			_ if command.starts_with("encryption:")
				&& tier_routes_to_node(TIER_ENCRYPTION, "TierEncryption") =>
			{
				forward_to_cocoon!("encryption", command, Arguments)
			},

			// nativeHost:* to Node only makes sense for the few methods a
			// headless Cocoon can serve (env paths, proxy resolution);
			// window/clipboard/dialog calls will Null out. The gate exists
			// for parity with the Wind-side table - default stays Mountain.
			_ if command.starts_with("nativeHost:")
				&& tier_routes_to_node(TIER_NATIVE_HOST, "TierNativeHost") =>
			{
				forward_to_cocoon!("nativeHost", command, Arguments)
			},

			_ if command.starts_with("storage:")
				&& tier_routes_to_node(TIER_STORAGE, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			_ if command.starts_with("git:")
				&& tier_routes_to_node(TIER_SCM, "TierSCM") =>
			{
				forward_to_cocoon!("scm", command, Arguments)
			},

			// Configuration commands. VS Code's stock
			// `ConfigurationService` channel calls `getValue` /
			// `updateValue`; Mountain's native Effect-TS layer calls
			// `get` / `update`. Alias both to the same handler so
			// traffic from either rail lands in the same place.
			"configuration:get" | "configuration:getValue" => {
				call!(rt, "config", ConfigurationGet, Arguments)
			},

			"configuration:update" | "configuration:updateValue" => {
				let UpdateResult =
					call!(rt, "config", ConfigurationUpdate, Arguments);

				// On successful update, broadcast the change to Sky so
				// the workbench theme/settings UI reflects the new value
				// without a full reload.
				match UpdateResult.is_ok() {
					true => {
						let _ = ApplicationHandle.emit(
							"sky://configuration/changed",
							serde_json::json!({}),
						);
					},

					false => {},
				}

				UpdateResult
			},

			// `ConfigurationService` listens for `onDidChange` from
			// the channel on the binary IPC rail. Mountain broadcasts
			// config changes via a Tauri event directly; ack the
			// channel-listen with Null so the ChannelClient doesn't
			// leak a pending promise.
			"configuration:onDidChange" => Ok(Value::Null),

			// `configuration:lookup` is VS Code's
			// `IConfigurationService.getValue(key)` called from the
			// workbench's `ConfigurationService` singleton. Wire shape is
			// identical to `configuration:get`; alias so both rails resolve
			// the same underlying value.
			"configuration:lookup" => {
				call!(
					rt,
					"config",
					"configuration:lookup (→ get)",
					ConfigurationGet,
					Arguments
				)
			},

			// `configuration:inspect` is `IConfigurationService.inspect(key)`.
			// VS Code destructures `{ value, defaultValue, userValue,
			// workspaceValue, workspaceFolderValue, memoryValue }` from
			// the result. `InspectConfigurationValue` reads each scope
			// individually (default extensions, user settings.json,
			// workspace settings.json) so the Settings UI can show which
			// scope is overriding a given key.
			"configuration:inspect" => {
				dev_log!("config", "configuration:inspect");

				let Key = arg_string(&Arguments, 0);

				let Inspector:Arc<
					dyn CommonLibrary::Configuration::Inspector::Trait,
				> = RunTime.Environment.Require();

				match Inspector
					.InspectConfigurationValue(
						Key.clone(),
						Overrides::Struct::default(),
					)
					.await
				{
					Ok(Some(Result)) => {
						Ok(json!({
							"value": Result.EffectiveValue,
							"defaultValue": Result.DefaultValue,
							"userValue": Result.UserValue,
							"workspaceValue": Result.WorkSpaceValue,
							"workspaceFolderValue": Result.WorkSpaceFolderValue,
							"memoryValue": Result.MemoryValue,
						}))
					},

					Ok(None) => {
						// Key not found in any scope - fall back to merged
						// value so the Settings
						// UI gets `undefined` rather than crashing.
						let Fallback =
							ConfigurationGet(RunTime.clone(), Arguments)
								.await
								.unwrap_or(Value::Null);

						Ok(json!({
							"value": Fallback,
							"defaultValue": Fallback,
							"userValue": Value::Null,
							"workspaceValue": Value::Null,
							"workspaceFolderValue": Value::Null,
							"memoryValue": Value::Null,
						}))
					},

					Err(Error) => {
						dev_log!(
							"config",
							"warn: configuration:inspect error for '{}': {}",
							Key,
							Error
						);

						Ok(json!({
							"value": Value::Null,
							"defaultValue": Value::Null,
							"userValue": Value::Null,
							"workspaceValue": Value::Null,
							"workspaceFolderValue": Value::Null,
							"memoryValue": Value::Null,
						}))
					},
				}
			},

			// Logger commands - all logger:* are high-frequency and handled in
			// the fast-path short-circuit above. These Echo arms are only
			// reached if IS_HIGH_FREQUENCY detection changes; they provide the
			// same dev_log output as the fast-path for safety.
			"logger:log" | "logger:warn" | "logger:error" | "logger:info"
			| "logger:debug" | "logger:trace" => {
				let Level = command.trim_start_matches("logger:");

				let Message = match Arguments.len() >= 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(1)
							.filter_map(|V| {
								V.as_str()
									.map(str::to_owned)
									.or_else(|| serde_json::to_string(V).ok())
							})
							.collect();

						Tail.join(" ")
					},

					false => {
						M!(Arguments
							.first()
							.and_then(|V| V.as_str().map(str::to_owned))
							|> Default)
					},
				};

				match Message.is_empty() {
					false => {
						match Level {
							"error" | "critical" => {
								dev_log!("vscode-log", "[ERROR] {}", Message)
							},

							"warn" => {
								dev_log!("vscode-log", "[WARN] {}", Message)
							},

							_ => dev_log!("vscode-log", "{}", Message),
						}
					},

					true => {},
				}

				Ok(Value::Null)
			},

			"logger:flush"
			| "logger:setLevel"
			| "logger:createLogger"
			| "logger:registerLogger"
			| "logger:deregisterLogger"
			| "logger:setVisibility" => Ok(Value::Null),

			// `logger:getLevel` - VS Code expects a numeric LogLevel enum.
			// Mapping: Trace=0, Debug=1, Info=2, Warning=3, Error=4, Critical=5
			"logger:getLevel" => Ok(json!(log::max_level() as u32)),

			// Return an empty array so the VS Code Output view can
			// iterate the result without crashing on null.
			"logger:getRegisteredLoggers" => Ok(json!([])),

			// File system commands - use native handlers with URI support.
			//
			// The primary names (`file:read`, `file:write`, `file:move`)
			// match Mountain's original dispatch table and are what
			// Wind's Effect-TS layer calls. VS Code's
			// `DiskFileSystemProviderClient` (reached through the
			// binary IPC bridge in Output/IPCRendererShim) uses the
			// stock channel-client method names `readFile`,
			// `writeFile`, `rename`; aliasing them here keeps both
			// rails pointing at the same handler without duplicating
			// logic or introducing a per-caller translation table.
			// `read`/`write` are OVERLOADED: the fd-based stream path
			// (`DiskFileSystemProviderClient.read/write` - behind every
			// editor file open via `readFileStream` and every streamed
			// save) sends a NUMERIC fd as the first argument, while the
			// legacy whole-file form sends a URI/path. Dispatch on the
			// argument shape; routing fd calls into FileReadNative made
			// PathExtraction reject the number and every editor open
			// land in `workbench.editors.errorEditor`.
			"file:read" if Arguments.first().is_some_and(Value::is_number) => {
				FileReadFd(Arguments).await
			},

			"file:read" | "file:readFile" => FileReadNative(Arguments).await,

			"file:write" if Arguments.first().is_some_and(Value::is_number) => {
				FileWriteFd(Arguments).await
			},

			"file:write" | "file:writeFile" => FileWriteNative(Arguments).await,

			"file:stat" => FileStatNative(Arguments).await,

			"file:exists" => FileExistsNative(Arguments).await,

			"file:delete" => FileDeleteNative(Arguments).await,

			"file:copy" => FileCloneNative(Arguments).await,

			"file:move" | "file:rename" => FileRenameNative(Arguments).await,

			"file:mkdir" => FileMkdirNative(Arguments).await,

			"file:readdir" => FileReaddirNative(Arguments).await,

			"file:readBinary" => {
				FileReadBinary(RunTime.clone(), Arguments).await
			},

			"file:writeBinary" => {
				FileWriteBinary(RunTime.clone(), Arguments).await
			},

			// File watcher channel methods - `DiskFileSystemProvider`
			// opens `watch` / `unwatch` channel calls to receive
			"file:watch" => FileWatch(RunTime.clone(), Arguments).await,

			"file:unwatch" => FileUnwatch(RunTime.clone(), Arguments).await,

			// Storage commands. VS Code's
			// `ApplicationStorageDatabaseClient` channel methods are
			// `getItems` / `updateItems` / `optimize` / `close` /
			// `isUsed`; the shorter `storage:get` / `storage:set` are
			// Mountain-native conveniences. All route through the
			// same ApplicationState storage backing.
			//
			// TierStorage gate: `TierStorage=Node` forwards every
			// storage:* call to Cocoon (vscode.ExtensionContext's
			// globalState/workspaceState lives there too). Default
			// is Mountain - ApplicationState in-memory map with the
			// MementoLoader crash-safe boot hydration and the
			// debounced disk writer.
			"storage:get"
			| "storage:set"
			| "storage:getItems"
			| "storage:updateItems"
			| "storage:optimize"
			| "storage:isUsed"
			| "storage:close"
			| "storage:delete"
			| "storage:keys"
			| "storage:onDidChangeItems"
			| "storage:logStorage"
				if tier_routes_to_node(TIER_STORAGE, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			"storage:get" => StorageGet(RunTime.clone(), Arguments).await,

			"storage:set" => StorageSet(RunTime.clone(), Arguments).await,

			// Workbench services poll this on every theme / scope
			// change; suppress the bare banner and rely on the IPC
			// `invoke:`/`done:` summary for volume + latency.
			"storage:getItems" => {
				call!(
					rt,
					"storage-verbose",
					"storage:getItems",
					StorageGetItems,
					Arguments
				)
			},

			"storage:updateItems" => {
				call!(
					rt,
					"storage-verbose",
					"storage:updateItems",
					StorageUpdateItems,
					Arguments
				)
			},

			"storage:optimize" => {
				// Flush pending debounced writes for both scopes
				// immediately. VS Code calls this
				// before workspace close and hot-reload to
				// ensure state is fully persisted without waiting for the
				// 100 ms debounce window. The call
				// carries no scope argument, so global
				// and workspace stores flush together - a partial flush
				// could persist one scope while losing
				// in-flight writes to the other.
				dev_log!("storage", "storage:optimize → flush");

				let GlobalPath = Some(
					(*RunTime
						.Environment
						.ApplicationState
						.GlobalMementoPath
						.lock())
					.clone(),
				);

				let WorkSpacePath = (*RunTime
					.Environment
					.ApplicationState
					.WorkSpaceMementoPath
					.lock())
				.clone();

				let GlobalData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetGlobalMemento();

				let WorkSpaceData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetWorkSpaceMemento();

				crate::Environment::StorageProvider::FlushPendingWrites(
					GlobalPath,
					WorkSpacePath,
					GlobalData,
					WorkSpaceData,
				)
				.await;

				Ok(Value::Null)
			},

			"storage:isUsed" => {
				dev_log!("storage", "storage:isUsed");

				Ok(Value::Null)
			},

			"storage:close" => {
				dev_log!("storage", "storage:close");

				Ok(Value::Null)
			},

			// Stock VS Code exposes `onDidChangeItems` as a channel
			// event. Ack the listen-request; real change delivery is
			// via Tauri event elsewhere.
			"storage:onDidChangeItems" | "storage:logStorage" => {
				dev_log!("storage-verbose", "{} (stub-ack)", command);

				Ok(Value::Null)
			},

			// Environment commands
			"environment:get" => {
				call!(
					rt,
					"config",
					"environment:get",
					EnvironmentGet,
					Arguments
				)
			},

			// `env:asExternalUri` / `env:resolveExternalUri` - VS Code resolves
			// extension-provided URIs through these before opening them
			// externally or embedding them in webviews. VS Code's
			// `URI.revive()` destructures URIComponents: { scheme, authority,
			// path, query, fragment }.
			"env:asExternalUri" | "env:resolveExternalUri" => {
				let URIStr = arg_string(&Arguments, 0);

				// Parse the URI into its components so VS Code can
				// reconstruct the URI object without
				// undefined fields. A malformed URI falls back to the
				// empty file URI; only a literal that cannot parse at all
				// is refused.
				match URIStr
					.parse::<url::Url>()
					.or_else(|_| url::Url::parse("file:///"))
				{
					Ok(Parsed) => {
						Ok(serde_json::json!({
							"scheme": Parsed.scheme(),
							"authority": Parsed.authority(),
							"path": Parsed.path(),
							"query": Parsed.query().unwrap_or(""),
							"fragment": Parsed.fragment().unwrap_or(""),
							"uri": URIStr,
						}))
					},

					Err(Why) => {
						Err(format!("invalid URI: {} ({})", URIStr, Why))
					},
				}
			},

			// Native host commands
			"native:showItemInFolder" => {
				ShowItemInFolder(RunTime.clone(), Arguments).await
			},

			"native:openExternal" => {
				OpenExternal(RunTime.clone(), Arguments).await
			},

			// Workbench commands
			"workbench:getConfiguration" => {
				WorkbenchConfiguration(RunTime.clone(), Arguments).await
			},

			// Diagnostic: webview → Mountain dev-log bridge.
			// First arg is a tag ("boot", "extService", ...), second is the
			// message, rest are optional structured fields we stringify.
			// Atom H1c: added so workbench.js can surface diagnostic state
			// into the same Mountain.dev.log that carries Rust-side events.
			"diagnostic:log" => {
				let Tag = arg_string_or(&Arguments, 0, "webview");

				let Message = arg_string(&Arguments, 1);

				let Extras = match Arguments.len() > 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(2)
							.map(|V| {
								let S = M!(serde_json::to_string(V) |> Default);

								// Char-aware truncation - JSON-encoded
								// values may
								// embed multi-byte UTF-8 (extension names,
								// repo
								// paths with non-ASCII, debug payloads).
								// Slicing
								// at a fixed byte offset can land
								// mid-codepoint
								// and panic the tokio worker.
								match S.len() > 240 {
									true => {
										let CutAt = S
											.char_indices()
											.map(|(Index, _)| Index)
											.take_while(|Index| *Index <= 240)
											.last()
											.unwrap_or(0);

										format!("{}...", &S[..CutAt])
									},
									false => S,
								}
							})
							.collect();

						format!(" {}", Tail.join(" "))
					},

					false => String::new(),
				};

				dev_log!("diagnostic", "[{}] {}{}", Tag, Message, Extras);

				Ok(Value::Null)
			},

			// P1.15: diagnostic:getBootMarks - read performance.mark
			// entries from the webview so the diagnostic dashboard can
			// surface boot-phase timings (land:*, TTFB, DOMContentLoaded,
			// etc.) alongside the Rust-side Mountain.dev.log stream.
			"diagnostic:getBootMarks" => {
				// TODO: Tauri's `Window.eval()` is fire-and-forget (returns
				// `()`), not a sync read of the JS
				// runtime. To collect the actual
				// performance marks, this needs a webview IPC round-trip
				// (emit → Sky listener → oneshot response) or a Tauri
				// command with `tauri::Window::eval`
				// paired with a `listen` event.
				// Return the shape so callers don't crash iterating null.
				dev_log!(
					"diagnostic",
					"getBootMarks (stub - eval() is async, needs IPC \
					 round-trip)"
				);

				Ok(Value::Array(vec![]))
			},

			// Command registry commands. Stock VS Code
			// `MainThreadCommands` / `CommandService` channel methods
			// are `executeCommand` and `getCommands`; Mountain's
			// Effect-TS rail uses `execute` / `getAll`. Alias both.
			"commands:execute" | "commands:executeCommand" => {
				CommandsExecute(RunTime.clone(), Arguments).await
			},

			"commands:getAll" | "commands:getCommands" => {
				call!(rt, "commands", CommandsGetAll)
			},

			// Register/unregister from a side-car channel perspective
			// is a no-op: Cocoon sends `$registerCommand` via gRPC
			// (handled elsewhere). Ack Null so the workbench side
			// doesn't hang on a promise.
			"commands:registerCommand"
			| "commands:unregisterCommand"
			| "commands:onDidRegisterCommand"
			| "commands:onDidExecuteCommand" => Ok(Value::Null),

			// Extension host commands - routed through ExtensionsRouter
			command if command.starts_with("extensions:") => {
				Extensions::ExtensionsRouter::route(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Terminal commands - routed through TerminalRouter
			command
				if command.starts_with("terminal:")
					|| command.starts_with("localPty:") =>
			{
				Terminal::TerminalRouter::route(
					RunTime.clone(),
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Output channel commands - routed through OutputRouter
			command if command.starts_with("output:") => {
				Output::OutputRouter::route(
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Text model + textFile commands - routed through ModelRouter
			command
				if command.starts_with("textFile:")
					|| command.starts_with("model:")
					|| command.starts_with("text:")
					|| command == "workspace:openTextDocument" =>
			{
				Model::ModelRouter::route(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Storage commands (additional)
			"storage:delete" => {
				call!(rt, "storage", "storage:delete", StorageDelete, Arguments)
			},

			"storage:keys" => call!(rt, "storage", "storage:keys", StorageKeys),

			// Progress commands
			"progress:begin" => {
				call!(
					app,
					"progress",
					"progress:begin",
					ProgressBegin,
					Arguments
				)
			},

			"progress:report" => {
				call!(
					app,
					"progress",
					"progress:report",
					ProgressReport,
					Arguments
				)
			},

			"progress:end" => {
				call!(app, "progress", "progress:end", ProgressEnd, Arguments)
			},

			// QuickInput commands
			"quickInput:showQuickPick" => {
				call!(
					rt,
					"quickinput",
					"quickInput:showQuickPick",
					QuickInputShowQuickPick,
					Arguments
				)
			},

			"quickInput:showInputBox" => {
				call!(
					rt,
					"quickinput",
					"quickInput:showInputBox",
					QuickInputShowInputBox,
					Arguments
				)
			},

			// Workspaces commands - routed through WorkSpacesRouter
			command if command.starts_with("workspaces:") => {
				Workspaces::WorkSpacesRouter::route(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Extension host commands - routed through ExtensionHostRouter
			command
				if command.starts_with("extensionHostStarter:")
					|| command.starts_with("extensionhostdebugservice:")
					|| command == "cocoon:extensionHostMessage" =>
			{
				ExtensionHost::ExtensionHostRouter::route(
					RunTime.clone(),
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Themes commands - routed through ThemesRouter
			command if command.starts_with("themes:") => {
				ThemesRoute(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Search commands. Stock VS Code `SearchService` channel
			// uses `textSearch` / `fileSearch`; Mountain's Effect-TS
			// rail uses `findInFiles` / `findFiles`. Alias both.
			command if command.starts_with("search:") => {
				Search::SearchRouter::route(
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Decorations commands
			"decorations:get" => {
				call!(
					rt,
					"decorations",
					"decorations:get",
					DecorationsGet,
					Arguments
				)
			},

			"decorations:getMany" => {
				call!(
					rt,
					"decorations",
					"decorations:getMany",
					DecorationsGetMany,
					Arguments
				)
			},

			"decorations:set" => {
				call!(
					rt,
					"decorations",
					"decorations:set",
					DecorationsSet,
					Arguments
				)
			},

			"decorations:clear" => {
				call!(
					rt,
					"decorations",
					"decorations:clear",
					DecorationsClear,
					Arguments
				)
			},

			// WorkingCopy commands
			"workingCopy:isDirty" => {
				call!(
					rt,
					"workingcopy",
					"workingCopy:isDirty",
					WorkingCopyIsDirty,
					Arguments
				)
			},

			"workingCopy:setDirty" => {
				call!(
					rt,
					"workingcopy",
					"workingCopy:setDirty",
					WorkingCopySetDirty,
					Arguments
				)
			},

			"workingCopy:getAllDirty" => {
				call!(
					rt,
					"workingcopy",
					"workingCopy:getAllDirty",
					WorkingCopyGetAllDirty
				)
			},

			"workingCopy:getDirtyCount" => {
				call!(
					rt,
					"workingcopy",
					"workingCopy:getDirtyCount",
					WorkingCopyGetDirtyCount
				)
			},

			// Keybinding commands - routed through KeybindingRouter
			command if command.starts_with("keybinding:") => {
				KeybindingRoute(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Ok(Value::Null))
			},

			// Label commands - routed through LabelRouter
			command if command.starts_with("label:") => {
				Label::LabelRouter::route(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Ok(Value::Null))
			},

			// Navigation history commands - routed through HistoryRouter
			command if command.starts_with("history:") => {
				History::HistoryRouter::route(
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Notification commands - routed through NotificationRouter
			command if command.starts_with("notification:") => {
				Notification::Router::route(
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Lifecycle commands - routed through LifecycleRouter
			command if command.starts_with("lifecycle:") => {
				Lifecycle::Router::route(
					RunTime.clone(),
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Git commands - routed through GitRouter
			command if command.starts_with("git:") => {
				Git::Router::route(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// NativeHost commands - routed through NativeHostRouter
			command if command.starts_with("nativeHost:") => {
				NativeHost::Router::route(
					ApplicationHandle.clone(),
					RunTime.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// Configuration commands - routed through ConfigurationRouter
			// Also handles environment:get and workbench:getConfiguration
			command
				if command.starts_with("configuration:")
					|| command == "environment:get"
					|| command == "workbench:getConfiguration" =>
			{
				Configuration::Router::route(
					RunTime.clone(),
					ApplicationHandle.clone(),
					&command,
					Arguments,
				)
				.await
				.unwrap_or_else(|| Ok(Value::Null))
			},

			// IPC status commands
			"mountain_get_status" => {
				let status = json!({
					"connected": true,
					"version": "1.0.0"
				});

				Ok(status)
			},

			"mountain_get_configuration" => {
				// Return the live merged configuration object.
				let Config = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetGlobalConfiguration();

				Ok(Config)
			},

			"mountain_get_services_status" => {
				let CocoonConnected =
					crate::Vine::Client::IsClientConnected::Fn("cocoon-main");

				Ok(json!({
					"cocoon": { "connected": CocoonConnected },
					"vine": { "running": true }
				}))
			},

			"mountain_get_state" => {
				let FolderCount = RunTime
					.Environment
					.ApplicationState
					.Workspace
					.WorkSpaceFolders
					.lock()
					.len();

				Ok(json!({
					"workspace": { "folderCount": FolderCount },
					"activeDocument": RunTime.Environment.ApplicationState.Workspace.GetActiveDocumentURI()
				}))
			},

			// =====================================================================
			// File system command ALIASES
			// VS Code's DiskFileSystemProviderClient calls
			// readFile/writeFile/rename but Mountain's original handlers use
			// read/write/move.
			// =====================================================================
			"file:realpath" => FileRealpath(Arguments).await,

			"file:open" => FileOpenFd(Arguments).await,

			"file:close" => FileCloseFd(Arguments).await,

			"file:cloneFile" => FileCloneNative(Arguments).await,

			// =====================================================================

			// Wind's `Files/Live.ts` calls `UserInterface.ShowOpenDialog` via
			// IPC and expects a bare `string[]` (file paths). The
			// `NativeShowOpenDialog` handler returns `{ canceled, filePaths }`.
			// Unwrap here so Wind's `Array.isArray(Result) ? Result : []`
			// finds the array rather than silently falling back to `[]`.
			"UserInterface.ShowOpenDialog" => {
				match NativeShowOpenDialog(ApplicationHandle.clone(), Arguments)
					.await
				{
					Ok(Response) => {
						let Paths = M!(Response
							.get("filePaths")
							.and_then(|V| V.as_array())
							.cloned()
							|> Default);

						Ok(Value::Array(Paths))
					},

					Err(Error) => Err(Error),
				}
			},

			// Wind's `Files/Live.ts` calls `UserInterface.ShowSaveDialog` via
			// IPC and expects a bare path string (or undefined).
			"UserInterface.ShowSaveDialog" => {
				UserInterfaceShowSaveDialog(
					ApplicationHandle.clone(),
					Arguments,
				)
				.await
			},

			// VS Code's `IWindowsMainService.getWindowCount()` equivalent
			// for the renderer side. Land runs a single window; returning
			// 1 is accurate and avoids the "last window" guard in VS Code's
			// lifecycle service from suppressing quit prompts.
			"window:getActiveWindowCount" => Ok(json!(1)),

			// `window:setTitle` - explicit title override from extensions
			// or the workbench title service.
			"window:setTitle" => {
				dev_log!("window", "{}", command);

				let Title = arg_string(&Arguments, 0);

				match Title.is_empty() {
					false => {
						match ApplicationHandle.get_webview_window("main") {
							Some(Win) => {
								let _ = Win.set_title(&Title);
							},

							None => {},
						}
					},

					true => {},
				}

				Ok(Value::Null)
			},

			// Electron BrowserView management - not applicable under Tauri.
			// updateKeybindings/updateTheme/updateConfiguration forward the
			// payload to Sky so webview overlays receive live config updates.
			// openDevTools/closeDevTools are no-ops (devtools are native).
			"browserView:updateKeybindings" => {
				use tauri::Emitter;

				let Payload = arg_val(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/keybindings-update", &Payload);

				Ok(Value::Null)
			},

			"browserView:updateTheme" => {
				use tauri::Emitter;

				let Payload = arg_val(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/theme-update", &Payload);

				Ok(Value::Null)
			},

			"browserView:updateConfiguration" => {
				use tauri::Emitter;

				let Payload = arg_val(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/configuration-update", &Payload);

				Ok(Value::Null)
			},

			"browserView:openDevTools" | "browserView:closeDevTools" => {
				Ok(Value::Null)
			},

			"browserView:getBrowserViews" => Ok(serde_json::json!([])),

			// =====================================================================
			// Update service - all stubs, no update server
			// =====================================================================
			"update:_getInitialState" => UpdateGetInitialState().await,

			"update:isLatestVersion" => UpdateIsLatestVersion().await,

			"update:checkForUpdates" => UpdateCheckForUpdates().await,

			"update:downloadUpdate" => UpdateDownloadUpdate().await,

			"update:applyUpdate" => UpdateApplyUpdate().await,

			"update:quitAndInstall" => UpdateQuitAndInstall().await,

			// =====================================================================
			// Menubar
			// =====================================================================
			// VS Code fires `updateMenubar` on every active-editor / dirty /
			// selection change - now handled in the high-frequency fast-path
			// (see the `if IsHighFrequencyCommand` block above). This fallback
			// only fires if the command somehow bypasses the fast-path.

			// =====================================================================
			// URL handler
			// =====================================================================
			"url:registerExternalUriOpener" => {
				// Arguments shape (ExtHostURLs.registerExternalUriOpener):
				//   [0] opener_id: String
				//   [1] schemes: String | String[]
				//   [2] extension_id: String
				let OpenerID = Arguments
					.first()
					.and_then(|V| V.as_str())
					.unwrap_or("")
					.to_owned();

				let ExtensionID = Arguments
					.get(2)
					.and_then(|V| V.as_str())
					.unwrap_or("")
					.to_owned();

				let Schemes:Vec<String> = match Arguments.get(1) {
					Some(Value::Array(Arr)) => {
						Arr.iter()
							.filter_map(|V| V.as_str().map(str::to_owned))
							.collect()
					},

					Some(Value::String(S)) => vec![S.clone()],

					_ => vec![],
				};

				dev_log!(
					"url",
					"url:registerExternalUriOpener: id={} ext={} schemes={:?}",
					OpenerID,
					ExtensionID,
					Schemes
				);

				{
					use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration;

					for Scheme in Schemes {
						let _ = RunTime
							.Environment
							.ApplicationState
							.Feature
							.ExternalURIOpeners
							.insert(
								Scheme.clone(),
								ExternalURIOpenerRegistration {
									Scheme,
									ExtensionID:ExtensionID.clone(),
									OpenerID:OpenerID.clone(),
								},
							);
					}
				}

				Ok(Value::Null)
			},

			// =====================================================================
			// Encryption
			// =====================================================================
			"encryption:encrypt" => Encrypt(Arguments).await,

			"encryption:decrypt" => Decrypt(Arguments).await,

			// =====================================================================
			// Process introspection - Wind queries platform/arch/pid/memory
			// =====================================================================
			// VS Code's shared-process service calls these for diagnostics and
			// for the "About" dialog. Most values are also in
			// ISandboxConfiguration but Wind may request them independently
			// after boot.
			"process:getPlatform" => {
				Ok(json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}))
			},

			"process:getArch" => {
				Ok(json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}))
			},

			"process:getPid" => Ok(json!(std::process::id())),

			"process:getExecPath" => {
				Ok(json!(
					M!(std::env::current_exe() |> Default)
						.to_string_lossy()
						.into_owned()
				))
			},

			"process:getMemoryInfo" => {
				// Electron's `process.getProcessMemoryInfo()` shape, in
				// KILOBYTES (VS Code's About/diagnostics panel multiplies
				// accordingly). Real resident-set numbers via sysinfo;
				// peak and private/shared splits aren't exposed by
				// sysinfo, so resident is reported for all three
				// resident-derived fields - close enough for the
				// diagnostics display this feeds.
				let ResidentKB = sysinfo::get_current_pid()
					.ok()
					.and_then(|PID| {
						let mut System = sysinfo::System::new().ok()?;

						System.refresh_processes(
							sysinfo::ProcessesToUpdate::Some(&[PID]),
							true,
						);

						System
							.process(PID)
							.map(|Process| Process.memory() / 1024)
					})
					.unwrap_or(0);

				Ok(json!({
					"workingSetSize": ResidentKB,
					"peakWorkingSetSize": ResidentKB,
					"privateBytes": ResidentKB,
					"sharedBytes": 0u64,
				}))
			},

			"process:getCpuInfo" => {
				// Return a single-entry array matching Node.js `os.cpus()`
				// shape.
				Ok(json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "user": 0u64, "nice": 0u64, "sys": 0u64, "idle": 0u64, "irq": 0u64 },
				}]))
			},

			// Tree-view child lookup from the renderer side. Mirrors the
			// Cocoon→Mountain `GetTreeChildren` gRPC path (see
			// `RPC/CocoonService/TreeView.rs::GetTreeChildren`) but is
			// invoked by the Wind/Sky tree-view bridge so the UI can
			// request children directly without waiting for Cocoon to
			// ask first. Delegated to atomic handler.
			"tree:getChildren" => {
				TreeGetChildren(
					ApplicationHandle.clone(),
					RunTime.clone(),
					Arguments,
				)
				.await
			},

			// `treeView.reveal(element)` - focus/expand a specific item in the
			// tree. Emits a Sky event that triggers
			// `IViewsService.openView(viewID)`.
			"tree.reveal" | "tree:reveal" => {
				use tauri::Emitter;

				let ViewID = arg_string(&Arguments, 0);

				let Handle = arg_string(&Arguments, 1);

				let Options = arg_val(&Arguments, 2);

				dev_log!(
					"ipc",
					"tree.reveal viewId={} handle={}",
					ViewID,
					Handle
				);

				let _ = ApplicationHandle.emit(
					"sky://tree-view/reveal",
					json!({
						"viewId": ViewID,
						"handle": Handle,
						"options": Options,
					}),
				);

				Ok(Value::Null)
			},

			// Tree view UI interaction events forwarded from Sky → Mountain →
			// Cocoon. Sky emits these when the VS Code workbench fires
			// treeView.onDidChangeSelection, onDidCollapseElement,
			// onDidExpandElement, onDidChangeVisibility.
			"tree:selectionChanged"
			| "tree:collapseElement"
			| "tree:expandElement"
			| "tree:visibilityChanged" => {
				let Payload = arg_val(&Arguments, 0);

				let Method = match command.as_str() {
					"tree:selectionChanged" => "$treeView:selectionChanged",

					"tree:collapseElement" => "$treeView:collapseElement",

					"tree:expandElement" => "$treeView:expandElement",

					_ => "$treeView:visibilityChanged",
				};

				// Mirror visibility state into ApplicationState so native
				// queries (sky:replay-events, treeView.visible getter) read
				// the current value without a Cocoon round-trip.
				match command.as_str() {
					"tree:visibilityChanged" => {
						match (
							Payload.get("viewId").and_then(|v| v.as_str()),
							Payload.get("visible").and_then(|v| v.as_bool()),
						) {
							(Some(ViewID), Some(Visible)) => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible);
							},

							_ => {},
						}
					},

					_ => {},
				}

				tokio::spawn(async move {
					match crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						Method.to_string(),
						Payload,
					)
					.await
					{
						Ok(()) => {},
						Err(E) => {
							dev_log!(
								"ipc",
								"warn: [tree] Cocoon notify {} failed: {:?}",
								Method,
								E
							)
						},
					}
				});

				Ok(Value::Null)
			},

			// SkyBridge event replay - delegated to atomic handler.
			"sky:replay-events" => {
				SkyReplayEvents(ApplicationHandle.clone(), RunTime.clone())
					.await
			},

			// `editor.revealRange` - sky-side shortcut to scroll Monaco to a
			// range. Extensions can also call this via `Context.SendToMountain`
			// (gRPC Track Effect path). This IPC arm lets Wind call it directly
			// without gRPC.
			"editor:revealRange" | "window:revealRange" => {
				use tauri::Emitter;

				let Payload = arg_val(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://editor/revealRange", &Payload);

				Ok(Value::Null)
			},

			// =====================================================================
			// Sky → Mountain editor state pushes
			// =====================================================================

			// Sky pushes current selection whenever the user changes cursor
			// position. Mountain stores it and forwards to Cocoon so
			// `activeTextEditor.selection` and `onDidChangeTextEditorSelection`
			// stay live.
			"sky:editor:selectionChanged" => {
				let URI = Arguments
					.first()
					.and_then(|V| V.get("uri"))
					.and_then(|V| V.as_str())
					.unwrap_or("")
					.to_string();

				let Selections = Arguments
					.first()
					.and_then(|V| V.get("selections"))
					.cloned()
					.unwrap_or(Value::Array(Vec::new()));

				dev_log!("model", "[SelectionChanged] uri={}", URI);

				// Store on workspace state
				match URI.is_empty() {
					false => {
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
					},

					true => {},
				}

				let ViewColumn = Arguments
					.first()
					.and_then(|V| V.get("viewColumn"))
					.and_then(|V| V.as_u64())
					.unwrap_or(1);

				// Forward to Cocoon - include viewColumn so extensions
				// calling `activeTextEditor.viewColumn` see the correct
				// pane number in split-editor layouts.
				let Payload = json!({ "uri": URI, "selections": Selections, "viewColumn": ViewColumn });

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"window.didChangeTextEditorSelection".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// Sky pushes active editor info when user switches tabs.
			// Sky sends model content changes (debounced) so Cocoon's
			// DocumentContentCache stays in sync with what the user is typing.
			// This enables LSP-backed diagnostics, completions, hover to see
			// up-to-date content without waiting for a file save.
			"sky:model:contentChanged" => {
				let Payload = arg_val(&Arguments, 0);

				let URI = Payload
					.get("uri")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				match URI.is_empty() {
					false => {
						let Content = Payload
							.get("content")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Version = Payload
							.get("version")
							.and_then(Value::as_i64)
							.unwrap_or(1);

						// Update in-memory document state. The dirty flag
						// Cocoon is told comes from that state, not a
						// literal.
						let IsDirty = match RunTime
							.Environment
							.ApplicationState
							.Feature
							.Documents
							.Get(&URI)
						{
							Some(mut Document) => {
								Document.Version = Version;

								Document.Lines = Content
									.lines()
									.map(|L| L.to_owned())
									.collect();

								Document.IsDirty = true;

								let IsDirty =
									ContentChangedIsDirty(Some(&Document));

								RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.AddOrUpdate(URI.clone(), Document);

								IsDirty
							},

							None => ContentChangedIsDirty(None),
						};

						// Notify Cocoon so onDidChangeTextDocument fires in
						// extensions.
						let Payload2 = json!([
							{ "external": URI.clone(), "$mid": 1 },

							ContentReplacedEventData(&Content, Version, IsDirty)
						]);

						tokio::spawn(async move {
							let _ = crate::Vine::Client::SendNotification::Fn(
								"cocoon-main".to_string(),
								"$acceptModelChanged".to_string(),
								Payload2,
							)
							.await;
						});
					},

					true => {},
				}

				Ok(Value::Null)
			},

			"sky:editor:activeChanged" => {
				use tauri::Emitter;

				let Payload = arg_val(&Arguments, 0);

				let URI = Payload
					.get("uri")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				dev_log!("model", "[ActiveEditorChanged] uri={}", URI);

				match URI.is_empty() {
					false => {
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
					},

					true => {},
				}

				// Canonical renderer event (SkyEvent.EditorActiveChanged)
				// so Wind's Editor layer tracks the
				// active editor.
				let _ = ApplicationHandle
					.emit("sky://editor/active-changed", Payload.clone());

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"window.didChangeActiveTextEditor".to_string(),
							Payload,
						)
						.await;
					});
				});

				// Fire onLanguage:<id> activation event for the newly
				// active editor so extensions that gate on the language
				// type (e.g. Rust Analyzer, ESLint, Prettier) activate
				// without needing an explicit `$activateByEvent` call from
				// the workbench. The languageID is looked up from the
				// in-memory document registry; unknown URIs are skipped.
				match URI.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.Documents
							.Get(&URI)
							.map(|Document| Document.LanguageIdentifier.clone())
						{
							Some(LanguageID) => {
								match LanguageID.is_empty()
									|| LanguageID == "plaintext"
								{
									true => {},

									false => {
										dev_log!(
											"extensions",
											"onLanguage:{} activation for \
											 uri={}",
											LanguageID,
											URI
										);

										let _ = crate::Vine::Client::SendNotification::Fn(
												"cocoon-main".to_string(),

												"$activateByEvent".to_string(),

												json!({ "activationEvent": format!("onLanguage:{}", LanguageID) }),
											)
											.await;
									},
								}
							},

							None => {},
						}
					},

					true => {},
				}

				Ok(Value::Null)
			},

			// Sky-detected visible-editors change. Forwarded by
			// `Bridge/InstallEditorOperations.ts` whenever
			// `IEditorService.onDidVisibleEditorsChange` fires. Payload:
			// `{ uris: string[] }` (the URIs of editors currently visible
			// in any group). Mountain fans to Cocoon as
			// `$acceptVisibleEditorsChanged` so
			// `vscode.window.onDidChangeVisibleTextEditors` subscribers
			// receive the change. Without this, linters that clear
			// diagnostics on close (rust-analyzer, ESLint) leave stale
			// markers when the user navigates between files.
			"sky:editor:visibleChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptVisibleEditorsChanged".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// Sky-detected tab-model snapshot. Forwarded whenever any
			// `IEditorGroupsService` group's model mutates (open / close /
			// move / pin / split). Payload: `{ groups: [{ id, isActive,
			// tabs: [{ label, uri }] }] }`. Mountain fans the snapshot to
			// Cocoon as `$acceptTabsChanged`; Cocoon's NotificationHandler
			// re-emits on `window.didChangeTabs` AND
			// `window.didChangeTabGroups` (VS Code surfaces both events from
			// the same underlying group-model change). Used by tab-tracking
			// extensions (GitLens, Roo Code) and the `vscode.window.tabGroups`
			// API.
			"sky:editor:tabsChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptTabsChanged".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// Monaco scroll-driven visible-range change. Sky debounces
			// to ~60 ms before forwarding. Payload: `{ uri, viewColumn,
			// visibleRanges }`. Fans to Cocoon as
			// `$acceptVisibleRangesChanged` so
			// `vscode.window.onDidChangeTextEditorVisibleRanges`
			// subscribers (code lens, lazy-load gutter contributions)
			// see scroll changes without the workbench-level event
			// loop.
			"sky:editor:visibleRangesChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptVisibleRangesChanged".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// Monaco config-driven editor-option change (tab size,
			// insert-spaces, word-wrap, line numbers, etc.). Sky
			// forwards the resolved option set. Fans to Cocoon as
			// `$acceptTextEditorOptionsChanged` so
			// `vscode.window.onDidChangeTextEditorOptions` subscribers
			// fire. Most extensions only care about tab-size /
			// insert-spaces; the full Monaco change-set is included
			// so future consumers can read whatever they need.
			"sky:editor:optionsChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptTextEditorOptionsChanged".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// `sky:editor:diffInformationChanged` - Sky detects when the
			// active editor pane is a diff editor and Monaco's
			// `onDidUpdateDiff` fires. Payload:
			//   `{ modifiedUri, originalUri, changes: LineChange[] }`.
			// Fans to Cocoon as `$acceptTextEditorDiffInformationChanged`
			// so subscribers of
			// `vscode.window.onDidChangeTextEditorDiffInformation` fire.
			"sky:editor:diffInformationChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptTextEditorDiffInformationChanged"
								.to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// `sky:editor:viewColumnChanged` - Sky detects when an editor
			// is moved between editor groups (split-view shuffle,
			// drag-and-drop tab, `View: Move Editor to Group`) via
			// per-group `onDidMoveEditor`. Payload: `{ uri, viewColumn }`
			// where viewColumn is 1-based. Fans to Cocoon as
			// `$acceptTextEditorViewColumnChanged` so subscribers of
			// `vscode.window.onDidChangeTextEditorViewColumn` fire.
			"sky:editor:viewColumnChanged" => {
				let Payload = arg_val(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptTextEditorViewColumnChanged".to_string(),
							Payload,
						)
						.await;
					});
				});

				Ok(Value::Null)
			},

			// =====================================================================
			// Language features (forward to Cocoon Node.js runtime)
			// =====================================================================
			// These are VS Code language-intelligence channels. Mountain has no
			// native implementation - Cocoon's extension host processes them
			// via the LanguageProviderRegistry. All go through cocoon:request
			// bridge. Sky Bridge inline completion request: Sky's Monaco
			// InlineCompletionsProvider calls this when the editor requests
			// ghost text for a cursor position. Uses the public
			// LanguageFeatureProviderRegistry trait to call the same
			// pipeline as Mountain's own gRPC ProvideInlineCompletionItems
			// handler.
			"language:provideInlineCompletions" => {
				let Payload = arg_val(&Arguments, 0);

				let URIStr = Payload
					.get("uri")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				match URIStr.is_empty() {
					true => Ok(json!({ "items": [] })),

					false => {
						let Line = Payload
							.get("position")
							.and_then(|P| P.get("line"))
							.and_then(Value::as_u64)
							.unwrap_or(0)
							as i64
							+ 1;

						let Character = Payload
							.get("position")
							.and_then(|P| P.get("character"))
							.and_then(Value::as_u64)
							.unwrap_or(0)
							as i64
							+ 1;

						let Context = Payload
							.get("context")
							.cloned()
							.unwrap_or_else(|| json!({ "triggerKind": 0 }));

						match url::Url::parse(&URIStr) {
							Ok(URI) => {
								let Position = Position::Struct {
									LineNumber:Line as u32,

									Column:Character as u32,
								};

								match RunTime
									.Environment
									.ProvideInlineCompletionItems(
										URI, Position, Context,
									)
									.await
								{
									Ok(Some(Result)) => {
										let Items = Result
											.get("items")
											.cloned()
											.unwrap_or_else(|| {
												if Result.is_array() {
													Result
												} else {
													json!([])
												}
											});

										Ok(json!({ "items": Items }))
									},

									Ok(None) => Ok(json!({ "items": [] })),

									Err(Error) => {
										dev_log!(
											"ipc",
											"warn: language:\
											 provideInlineCompletions error: \
											 {}",
											Error
										);

										Ok(json!({ "items": [] }))
									},
								}
							},

							Err(_) => Ok(json!({ "items": [] })),
						}
					},
				}
			},

			// Renderer-side cancellation: Wind/Sky sends a request id when
			// the user types away or scrolls, so Mountain flips the
			// matching watch sender to cancel the in-flight provider
			// forward instead of computing a result nobody is waiting for.
			"language:cancelRequest" => {
				let RequestID = Arguments
					.first()
					.and_then(|v| v.get("requestId"))
					.and_then(|v| v.as_str())
					.unwrap_or("");

				dev_log!("language", "[cancelRequest] requestId={}", RequestID);

				match RequestID.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.remove(RequestID)
						{
							Some(Sender) => {
								let _ = Sender.send(true);

								dev_log!(
									"language",
									"[cancelRequest] cancelled requestId={}",
									RequestID
								);
							},

							None => {
								dev_log!(
									"language",
									"[cancelRequest] requestId={} not found",
									RequestID
								);
							},
						}
					},

					true => {},
				}

				Ok(Value::Null)
			},

			"language:getLanguages" | "languages:getLanguages" => {
				// Builtin baseline merged with every
				// `contributes.languages` id from the
				// scanned extensions, so the language picker /
				// `vscode.languages.getLanguages()` reflects what's
				// actually installed instead of a
				// frozen 14-entry list.
				let mut Languages:Vec<String> = [
					"plaintext",
					"typescript",
					"javascript",
					"rust",
					"python",
					"go",
					"java",
					"cpp",
					"c",
					"html",
					"css",
					"json",
					"yaml",
					"markdown",
				]
				.iter()
				.map(|S| (*S).to_string())
				.collect();

				let Extensions = RunTime
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions
					.ScannedExtensions
					.range_cloned::<String, _>(..)
					.collect::<HashMap<_, _>>();

				for Extension in Extensions.values() {
					match Extension
						.Contributes
						.as_ref()
						.and_then(|C| C.get("languages"))
						.and_then(Value::as_array)
					{
						Some(Contributed) => {
							for Entry in Contributed {
								match Entry.get("id").and_then(Value::as_str) {
									Some(ID) => {
										Languages.push(ID.to_string());
									},

									None => {},
								}
							}
						},

						None => {},
					}
				}

				Languages.sort();

				Languages.dedup();

				Ok(json!(Languages))
			},

			"languages:getAll" | "languages:getEncodedLanguageId" => {
				dev_log!("extensions", "languages: {} (→ Cocoon)", command);

				let Payload =
					Arguments.into_iter().next().unwrap_or(Value::Null);

				// Skip the 3-second blocking wait at boot. If Cocoon isn't
				// connected yet, return an empty fallback immediately so
				// the tokenizer doesn't stall the
				// worker for up to 3 s on first
				// editor open. The workbench retries on the next keystroke.
				// NOTE: must be an if/else expression, not `return
				// Ok(...)`. A bare `return` inside this
				// match arm exits the enclosing
				// async block (not just the arm), changing the block's
				// inferred return type from `()` to
				// `Result<Value, _>` and breaking
				// Scheduler::Submit's Output = () bound.
				if !crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
					Ok(Value::Array(Vec::new()))
				} else {
					Ok(crate::Vine::Client::SendRequest::Fn(
						"cocoon-main",
						command.clone(),
						Payload,
						5_000,
					)
					.await
					.unwrap_or(Value::Array(Vec::new())))
				}
			},

			// =====================================================================
			// Call hierarchy - forward to Cocoon's LanguageProviderRegistry
			// =====================================================================
			// VS Code calls these when the user invokes "Show Call Hierarchy"
			// (Shift+Alt+H). The extension host registers providers via
			// `vscode.languages.registerCallHierarchyProvider`; Cocoon's
			// LanguageProviderRegistry routes each request to the correct
			// extension. Mountain's gRPC handlers exist but are thin shims;
			// the authoritative implementation lives in the extension host.
			"language:prepareCallHierarchy"
			| "language:provideCallHierarchyIncomingCalls"
			| "language:provideCallHierarchyOutgoingCalls" => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Type hierarchy - forward to Cocoon's LanguageProviderRegistry
			// =====================================================================
			"language:prepareTypeHierarchy"
			| "language:provideTypeHierarchySupertypes"
			| "language:provideTypeHierarchySubtypes" => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Linked editing ranges - forward to Cocoon
			// =====================================================================
			"language:provideLinkedEditingRanges" => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// SCM - Mountain-native reads; mutations forwarded to Cocoon
			// =====================================================================

			// Returns the serialized list of all registered SCM providers
			// directly from ApplicationState, avoiding a Cocoon round-trip.
			"scm:getSourceControls" => {
				let Providers:Vec<_> = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Markers
					.SourceControlManagementProviders
					.range_cloned::<u32, _>(..)
					.map(|(_, Provider)| Provider)
					.collect();

				Ok(json!(Providers))
			},

			// Records the active provider handle in ApplicationState so
			// sky:replay-events and future Mountain-native SCM queries can
			// surface the current focus without a Cocoon round-trip.
			"scm:setActiveProvider" => {
				use std::sync::atomic::Ordering as AtomicOrdering;

				let Handle = arg_u64(&Arguments, 0) as u32;

				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Markers
					.ActiveSourceControlManagementProvider
					.store(Handle, AtomicOrdering::Relaxed);

				dev_log!("scm", "scm:setActiveProvider handle={}", Handle);

				Ok(json!(null))
			},

			"scm:createSourceControl" => {
				forward_to_cocoon!("scm", command, Arguments)
			},

			// =====================================================================
			// Debug - Mountain-native pre-processing + Cocoon forward
			// =====================================================================

			// `debug:startDebugging`: call DebugProvider::StartDebugging
			// (via the Debug.Start effect) to register the session and
			// optionally spawn the DAP adapter before forwarding to
			// Cocoon so vscode.debug extension listeners see a live
			// session.
			"debug:startDebugging" => {
				let _ = TIER_DEBUG;

				let FolderURIStr = arg_string_or(&Arguments, 0, "");

				let Config = arg_val(&Arguments, 1);

				let DebugStartParams = json!([FolderURIStr, Config]);

				let StartEffect = crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
						"Debug.Start",

						DebugStartParams,
					);

				match StartEffect {
					Some(EffectResult) => {
						match EffectResult {
							Ok(task) => {
								match task(RunTime.clone()).await {
									Ok(_) => {},

									Err(e) => {
										dev_log!(
											"exthost",
											"warn: debug:startDebugging \
											 effect failed: {}",
											e
										)
									},
								}
							},

							Err(e) => {
								dev_log!(
									"exthost",
									"warn: debug:startDebugging effect build \
									 error: {}",
									e
								);
							},
						}
					},

					None => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			// `debug:addBreakpoints`: store in ApplicationState and emit
			// sky://debug/breakpointsChanged for renderer decorations,
			// then forward to Cocoon for onDidChangeBreakpoints.
			"debug:addBreakpoints" => {
				let _ = TIER_DEBUG;

				match Arguments.first() {
					Some(serde_json::Value::Array(RawBreakpoints)) => {
						let Entries:Vec<
								crate::ApplicationState::State::FeatureState::Debug::DebugState::BreakpointEntry,

							> = RawBreakpoints
								.iter()
								.filter_map(|Raw| {
									let ID = Raw
										.get("id")
										.or_else(|| Raw.get("Id"))
										.and_then(serde_json::Value::as_str)
										.map(str::to_string)?;

									let Kind = Raw
										.get("type")
										.or_else(|| Raw.get("kind"))
										.and_then(serde_json::Value::as_str)
										.unwrap_or("source")
										.to_string();

									let URI = Raw
										.get("uri")
										.or_else(|| Raw.get("source").and_then(|S| S.get("uri")))
										.and_then(serde_json::Value::as_str)
										.unwrap_or("")
										.to_string();

									let Line = Raw
										.get("lineNumber")
										.or_else(|| Raw.get("line"))
										.and_then(serde_json::Value::as_u64)
										.unwrap_or(0);

									let Column = Raw.get("column").and_then(serde_json::Value::as_u64);

									let Enabled =
										Raw.get("enabled").and_then(serde_json::Value::as_bool).unwrap_or(true);

									Some(
											crate::ApplicationState::State::FeatureState::Debug::DebugState::BreakpointEntry {
												id:ID,
												kind:Kind,
												uri:URI,
												line:Line,
												column:Column,
												enabled:Enabled,
												raw:Raw.clone(),
											},
										)
								})
								.collect();

						match Entries.is_empty() {
							false => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.Debug
									.AddBreakpoints(Entries);

								let _ = ApplicationHandle.emit(
									"sky://debug/breakpointsChanged",
									json!({
										"added": RawBreakpoints,
										"removed": [],
										"changed": [],
									}),
								);
							},

							true => {},
						}
					},

					_ => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			// `debug:getBreakpoints`: served from Mountain's local store;
			// no Cocoon round-trip needed.
			"debug:getBreakpoints" => {
				let _ = TIER_DEBUG;

				let Bps = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetBreakpoints();

				Ok(json!(Bps))
			},

			// `debug:removeBreakpoints`: evict from local store and emit
			// change event, then forward to Cocoon.
			"debug:removeBreakpoints" => {
				let _ = TIER_DEBUG;

				match Arguments.first() {
					Some(serde_json::Value::Array(RawIDs)) => {
						let IDs:Vec<String> = RawIDs
							.iter()
							.filter_map(|V| V.as_str().map(str::to_string))
							.collect();

						match IDs.is_empty() {
							false => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.Debug
									.RemoveBreakpoints(&IDs);

								let _ = ApplicationHandle.emit(
									"sky://debug/breakpointsChanged",
									json!({
										"added": [],
										"removed": RawIDs,
										"changed": [],
									}),
								);
							},

							true => {},
						}
					},

					_ => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			"debug:stopDebugging" | "debug:getSessions" => {
				let _ = TIER_DEBUG;

				forward_to_cocoon!("debug", command, Arguments)
			},

			// =====================================================================
			// Tasks - forward to Cocoon's vscode.tasks namespace
			// =====================================================================
			"tasks:executeTask" | "tasks:getTasks" => {
				forward_to_cocoon!("tasks", command, Arguments)
			},

			// Look up an active task execution by run-ID from the
			// in-process registry. Returns the stored definition JSON
			// or null if the ID is unknown (task already ended or never
			// started via Mountain's gRPC path).
			"tasks:getTaskExecution" => {
				let ID = arg_u64(&Arguments, 0);

				let Result =
					RunTime.Environment.ApplicationState.Feature.Tasks.Get(ID);

				Ok(Result.unwrap_or(Value::Null))
			},

			// =====================================================================
			// Authentication - forward to Cocoon's vscode.authentication
			// namespace
			// =====================================================================
			"auth:getSessions" | "auth:createSession"
			| "auth:removeSession" | "auth:validateToken" => {
				forward_to_cocoon!("auth", command, Arguments)
			},

			// Atom L2 + NodeDeferred: unknown-command fallback.
			// First consults the Channel registry (three states):
			//   1. typo / never-registered → log + defer to Cocoon
			//   2. registered but no dispatch arm → log + defer to Cocoon
			//   3. Cocoon returns error → surface as IPC error
			//
			// When `TierIPC=NodeDeferred` or `TierIPC=Node` (set in
			// .env.Land) unknown commands are forwarded to Cocoon's
			// Node.js runtime via gRPC instead of returning an error.
			// This lets VS Code API surfaces that live in the extension
			// host (language features, SCM, debug, tasks, etc.) resolve
			// without requiring a Mountain dispatch arm.
			_ => {
				use std::{str::FromStr, sync::OnceLock};

				// Check if command should defer to Cocoon's Node.js
				// runtime. The env var is baked in at
				// build time via rustc-env from
				// build.rs; at runtime we also accept it via process env
				// for debug overrides. Cache the result
				// - this runs per unknown command and
				// env lookup is a syscall.
				static TIER_IPC_CACHE:OnceLock<String> = OnceLock::new();

				let TierIPC:&str = TIER_IPC_CACHE.get_or_init(|| {
					std::env::var("TierIPC")
						.unwrap_or_else(|_| "Mountain".into())
				});

				let ShouldDefer =
					TierIPC == "NodeDeferred" || TierIPC == "Node";

				if ShouldDefer {
					// Forward to Cocoon via cocoon:request bridge.
					// Cocoon's RequestRoutingHandler + extension namespaces
					// cover language:*, scm:*, debug:*, tasks:*, auth:*,
					// etc.
					let Payload = cocoon_payload(Arguments);

					dev_log!("ipc", "deferred → Cocoon: {}", command);

					let _ = crate::Vine::Client::WaitForClientConnection::Fn(
						"cocoon-main",
						3000,
					)
					.await;

					match crate::Vine::Client::SendRequest::Fn(
						"cocoon-main",
						command.clone(),
						Payload,
						15_000,
					)
					.await
					{
						Ok(Response) => Ok(Response),

						Err(CocoonError) => {
							dev_log!(
								"ipc",
								"warn: [NodeDeferred] {} deferred but Cocoon \
								 rejected: {:?}",
								command,
								CocoonError
							);

							Ok(Value::Null)
						},
					}
				} else {
					match CommonLibrary::IPC::Channel::Enum::from_str(&command)
					{
						Ok(KnownChannel) => {
							dev_log!(
								"ipc",
								"error: [WindServiceHandlers] Channel {:?} is \
								 registered but has no dispatch arm",
								KnownChannel
							);

							Err(format!(
								"IPC channel registered but unimplemented: {}",
								command
							))
						},

						Err(_) => {
							dev_log!(
								"ipc",
								"error: [WindServiceHandlers] Unknown IPC \
								 command: {}",
								command
							);

							Err(format!("Unknown IPC command: {}", command))
						},
					}
				}
			},
		};

		if ResultSender.send(MatchResult).is_err() {
			dev_log!(
				"ipc",
				"warn: [WindServiceHandlers] IPC result receiver dropped \
				 before dispatch completed"
			);
		}
	};

	Scheduler.Submit(
		crate::IPC::Cancellation::Scoped(
			Cancellation.Scope.clone(),
			DispatchFuture,
		),
		CommandPriority,
	);

	let Result = match ResultReceiver.await {
		Ok(Dispatched) => Dispatched,

		Err(_) => {
			dev_log!(
				"ipc",
				"error: [WindServiceHandlers] IPC task cancelled before \
				 producing a result"
			);

			Err("IPC task cancelled before result was produced".to_string())
		},
	};

	// The handler returned (or the task was dropped): the request is no longer
	// cancellable, so drop its in-flight entry. `Consume` may already have
	// taken it - the removal is idempotent.
	crate::IPC::Cancellation::Settle(&Cancellation);

	// Emit OTLP span for every IPC call - visible in Jaeger at localhost:16686
	// Skip for high-frequency silenced calls to avoid thousands of spans
	// per session (logger, file I/O, storage polling).
	if !IsHighFrequencyCommand {
		let IsErr = Result.is_err();

		let SpanName = match IsErr {
			true => format!("land:mountain:ipc:{}:error", command),

			false => format!("land:mountain:ipc:{}", command),
		};

		otel_span!(&SpanName, OTLPStart, &[("ipc.command", command.as_str())]);

		// Emit `land:mountain:handler:complete` to PostHog for every dispatched
		// IPC. Pairs with `land:cocoon:handler:complete` to populate
		// the Feature Parity dashboard's Node-vs-Rust handler-latency
		// comparison.
		let HandlerElapsedNanos =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(OTLPStart);

		let HandlerDurationMs = HandlerElapsedNanos / 1_000_000;

		crate::Binary::Build::PostHogPlugin::CaptureHandler::Fn(
			&command,
			HandlerDurationMs,
			!IsErr,
		);
	}

	// Atom I13: paired entry/exit line per invoke. `invoke: <cmd>` on the way
	// in (emitted at the top of this fn); `done: <cmd> ok=... t_ns=...` on the
	// way out. A `grep "logger:log"` before showed only the entry half;
	// having both halves makes latency diagnosis a single pipe:
	//     grep "logger:log" Mountain.dev.log | awk '...'
	// without hopping across Jaeger. High-frequency commands still skip the
	// entry line but DO emit an exit - frequencies still aggregate, but each
	// is individually accounted for.
	if !IsHighFrequencyCommand {
		let ElapsedNanos =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(OTLPStart);

		dev_log!(
			"ipc",
			"done: {} ok={} t_ns={}",
			command,
			!Result.is_err(),
			ElapsedNanos
		);
	}

	Result
}

pub fn register_wind_ipc_handlers(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "registering IPC handlers");

	// Note: These handlers are automatically registered when included in the
	// Tauri invoke_handler macro in the main binary

	Ok(())
}

#[cfg(test)]
mod Test {

	use url::Url;

	use super::*;
	use crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO;

	/// A Sky content push must report the stored document's dirty state.
	///
	/// The event body used to hard-code `isDirty: true`, so a document the
	/// user had undone back to the saved state - and a URI Mountain never
	/// opened - both reached Cocoon as dirty.
	#[test]
	fn content_changed_reports_the_document_dirty_state() {
		assert!(
			!ContentChangedIsDirty(None),
			"an untracked document is not known to be dirty"
		);

		let Uri = Url::parse("file:///tmp/content-changed.rs").expect("uri");

		let mut Document =
			DocumentStateDTO::Create(Uri, None, "let A = 1;\n".to_string())
				.expect("document");

		assert!(!ContentChangedIsDirty(Some(&Document)), "clean document");

		Document.IsDirty = true;

		assert!(ContentChangedIsDirty(Some(&Document)), "dirty document");
	}
}
