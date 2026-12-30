//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::MountainIPCInvoke: Wind IPC dispatcher
// Imports for the dispatch arms and helpers; local `use` bindings are scoped
// to this file.

/// Notify a Cocoon sidecar without letting delivery block the caller.
///
/// With `ReactorBestEffort` enabled the notification is submitted to the
/// bounded best-effort proactor through `Submit::Fn`, which is synchronous
/// and non-blocking; accepted outcomes (`Queued`/`Delivered`) are silent and
/// any other outcome is logged through `dev_log!` with its clipped detail
/// and kind. With the feature off the original direct
/// `SendNotification::Fn(...).await` call is preserved and its result is
/// ignored, exactly like the `let _ =` sites it replaces.
macro_rules! NotifyCocoon {
	($Sidecar:expr, $Method:expr, $Payload:expr) => {{
		#[cfg(feature = "ReactorBestEffort")]
		{
			SubmitCocoonNotification($Sidecar, $Method, $Payload);
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
				$Sidecar, $Method, $Payload,
			)
			.await;
		}
	}};
}

/// Internal dispatcher for the Wind IPC path used by the Tauri command
/// `MountainIPCInvoke` in `Binary/IPC/InvokeCommand.rs` and by the
/// `mountain_ipc_invoke` / `mountain_ipc_invoke_correlated` wrappers.
///
/// `command` is the wire method string and `Arguments` are its positional
/// parameters; `CorrelationID` is the optional cancellation id.
///
/// # Errors
///
/// Returns an error string when the request is cancelled before or during
/// dispatch, or when the method is unknown or registered without a dispatch
/// arm and `TierIPC` does not defer to Cocoon.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	command:String,

	Arguments:Vec<Value>,

	CorrelationID:Option<String>,
) -> Result<Value, String> {
	// Determine high-frequency status first - used to skip OTLP timing,
	// dev-logs and span emission for noisy calls.
	let IsHighFrequencyCommand = matches!(
		command.as_str(),

		Store::Foundation::Vocabulary::IPC::Logger_Log
			| Store::Foundation::Vocabulary::IPC::Logger_Info
			| Store::Foundation::Vocabulary::IPC::Logger_Debug
			| Store::Foundation::Vocabulary::IPC::Logger_Trace
			| Store::Foundation::Vocabulary::IPC::Logger_Warn
			| Store::Foundation::Vocabulary::IPC::Logger_Error
			| Store::Foundation::Vocabulary::IPC::Logger_Critical
			| Store::Foundation::Vocabulary::IPC::Logger_Flush
			| Store::Foundation::Vocabulary::IPC::Logger_Set_Level
			| Store::Foundation::Vocabulary::IPC::Logger_Get_Level
			| Store::Foundation::Vocabulary::IPC::Logger_Register_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Create_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Deregister_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Get_Registered_Loggers
			| Store::Foundation::Vocabulary::IPC::Logger_Set_Visibility
			| Store::Foundation::Vocabulary::IPC::Log_Register_Logger
			| Store::Foundation::Vocabulary::IPC::Log_Create_Logger
			// File system - high-frequency VS Code workbench calls
			| Store::Foundation::Vocabulary::IPC::File_Stat
			| Store::Foundation::Vocabulary::IPC::File_Read_File
			| Store::Foundation::Vocabulary::IPC::File_Readdir
			| Store::Foundation::Vocabulary::IPC::File_Write_File
			| Store::Foundation::Vocabulary::IPC::File_Delete
			| Store::Foundation::Vocabulary::IPC::File_Rename
			| Store::Foundation::Vocabulary::IPC::File_Realpath
			| Store::Foundation::Vocabulary::IPC::File_Read
			| Store::Foundation::Vocabulary::IPC::File_Write
			// fd-table ops - called per-file during project open cascades
			| Store::Foundation::Vocabulary::IPC::File_Open
			| Store::Foundation::Vocabulary::IPC::File_Close
			// Auto-save intent - fires once/second per dirty file
			| Store::Foundation::Vocabulary::IPC::Text_File_Save
			// Storage - polled constantly by VS Code services
			| Store::Foundation::Vocabulary::IPC::Storage_Get_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Update_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Keys
			// Configuration - scoped-lookup hot path
			| Store::Foundation::Vocabulary::IPC::Configuration_Lookup
			| Store::Foundation::Vocabulary::IPC::Configuration_Inspect
			// Themes - queried on every decoration/token change
			| Store::Foundation::Vocabulary::IPC::Themes_Get_Color_Theme
			// Output/Progress - emitted in tight loops
			| Store::Foundation::Vocabulary::IPC::Output_Append
			| Store::Foundation::Vocabulary::IPC::Progress_Report
			// Menubar - updated on every editor/selection change
			| Store::Foundation::Vocabulary::IPC::Menubar_Update_Menubar
			// Ack-only event stubs - zero-cost dispatch
			| Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Log_Storage
			// Storage close is a client-side dispose with no Mountain work;
			// `storage:isUsed` is a real query and must stay on the Echo path.
			| Store::Foundation::Vocabulary::IPC::Storage_Close
			| Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change
			| Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders
			| Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name
			// Command registry stubs
			| Store::Foundation::Vocabulary::IPC::Commands_Register_Command
			| Store::Foundation::Vocabulary::IPC::Commands_Unregister_Command
			| Store::Foundation::Vocabulary::IPC::Commands_On_Did_Register_Command
			| Store::Foundation::Vocabulary::IPC::Commands_On_Did_Execute_Command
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
			match crate::Shim::SwallowMap::ShouldSwallow::Fn(&command) {
				true => {
					match crate::Shim::SwallowMap::GetRedirectTarget::Fn(&command) {
			crate::Shim::SwallowMap::RedirectTarget::Enum::Mountain => {
							// Handle directly in Rust - bypass Cocoon gRPC
							match crate::Shim::NativeBus::Handle::Fn(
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

									return Err(e);
								},
							}
						},

			crate::Shim::SwallowMap::RedirectTarget::Enum::None => {
							// Intentional discard: keep the default silent ack
							// but make the telemetry drop observable with the
							// command and rule reason (never arguments).
							#[cfg(feature = "ReactorObservation")]
							crate::IPC::ReactorObservation::Record::Discard(
								&command,

								"ShimSwallowed",
							);

							return Discard::Ack::Fn(Reason::New("ShimSwallowed"));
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
	// overhead for calls that return an intentional null acknowledgement
	// unconditionally. These account for the bulk of high-frequency IPC traffic
	// (logger, file watch, storage events, command registration).
	if IsHighFrequencyCommand {
		Compositional::Trigger! {
				Match: command.as_str(),

				Rows: {

				// Logger: forward error/warn/critical to dev_log; drop the rest.
				// `logger:log` (info/debug/trace) fires thousands of times per boot
				// from VS Code console.* calls - we gate those to `vscode-log`
				// which is opt-in. Errors and warnings are always surfaced.
				Store::Foundation::Vocabulary::IPC::Logger_Error | Store::Foundation::Vocabulary::IPC::Logger_Critical => {

					let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
						Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
					);

					match Message.is_empty() {
						false => dev_log!("vscode-log", "[ERROR] {}", Message),

						true => {},
					}

					return Discard::Ack::Fn(Reason::New("Logger:Forwarded"));
					},

					Store::Foundation::Vocabulary::IPC::Logger_Warn => {

					let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
						Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
					);

					match Message.is_empty() {
						false => dev_log!("vscode-log", "[WARN] {}", Message),

						true => {},
					}

					return Discard::Ack::Fn(Reason::New("Logger:Forwarded"));
				},

				// Logger message methods (hot path: every console.* becomes one
				// IPC call): forward to `vscode-log` at the matching level.
				Store::Foundation::Vocabulary::IPC::Logger_Log | Store::Foundation::Vocabulary::IPC::Logger_Info
				| Store::Foundation::Vocabulary::IPC::Logger_Debug | Store::Foundation::Vocabulary::IPC::Logger_Trace => {
					let Level = command.trim_start_matches("logger:");

					let Message = LoggerMessage(&Arguments);

					if !Message.is_empty() {
						match Level {
							"debug" => dev_log!("vscode-log", "[DEBUG] {}", Message),

							"trace" => dev_log!("vscode-log", "[TRACE] {}", Message),

							_ => dev_log!("vscode-log", "{}", Message),
						}
					}

					return Discard::Ack::Fn(Reason::New("Logger:Forwarded"));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Flush => {
					log::logger().flush();

					return Discard::Ack::Fn(Reason::New("Logger:Flushed"));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Set_Level => {
					let mut Level =
						Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

					let mut Resource = Value::Null;

					if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
						if let Some(ScopedLevel) =
							Arguments.get(1).and_then(|Each| Each.as_u64())

						{
							Level = ScopedLevel;

							Resource = Arguments.first().cloned().unwrap_or(Value::Null);
						}
					}

					log::set_max_level(match Level {
						0 => log::LevelFilter::Off,

						1 => log::LevelFilter::Trace,

						2 => log::LevelFilter::Debug,

						3 => log::LevelFilter::Info,

						4 => log::LevelFilter::Warn,

						5 => log::LevelFilter::Error,

						_ => log::LevelFilter::Info,
					});

					let Payload = if Resource.is_null() {
						json!([Level])
					} else {
						json!([Level, Resource])
					};

					// Forward the workbench level to the extension host even on
					// the high-frequency path so `LogOutputChannel.logLevel` /
					// `onDidChangeLogLevel` track it.
					NotifyCocoon!(
						"cocoon-main".to_string(),

						"ExtHostLoggerService$setLogLevel".to_string(),

						Payload
					);

					return Discard::Ack::Fn(Reason::New("Logger:LevelApplied"));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Create_Logger
				| Store::Foundation::Vocabulary::IPC::Logger_Register_Logger
				| Store::Foundation::Vocabulary::IPC::Log_Register_Logger
				| Store::Foundation::Vocabulary::IPC::Log_Create_Logger => {
		LoggerRegistry::Table::RegisterFromArguments::Fn(&Arguments);

					return Discard::Ack::Fn(Reason::New("Logger:Registered"));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Deregister_Logger => {
		LoggerRegistry::Table::DeregisterFromArguments::Fn(&Arguments);

					return Discard::Ack::Fn(Reason::New("Logger:Deregistered"));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Get_Registered_Loggers => {
		return Ok(json!(LoggerRegistry::Table::List::Fn()));
				},

				Store::Foundation::Vocabulary::IPC::Logger_Set_Visibility => {
		LoggerRegistry::View::SetVisibilityFromArguments::Fn(&Arguments);

					return Discard::Ack::Fn(Reason::New("Logger:VisibilityApplied"));
				},

				// Command registry notifications from Wind/Sky: the commands
				// themselves live on the renderer/Cocoon side; Mountain records
				// the notification and acks it.
				Store::Foundation::Vocabulary::IPC::Commands_Register_Command
				| Store::Foundation::Vocabulary::IPC::Commands_Unregister_Command => {
					dev_log!("commands-verbose", "[Commands] {}", command);

					return Discard::Ack::Fn(Reason::New("Commands:RegistryAck"));
				},

				Store::Foundation::Vocabulary::IPC::Commands_On_Did_Register_Command
				| Store::Foundation::Vocabulary::IPC::Commands_On_Did_Execute_Command => {
					return Discard::Ack::Fn(Reason::New("Commands:EventAck"));
				},

				// Configuration/workspace change notifications inbound from the
				// renderer: acked explicitly (the renderer already owns the new
				// value; Mountain emits its own change events when it mutates).
				Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change => {
					dev_log!("config-verbose", "[Configuration] onDidChange");

					return Discard::Ack::Fn(Reason::New("Configuration:EventAck"));
				},

				Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders
				| Store::Foundation::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name => {
					dev_log!("workspaces-verbose", "[Workspaces] {}", command);

					return Discard::Ack::Fn(Reason::New("Workspaces:EventAck"));
				},

				// Storage event + close Null-acks (storage:optimize and
				// storage:isUsed excluded - they must flush pending writes and
				// answer the caller's path query). Tier-guarded: under
				// `TierStorage=Node` the storage backing lives in Cocoon, and
				// `close` carries real lifecycle semantics there - fall through
				// to the Echo path so the family gate forwards it instead of
				// swallowing the ack.
				Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items | Store::Foundation::Vocabulary::IPC::Storage_Log_Storage
					if !TierRoutesToNode(TierStorage, "TierStorage") => {

					// Emit `sky://storage/changed` so Wind's listen() bridge
					// receives storage events for reactive consumers.
					let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

					let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

					return Discard::Ack::Fn(Reason::New("Storage:EventAck"));
				},

				// `storage:close` is a client-side dispose: acknowledge without
				// fabricating a storage-changed event.
				Store::Foundation::Vocabulary::IPC::Storage_Close
					if !TierRoutesToNode(TierStorage, "TierStorage") => {
					return Discard::Ack::Fn(Reason::New("Storage:Closed"));
				},

				// Menubar: acknowledged with atomic counter in the Echo path,
				// but fast-path here to save scheduler overhead per call.
				Store::Foundation::Vocabulary::IPC::Menubar_Update_Menubar => {

					use std::sync::atomic::{AtomicU64, Ordering as AO};

					static MenubarCallsFast:AtomicU64 = AtomicU64::new(0);

					let N = MenubarCallsFast.fetch_add(1, AO::Relaxed) + 1;

					match (N == 1) || (N % 100 == 0) {
						true => dev_log!("menubar", "menubar:updateMenubar (fast-path call #{})", N),

						false => {},
					}

					return Discard::Ack::Fn(Reason::New("Menubar:Ack"));
				},

				},

				Fallback: {}, // fall through to Echo dispatch for real work
			};
	}

	// Opt-in `ReactorCommands` fast path. Descriptor-backed file commands
	// (readFile, stat, readdir, exists, realpath, writeFile, delete, rename,
	// move, mkdir, copy and cloneFile) decode through typed descriptors and
	// complete through the bounded file proactor. The application runtime and
	// Tauri handle are threaded through the typed execution context so the
	// mutating commands still execute their existing native handlers with
	// Cocoon notifications and will-file-operation participants. This
	// intentionally bypasses Echo submission and cooperative cancellation
	// registration for these commands. The outcome returned here never
	// reaches the tail OTLP emission of `Fn`, so `EmitFastPathSpan` emits the
	// call's one OTLP span at the early return instead: only with `Telemetry`
	// on and the command not high-frequency (the high-frequency
	// classification above already skips tracing). With the feature off this
	// block is absent and the existing Echo path below is unchanged. Respect
	// the existing `TierFileSystem`
	// routing gate so a Node-tier file command still reaches Cocoon. The
	// runtime capability plan is consulted before decoding: only a `Native`
	// route is intercepted here, while a missing capability whose descriptor
	// declares `Fallback::Legacy` returns `None` and falls through to the
	// existing Echo dispatcher below; `Fallback::Unavailable` (and an
	// unregistered degraded fallback) returns a structured error here.
	// Saved-configuration classification: a whole-file `settings.json` write
	// or rename must keep the Echo arm's `CaptureSavedConfiguration` ->
	// `NotifySavedConfiguration` reload notification, so the fast path
	// declines that target and lets the arm below run.
	#[cfg(feature = "ReactorCommands")]
	if !TierRoutesToNode(TierFileSystem, "TierFileSystem")
		&& !SavedConfigurationWire(
			&RunTime.Environment,
			command.as_str(),
			&Arguments,
		) {
		if let Some(Outcome) =
			crate::IPC::ReactorCommands::Dispatch::TryWithContext::Fn(
				command.as_str(),
				&Arguments,
				crate::IPC::ReactorCommands::Plan::Current::Fn(),
				&crate::IPC::ReactorCommands::ExecutionContext::Struct::Create(
					RunTime.clone(),
					ApplicationHandle.clone(),
				),
			)
			.await
		{
			#[cfg(feature = "Telemetry")]
			EmitFastPathSpan(
				command.as_str(),
				OTLPStart,
				Outcome.is_ok(),
				IsHighFrequencyCommand,
			);

			return Outcome;
		}
	}

	// Opt-in `ReactorDomainCommands` fast path. Descriptor-backed non-file
	// domain commands (configuration:*, environment:*, workbench:*, search:*,
	// storage:*, workspaces:*, process:*, window:*, terminal:*, localPty:*,
	// output:*, debug:*, scm:*, commands:*, workingCopy:*, themes:*,
	// keybinding:*, decorations:*, notification:* and progress:* families)
	// decode through typed descriptors
	// and complete through the bounded domain proactor, mirroring the
	// `ReactorCommands` file fast path above. The application runtime and
	// Tauri handle are threaded through the typed execution context so
	// runtime-dependent handlers execute natively; the runtime capability plan
	// is consulted before decoding: `Route::Native` is intercepted here,
	// `Route::Legacy` (or an unplanned capability) returns `None` and falls
	// through to the existing Echo dispatcher below, and `Route::Unavailable`,
	// `Route::Degraded` or a decode error answers a structured `Some(Err(..))`.
	// Like the file fast path this intentionally bypasses Echo submission and
	// cooperative cancellation registration for these commands, and it
	// returns before the per-invocation observation token below is created:
	// the wrapper's `Record::Invoke` sees no coverage receipt and records the
	// outcome exactly once as native. The early-returned outcome never
	// reaches the tail OTLP emission, so `EmitFastPathSpan` emits the call's
	// one OTLP span here with the labels projected for that same native
	// observation (`Record::SpanLabelsForOutcome`, no fallback attributes),
	// only with `Telemetry` on and the command not high-frequency. A wire that
	// falls through keeps the existing token/receipt/span flow unchanged.
	//
	// Tier routing is mirrored per family from the Echo dispatcher below:
	// `storage:*` is never intercepted when `TierStorage` routes to Node,
	// `search:*` when `TierSearch` does, `terminal:*`/`localPty:*` when
	// `TierTerminal` does, `output:*` when `TierOutputChannel` does,
	// `debug:*` when `TierDebug` does, `tasks:*` when `TierTasks` does and
	// `git:*` when `TierSCM` does, so the existing forward-to-Cocoon arms keep
	// ownership. `TierTasks` defaults to Node, so the `tasks:*` rows are only
	// intercepted when the tasks tier is switched to Mountain; `TierSCM`
	// defaults to Mountain, so the `git:*` rows are intercepted natively by
	// default and follow the SCM tier when it routes to Node.
	// `configuration:*`, `environment:*`, `workbench:*`, `workspaces:*`,
	// `commands:*`, `process:*`, `workingCopy:*`, `themes:*`, `window:*`,
	// `keybinding:*`, `decorations:*`, `notification:*`, `progress:*` and the
	// native `scm:*` reads/mutations have no `Tier*` gate on the Echo path, so
	// they stay native here exactly as they do there; `keybinding:*` and
	// `notification:*` reach native routers and `decorations:*`/`progress:*`
	// reach native handler atoms without any forward-to-Cocoon guard.
	// The provider-relay wires whose Echo arms always or sometimes forward to
	// Cocoon are never admitted: `auth:*` (all four wires forward
	// unconditionally even when `TierAuth` is native),
	// `scm:createSourceControl` (forwards unconditionally),
	// `debug:startDebugging` / `debug:stopDebugging` (run their native effect
	// and then always relay to Cocoon), `debug:getSessions` (relays to Cocoon
	// whenever the native provider tracks no sessions) and `decorations:get`
	// (queries a Cocoon decoration provider on a cache miss, and has no
	// descriptor row). The Task router's `tasks:fetchTasks` and
	// `tasks:taskExecutions` are native when `TierTasks` is native but have no
	// Vocabulary/Channel constant or descriptor row yet, so they stay on Echo
	// as well. Note that the high-frequency acknowledgement short-circuit above
	// already returns for `configuration:onDidChange`, `output:append`,
	// `themes:getColorTheme`, `progress:report`, the command registry stubs
	// and the native-tier `storage:*` event wires; this hook serves the
	// remaining reachable domain wires and any future descriptor-backed row
	// in the same families. With the feature off this block is absent and the
	// existing Echo path below is unchanged.
	#[cfg(feature = "ReactorDomainCommands")]
	if DomainFastPathApplies(
		command.as_str(),
		DomainFastPathTier {
			StorageToNode:TierRoutesToNode(TierStorage, "TierStorage"),

			SearchToNode:TierRoutesToNode(TierSearch, "TierSearch"),

			TerminalToNode:TierRoutesToNode(TierTerminal, "TierTerminal"),

			OutputToNode:TierRoutesToNode(
				TierOutputChannel,
				"TierOutputChannel",
			),

			DebugToNode:TierRoutesToNode(TierDebug, "TierDebug"),

			TasksToNode:TierRoutesToNode(TierTasks, "TierTasks"),

			GitToNode:TierRoutesToNode(TierSCM, "TierSCM"),
		},
	) {
		if let Some(Outcome) =
			crate::IPC::ReactorDomainCommands::Dispatch::TryWithContext::Fn(
				command.as_str(),

				&Arguments,

				crate::IPC::ReactorDomainCommands::Plan::Current::Fn(),

				&crate::IPC::ReactorDomainCommands::ExecutionContext::Struct::Create(
				RunTime.clone(),

				ApplicationHandle.clone(),
			),
			)
			.await
		{
			#[cfg(feature = "Telemetry")]
			EmitFastPathSpan(
				command.as_str(),

				OTLPStart,

				Outcome.is_ok(),

				IsHighFrequencyCommand,
			);

			return Outcome;
		}
	}

	// Tag the pending IPC with its priority lane and submit the dispatch
	// future: with `ReactorLanes` it is admitted on the matching bounded lane
	// and spawned directly on Tokio, without an Echo hop; with the feature off
	// it goes to Echo at the resolved priority. Results flow back through a
	// oneshot channel either way so the Tauri caller still awaits a plain
	// `Result<Value, String>`.
	// Cancellation admission. `CorrelationID` is the id the sender stamped on
	// the invoke; the `Cancel` envelope names the same id. The gate refuses a
	// request the envelope already tombstoned, and registers the rest so the
	// dispatch task can stop at its first boundary and a handler can bind its
	// internal id (see `IPC::Cancellation`). The high-frequency stubs above
	// return before this point: they have no tail to cancel, and registering
	// thousands of `logger:log` calls per boot would churn the table for
	// nothing.
	let Cancellation = crate::IPC::Cancellation::Admit::Fn(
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

	let (ResultSender, ResultReceiver) =
		tokio::sync::oneshot::channel::<Result<Value, String>>();

	let DispatchAppHandle = ApplicationHandle.clone();

	let DispatchRuntime = RunTime.clone();

	let DispatchCommand = command.clone();

	// Per-invocation handoff for the opt-in observation unification: the
	// spawned dispatch task marks this token when the coverage fallback
	// actually handled the command, and the caller's task publishes one
	// receipt after the result arrives so the wrapper's `Record::Invoke`
	// records a native arm only when no fallback observation was recorded.
	#[cfg(all(feature = "ReactorObservation", feature = "ReactorCoverage"))]
	let ObservationToken =
		crate::IPC::ReactorObservation::Invocation::Token::New(&command);

	#[cfg(all(feature = "ReactorObservation", feature = "ReactorCoverage"))]
	let DispatchObservationToken = ObservationToken.clone();

	// Bound to a name so the cancellation scope can wrap it without
	// re-indenting the match below.

	let Dispatch = crate::IPC::Cancellation::Scoped::Fn(
		Cancellation.Scope.clone(),
		async move {
			let ApplicationHandle = DispatchAppHandle;

			let RunTime = DispatchRuntime;

			let command = DispatchCommand;

			let Arguments = Arguments;

			// First cancellation boundary: a `Cancel` that arrived while the
			// task sat in the scheduler queue stops the work before the match
			// runs. Everything admitted after this point is a genuine
			// mid-flight cancel, which only a family with its own stop verb
			// can act on.
			if crate::IPC::Cancellation::IsCancelled::Fn(&DispatchToken) {
				dev_log!(
					"ipc",
					"invoke: {} cancelled before the handler started (id={:?})",
					command,
					DispatchLogCorrelation
				);

				let _ =
					ResultSender.send(Err("IPC request was cancelled before \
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

				(rt, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
					dev_log!($tag, "{}", $msg);

					$Fn(RunTime.clone(), $Arguments).await
				}};

				(rt, $tag:literal, $msg:expr, $Fn:path) => {{
					dev_log!($tag, "{}", $msg);

					$Fn(RunTime.clone()).await
				}};

				(app, $tag:literal, $Fn:path, $Arguments:ident) => {{
					dev_log!($tag, "{}", command);

					$Fn(ApplicationHandle.clone(), $Arguments).await
				}};

				(app, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
					dev_log!($tag, "{}", $msg);

					$Fn(ApplicationHandle.clone(), $Arguments).await
				}};

				(app, $tag:literal, $msg:expr, $Fn:path) => {{
					dev_log!($tag, "{}", $msg);

					$Fn(ApplicationHandle.clone()).await
				}};
			}

			if ResultSender.send(Compositional::Trigger! {
			Match: command.as_str(),


			Rows: {
			// Cocoon bridge. Wind's Node-tier channel calls and Sky's
			// `cocoon:notify` / `cocoon:request` messages travel through
			// `MountainIPCInvoke`; the handlers already own the gRPC relay.
			Common::IPC::Channel::Wire::CocoonNotify => {
				Cocoon::Notify::Fn(Arguments).await
			},

			Common::IPC::Channel::Wire::CocoonRequest => {
				Cocoon::Request::Fn(Arguments).await
			},

			// Electron-main channels the desktop workbench calls that have no
			// Mountain backend: the browser-view service (no embedded browser
			// host in Tauri) and Electron's main storage `getValue` (mapped
			// onto the workspace storage reader).
			"browserView:updateWindowConfiguration" => {
				Discard::Ack::Fn(Reason::New("BrowserView:UpdateWindowConfiguration"))
			},

			// Native MCP discovery environment: VS Code's
			// `NativeMCPDiscoveryHelper:load` feeds the discovery adapters
			// (homedir/platform/config dirs). Returning a partial object made
			// `URI.revive(undefined)` throw in `getFilePath`.
			"NativeMcpDiscoveryHelper:load" => {
				let Home = Hosted::Environment::Read::String("HOME")
					.or_else(|| Hosted::Environment::Read::String("USERPROFILE"))
					.unwrap_or_default();

				let Platform = if Hosted::Platform::Is_MacOS::Const {
					1
				} else if Hosted::Platform::Is_Windows::Const {
					3
				} else {
					2
				};

				Ok(json!({
					"platform": Platform,
					"homedir": { "scheme": "file", "path": Home },
				}))
			},

			// Electron-main metered-connection flag: no browser connection in
			// Tauri, so every setter is acknowledged as a no-op.
			command if command.starts_with("meteredConnection:") => {
				Discard::Ack::Fn(Reason::New("MeteredConnection:SetIsBrowserConnectionMetered"))
			},

			"storage:getValue" => {
				let Key = Arguments
					.first()
					.and_then(|Each| Each.get("key"))
					.and_then(|Each| Each.as_str())
					.map(str::to_owned);

				match Key {
					Some(Key) => {
						StorageGet(RunTime.clone(), vec![Value::String(Key)]).await
					},

					None => Discard::Ack::Fn(Reason::New("Storage:GetValue:MissingKey")),
				}
			},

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

				&& TierRoutesToNode(TierTerminal, "TierTerminal") =>
			{
				forward_to_cocoon!("terminal", command, Arguments)
			},

			_ if command.starts_with("output:")

				&& TierRoutesToNode(
					TierOutputChannel,

					"TierOutputChannel",
				) =>
			{
				forward_to_cocoon!("output", command, Arguments)
			},

			_ if command.starts_with("search:")

				&& TierRoutesToNode(TierSearch, "TierSearch") =>
			{
				forward_to_cocoon!("search", command, Arguments)
			},

			_ if (command.starts_with("tree:")
				|| command.starts_with("tree."))

				&& TierRoutesToNode(TierTreeView, "TierTreeView") =>
			{
				forward_to_cocoon!("tree", command, Arguments)
			},

			// `file:*` has its own gate (`TierFileSystem`) - routing raw file
			// I/O to Cocoon would break disk access since Cocoon has no
			// disk provider. Keep `model:` / `textFile:` under `TierModel`.
			_ if command.starts_with("file:")

				&& TierRoutesToNode(TierFileSystem, "TierFileSystem") =>
			{
				forward_to_cocoon!("file", command, Arguments)
			},

			_ if (command.starts_with("model:")
				|| command.starts_with("textFile:"))

				&& TierRoutesToNode(TierModel, "TierModel") =>
			{
				forward_to_cocoon!("model", command, Arguments)
			},

			_ if (command.starts_with("language:")
				|| command.starts_with("languages:"))

				&& TierRoutesToNode(
					TierLanguageFeatures,

					"TierLanguageFeatures",
				) =>
			{
				forward_to_cocoon!("language", command, Arguments)
			},

			_ if (command.starts_with("debug:")
				|| command.starts_with("extensionhostdebugservice:")
				|| command.starts_with("extensionHostStarter:"))

				&& TierRoutesToNode(TierDebug, "TierDebug") =>
			{
				forward_to_cocoon!("debug", command, Arguments)
			},

			_ if command.starts_with("tasks:")

				&& TierRoutesToNode(TierTasks, "TierTasks") =>
			{
				forward_to_cocoon!("tasks", command, Arguments)
			},

			_ if command.starts_with("auth:")

				&& TierRoutesToNode(TierAuth, "TierAuth") =>
			{
				forward_to_cocoon!("auth", command, Arguments)
			},

			_ if command.starts_with("encryption:")

				&& TierRoutesToNode(TierEncryption, "TierEncryption") =>
			{
				forward_to_cocoon!("encryption", command, Arguments)
			},

			_ if command.starts_with("storage:")

				&& TierRoutesToNode(TierStorage, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			_ if command.starts_with("git:")

				&& TierRoutesToNode(TierSCM, "TierSCM") =>
			{
				forward_to_cocoon!("scm", command, Arguments)
			},

			// Configuration commands (`configuration:*` and
			// `workbench:getConfiguration`) are routed by the single
			// `Configuration::Router::route::Fn` guard arm below; the
			// `VSCodeAPI/workspace/getConfiguration` tile owns the key
			// decision inside `Configuration/Get` and `Configuration/Workbench`.

			// Logger commands - all logger:* are high-frequency and handled in
			// the fast-path short-circuit above. These Echo arms are only
			// reached if `IsHighFrequencyCommand` detection changes; they
			// provide the same dev_log output as the fast-path for safety.
			Store::Foundation::Vocabulary::IPC::Logger_Log | Store::Foundation::Vocabulary::IPC::Logger_Warn | Store::Foundation::Vocabulary::IPC::Logger_Error | Store::Foundation::Vocabulary::IPC::Logger_Info
			| Store::Foundation::Vocabulary::IPC::Logger_Debug | Store::Foundation::Vocabulary::IPC::Logger_Trace => {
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

				Discard::Ack::Fn(Reason::New("Logger:Forwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Logger_Flush
			| Store::Foundation::Vocabulary::IPC::Logger_Set_Level
			| Store::Foundation::Vocabulary::IPC::Logger_Create_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Register_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Deregister_Logger
			| Store::Foundation::Vocabulary::IPC::Logger_Set_Visibility => Discard::Ack::Fn(Reason::New("Logger:StubAck")),

			// `logger:getLevel` - VS Code expects its LogLevel enum:
			// Off=0, Trace=1, Debug=2, Info=3, Warning=4, Error=5 (the
			// `log` crate's LevelFilter numbering is different, so map).
			Store::Foundation::Vocabulary::IPC::Logger_Get_Level => {
				let Level = match log::max_level() {
					log::LevelFilter::Off => 0,

					log::LevelFilter::Trace => 1,

					log::LevelFilter::Debug => 2,

					log::LevelFilter::Info => 3,

					log::LevelFilter::Warn => 4,

					log::LevelFilter::Error => 5,
				};

				Ok(json!(Level))
			},

			// `logger:setLogLevel(level)` - apply the workbench's LogLevel
			// enum to the runtime log filter and forward it to the extension
			// host's logger service so `LogOutputChannel.logLevel` stays
			// current. The workbench LogLevel enum is Off=0, Trace=1, Debug=2,
			// Info=3, Warning=4, Error=5 - the same numeric values the ext
			// host's `$setLogLevel(logLevel, resource?)` expects.
			"logger:setLogLevel" => {
				let mut Level =
					Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

				let mut Resource = Value::Null;

				// Resource-scoped form `[resource, level]`: the first argument
				// is the logger resource and the second is the level.
				if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
					if let Some(ScopedLevel) =
						Arguments.get(1).and_then(|Each| Each.as_u64())

					{
						Level = ScopedLevel;

						Resource = Arguments.first().cloned().unwrap_or(Value::Null);
					}
				}

				let Filter = match Level {
					0 => log::LevelFilter::Off,

					1 => log::LevelFilter::Trace,

					2 => log::LevelFilter::Debug,

					3 => log::LevelFilter::Info,

					4 => log::LevelFilter::Warn,

					5 => log::LevelFilter::Error,

					_ => log::LevelFilter::Info,
				};

				log::set_max_level(Filter);

				let Payload = if Resource.is_null() {
					json!([Level])
				} else {
					json!([Level, Resource])
				};

				NotifyCocoon!(
					"cocoon-main".to_string(),

					"ExtHostLoggerService$setLogLevel".to_string(),

					Payload
				);

				Discard::Ack::Fn(Reason::New("Logger:LevelApplied"))
			},

			// Return the registered logger resources so the VS Code Output
			// view can iterate the result without crashing on null.
			Store::Foundation::Vocabulary::IPC::Logger_Get_Registered_Loggers => {
		Ok(json!(LoggerRegistry::Table::List::Fn()))
			},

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
			Store::Foundation::Vocabulary::IPC::File_Read if Arguments.first().is_some_and(Value::is_number) => {
				FileReadFd(Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Read | Store::Foundation::Vocabulary::IPC::File_Read_File => FileReadNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Write if Arguments.first().is_some_and(Value::is_number) => {
				FileWriteFd(Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Write | Store::Foundation::Vocabulary::IPC::File_Write_File => {
				// Direct settings.json saves from the workbench editor update the
				// file without going through UpdateConfigurationValue; reload and
				// notify extensions when the user settings file changed.
				let Target = Arguments.first().cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileWriteNative(Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File_Stat => FileStatNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Exists => FileExistsNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Delete => {
				FileDeleteNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Copy => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Move | Store::Foundation::Vocabulary::IPC::File_Rename => {
				let Target = Arguments.get(1).cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileRenameNative(RunTime.clone(), Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			// `file:renameFileAtomic` - overwrite-aware atomic rename used by
			// the workbench's disk file-system provider client.
			"file:renameFileAtomic" => {
				let Target = Arguments.get(1).cloned().unwrap_or(Value::Null);

				let Previous = CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileRenameAtomic(RunTime.clone(), Arguments).await;

				if Outcome.is_ok() {
					if let Some(PreviousText) = Previous {
						NotifySavedConfiguration(&RunTime.Environment, &PreviousText, &Target).await;
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File_Mkdir => {
				FileMkdirNative(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Readdir => FileReaddirNative(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Read_Binary => {
				FileReadBinary(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::File_Write_Binary => {
				FileWriteBinary(RunTime.clone(), Arguments).await
			},

			// File watcher channel methods - `DiskFileSystemProvider`
			// opens `watch` / `unwatch` channel calls to receive file
			// events.
			Store::Foundation::Vocabulary::IPC::File_Watch => FileWatch(RunTime.clone(), Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Unwatch => FileUnwatch(RunTime.clone(), Arguments).await,

			// Storage commands. VS Code's
			// `ApplicationStorageDatabaseClient` channel methods are
			// `getItem` / `updateItem` / `optimize` / `close` /
			// `isUsed`; the shorter `storage:get` / `storage:set` are
			// Mountain-native conveniences. All route through the
			// same ApplicationState storage backing.
			//
			// TierStorage gate: `TierStorage=Node` forwards every
			// storage:* call to Cocoon (vscode.ExtensionContext's
			// globalState/workspaceState lives there too). Default
			// is Mountain - ApplicationState in-memory map with the
			// MementoStore (over Hosted::Persistence) crash-safe boot
			// hydration and the debounced disk writer.
			Store::Foundation::Vocabulary::IPC::Storage_Get
			| Store::Foundation::Vocabulary::IPC::Storage_Set
			| Store::Foundation::Vocabulary::IPC::Storage_Get_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Update_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Optimize
			| Store::Foundation::Vocabulary::IPC::Storage_Is_Used
			| Store::Foundation::Vocabulary::IPC::Storage_Close
			| Store::Foundation::Vocabulary::IPC::Storage_Delete
			| Store::Foundation::Vocabulary::IPC::Storage_Keys
			| Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items
			| Store::Foundation::Vocabulary::IPC::Storage_Log_Storage
				if TierRoutesToNode(TierStorage, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Storage_Get => StorageGet(RunTime.clone(), Arguments).await,

			Store::Foundation::Vocabulary::IPC::Storage_Set => StorageSet(RunTime.clone(), Arguments).await,

			// Workbench services poll this on every theme / scope
			// change; suppress the bare banner and rely on the IPC
			// `invoke:`/`done:` summary for volume + latency.
			Store::Foundation::Vocabulary::IPC::Storage_Get_Items => {
				call!(
					rt,

					"storage-verbose",

					Store::Foundation::Vocabulary::IPC::Storage_Get_Items,

					StorageGetItems,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Storage_Update_Items => {
				call!(
					rt,

					"storage-verbose",

					Store::Foundation::Vocabulary::IPC::Storage_Update_Items,

					StorageUpdateItems,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Storage_Optimize => {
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

				crate::Environment::Transport::StorageProvider::Debouncer::FlushPendingWrites::Fn(
					GlobalPath,

					WorkSpacePath,

					GlobalData,

					WorkSpaceData,
				)
				.await;

				Discard::Ack::Fn(Reason::New("Storage:Flushed"))
			},

			Store::Foundation::Vocabulary::IPC::Storage_Is_Used => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage_Is_Used);

				StorageIsUsed(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::Storage_Close => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage_Close);

				Discard::Ack::Fn(Reason::New("Storage:Closed"))
			},

			// Stock VS Code exposes `onDidChangeItem` / `logStorage` as
			// channel events. Mirror the high-frequency path: emit the
			// payload as `sky://storage/changed` so Wind's listen() bridge
			// observes the change, then acknowledge the listen-request.
			Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items | Store::Foundation::Vocabulary::IPC::Storage_Log_Storage => {
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				Discard::Ack::Fn(Reason::New("Storage:EventAck"))
			},

			// Environment commands
			Store::Foundation::Vocabulary::IPC::Environment_Get => {
				call!(
					rt,

					"config",

					Store::Foundation::Vocabulary::IPC::Environment_Get,

					EnvironmentGet,

					Arguments
				)
			},

			// `env:asExternalUri` / `env:resolveExternalUri` - VS Code resolves
			// extension-provided URIs through these before opening them
			// externally or embedding them in webviews. VS Code's
			// `URI.revive()` destructures the URI payload: { scheme, authority,
			// path, query, fragment }. Resolve through the shared tunnel/remote
			// resolver so this path agrees with `Window.AsExternalURI` and the
			// generic-request `asExternalUri` provider, and return the shared
			// `Components` shape (including the resolved `uri` string).
			Store::Foundation::Vocabulary::IPC::Env_As_External_URI | Store::Foundation::Vocabulary::IPC::Env_Resolve_External_URI => {
				let URIStr = ArgString(&Arguments, 0);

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
						match crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::ResolveWithTunnel::Fn(
							&Parsed,

							&RunTime.Environment,
						)
						.await
						{
							Ok(Resolved) => Ok(
								crate::RPC::CocoonService::Protocol::GenericRequest::Providers::AsExternalURI::Resolution::Components::Fn(
									&Resolved,
								),
							),

							Err(Why) => Err(format!(
								"asExternalUri: {} ({})",

								URIStr, Why
							)),
						}
					},

					Err(Why) => {
						Err(format!("invalid URI: {} ({})", URIStr, Why))
					},
				}
			},

			// Native host commands
			Store::Foundation::Vocabulary::IPC::Native_Show_Item_In_Folder => {
				ShowItemInFolder(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::Native_Open_External => {
				OpenExternal(RunTime.clone(), Arguments).await
			},

			// Diagnostic: webview -> Mountain dev-log bridge.
			// First arg is a tag ("boot", "extService", ...), second is the
			// message, rest are optional structured fields we stringify.
			// Added so workbench.js can surface diagnostic state into the
			// same Mountain.dev.log that carries Rust-side events.
			Store::Foundation::Vocabulary::IPC::Diagnostic_Log => {
				let Tag = ArgStringOr(&Arguments, 0, "webview");

				let Message = ArgString(&Arguments, 1);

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

				let mut Recorded = false;

				// Structured envelope: another Element's diagnostic sink sent a
				// `Render_JSON` record as the message. Reuse its stable code,
				// fields and correlation IDs when the code is in the shared
				// registry; unknown envelopes fall through to the legacy path.
				if let Ok(Envelope) =
					serde_json::from_str::<serde_json::Value>(&Message)

				{
					if let Some(Code) = Envelope
						.get("code")
						.and_then(|Value| Value.as_str())
						.and_then(Hosted::Diagnostic::Code::From_Str)

					{
						let Text = Envelope
							.get("message")
							.and_then(|Value| Value.as_str())
							.unwrap_or_default();

						let OwnedFields:Vec<(String, String)> = Envelope
							.get("fields")
							.and_then(|Value| Value.as_object())
							.map(|Map| {
								Map.iter()
									.map(|(Key, Value)| {
										(
											Key.clone(),

											Value
												.as_str()
												.map(str::to_string)
												.unwrap_or_else(|| {
													Value.to_string()
												}),
										)
									})
									.collect()
							})
							.unwrap_or_default();

						let Fields:Vec<(&str, &str)> = OwnedFields
							.iter()
							.map(|(Key, Value)| {
								(Key.as_str(), Value.as_str())
							})
							.collect();

						let Correlation = Hosted::Diagnostic::Correlation {
							SessionID: Envelope
								.get("sessionID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),

							RunID: Envelope
								.get("runID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),

							RequestID: Envelope
								.get("requestID")
								.and_then(|Value| Value.as_str())
								.map(str::to_string),
						};

						// swallow-policy: justified: Diagnostic Log Event_With_Correlation returns the record; not a failure
						let _ = Hosted::Diagnostic::Log::Event_With_Correlation(
							Correlation,

							Code,

							Text,

							&Fields,
						);

						Recorded = true;
					}
				}

				if !Recorded {
					if Message.starts_with("error: ") {
						Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogError,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					} else if Message.starts_with("warn: ") {
						Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogWarning,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					} else {
						Hosted::Diagnostic_Verbose!(
							Hosted::Diagnostic::Code::MountainDiagnosticLogMessage,

							"{}",

							&Message;
							"extras" => Extras.trim(),

							"tag" => &Tag
						);
					}
				}

				dev_log!("diagnostic", "[{}] {}{}", Tag, Message, Extras);

				Discard::Ack::Fn(Reason::New("Diagnostic:Logged"))
			},

			// `diagnostic:getBootMarks` - webview performance-mark round-trip:
			// emit a request id, wait (1500 ms) for the Sky listener to answer
			// through `diagnostic:bootMarksResponse`.
			Store::Foundation::Vocabulary::IPC::Diagnostic_Get_Boot_Marks => {
				Diagnostic::BootMarks::Dispatch::Get::Fn(ApplicationHandle.clone()).await
			},

			// The webview's answer to the boot-marks request.
			"diagnostic:bootMarksResponse" => {
				Diagnostic::BootMarks::Dispatch::Respond::Fn(Arguments).await
			},

			// Command registry commands. Stock VS Code
			// `MainThreadCommands` / `CommandService` channel methods
			// are `executeCommand` and `getCommands`; Mountain's
			// Effect-TS rail uses `execute` / `getAll`. Alias both.
			Store::Foundation::Vocabulary::IPC::Commands_Execute | Store::Foundation::Vocabulary::IPC::Commands_Execute_Command => {
				CommandsExecute(RunTime.clone(), Arguments).await
			},

			Store::Foundation::Vocabulary::IPC::Commands_Get_All | Store::Foundation::Vocabulary::IPC::Commands_Get_Commands => {
				call!(rt, "commands", CommandsGetAll)
			},

			// Register/unregister from a side-car channel perspective
			// is a no-op: Cocoon sends `$registerCommand` via gRPC
			// (handled elsewhere). Ack Null so the workbench side
			// doesn't hang on a promise.
			Store::Foundation::Vocabulary::IPC::Commands_Register_Command
			| Store::Foundation::Vocabulary::IPC::Commands_Unregister_Command
			| Store::Foundation::Vocabulary::IPC::Commands_On_Did_Register_Command
			| Store::Foundation::Vocabulary::IPC::Commands_On_Did_Execute_Command => Discard::Ack::Fn(Reason::New("Commands:RegistryAck")),

			// Extension host commands - routed through ExtensionsRouter
			command if command.starts_with("extensions:") => {
				Extensions::ExtensionsRouter::Routing::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Singular `extension:*` compatibility aliases (the handler
			// registry's path-derived spelling). Rewrite onto the plural
			// family so install/uninstall/getManifest share one implementation.
			command if command.starts_with("extension:") => {
				let Rewritten = match command {
					"extension:zIP" => String::from("extensions:zip"),

					_ => command.replacen("extension:", "extensions:", 1),
				};

				Extensions::ExtensionsRouter::Routing::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&Rewritten,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Grove service registry commands (Spine JSON): registerService,
			// updateService, heartbeat, unregisterService, getServiceInfo,
			// getAllServices. `Grove::Contract::Route` answers ServiceRegistrationResult
			// or ServiceRegistration JSON; unknown `grove:*` commands refuse.
			command if command.starts_with("grove:") => {
	Grove::Contract::Route::Fn(&command, &Arguments)
					.unwrap_or_else(|| Err(format!("Unhandled grove command: {}", command)))
			},

			// Main-process `webview` channel (R5): find-in-frame requests are
			// forwarded to the renderer as Tauri events; the renderer bridge
			// performs the find and publishes `onFoundInFrame`.
			command if command.starts_with("webview:") => {
				Webview::Route::Fn(&ApplicationHandle, &command, &Arguments)
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: webview.{}",

							command.trim_start_matches("webview:")
						))
					})
			},

			// Profile-storage change listener: event-only channel
			// (`onDidChange` is delivered through ChannelServer listeners);
			// direct calls have no handler.
			command if command.starts_with("profileStorageListener:") => {
				Err(format!(
					"Method not found: profileStorageListener.{} (event-only \
					 channel)",
					command.trim_start_matches("profileStorageListener:")
				))
			},

			// StubRows channels served from Mountain so Wind can drop the
			// inert rows: keyboardLayout, externalTerminal, sign,
			// userDataProfiles, watcher, urlHandler and the MCP channels.
			command if command.starts_with("keyboardLayout:") => {
				KeyboardLayout::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: keyboardLayout.{}",

						command.trim_start_matches("keyboardLayout:")
					))
				})
			},

			command if command.starts_with("externalTerminal:") => {
				ExternalTerminal::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: externalTerminal.{}",

						command.trim_start_matches("externalTerminal:")
					))
				})
			},

			command if command.starts_with("sign:") => {
				Sign::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sign.{}",

						command.trim_start_matches("sign:")
					))
				})
			},

			command if command.starts_with("userDataProfiles:") => {
				UserDataProfiles::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataProfiles.{}",

						command.trim_start_matches("userDataProfiles:")
					))
				})
			},

			command if command.starts_with("watcher:") => {
				Watcher::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: watcher.{}",

						command.trim_start_matches("watcher:")
					))
				})
			},

			command if command.starts_with("urlHandler:") => {
				URLHandler::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: urlHandler.{}",

						command.trim_start_matches("urlHandler:")
					))
				})
			},

			// URL service channel (`url`): `open` opens through registered
			// extension openers or the platform opener; `create` builds the
			// URI; `registerHandler` acks. `url:registerExternalUriOpener`
			// stays owned by its constant arm below.
			command
				if command.starts_with("url:")

					&& command != Store::Foundation::Vocabulary::IPC::URL_Register_External_URI_Opener =>
			{
				URLService::Route::Fn(RunTime.clone(), &command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: url.{}",

							command.trim_start_matches("url:")
						))
					})
			},

			command
				if command.starts_with("mcpManagement:")

					|| command.starts_with("mcpWorkbenchManagement:")

					|| command.starts_with("mcpGalleryManifest:")

					|| command.starts_with("NativeMcpDiscoveryHelper:") =>
			{
				MCP::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			command if command.starts_with("mcpGateway:") => {
				Err(format!(
					"Method not found: mcpGateway.{}",

					command.trim_start_matches("mcpGateway:")
				))
			},

			// Checksum channel: SHA-256 hex of the string argument.
			command if command.starts_with("checksum:") => {
				Checksum::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: checksum.{}",

						command.trim_start_matches("checksum:")
					))
				})
			},

			// Telemetry appender channels: local log forwarding only.
			command
				if command.starts_with("telemetryAppender:")

					|| command.starts_with("customEndpointTelemetry:") =>
			{
				Telemetry::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// Policy channel: empty policy registry.
			command if command.starts_with("policy:") => {
				Policy::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: policy.{}",

						command.trim_start_matches("policy:")
					))
				})
			},

			// Utility process worker channel: accepted with no worker process.
			command if command.starts_with("utilityProcessWorker:") => {
				UtilityProcessWorker::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: utilityProcessWorker.{}",

						command.trim_start_matches("utilityProcessWorker:")
					))
				})
			},

			// Remote tunnel channel: disconnected state.
			command if command.starts_with("remoteTunnel:") => {
				RemoteTunnel::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: remoteTunnel.{}",

						command.trim_start_matches("remoteTunnel:")
					))
				})
			},

			// Playwright automation channel: no automation engine attached.
			command if command.starts_with("playwright:") => {
				Playwright::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: playwright.{}",

						command.trim_start_matches("playwright:")
					))
				})
			},

			// User data sync family: no provider/account configured; state-
			// changing sync operations are refused, reads report empty state.
			command
				if command.starts_with("userDataSync:")

					|| command.starts_with("userDataSyncAccount:")

					|| command.starts_with("userDataSyncStoreManagement:")

					|| command.starts_with("userDataAutoSync:")

					|| command.starts_with("userDataSyncMachines:")

					|| command.starts_with("IUserDataSyncResourceProviderService:") =>
			{
				UserDataSync::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// User data sync util channel: documented defaults.
			command if command.starts_with("userDataSyncUtil:") => {
				UserDataSyncUtil::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataSyncUtil.{}",

						command.trim_start_matches("userDataSyncUtil:")
					))
				})
			},

			// Shared web content extractor channel: no extractor available.
			command if command.starts_with("sharedWebContentExtractor:") => {
				SharedWebContentExtractor::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sharedWebContentExtractor.{}",

						command.trim_start_matches("sharedWebContentExtractor:")
					))
				})
			},

			// Language pack channel: no packs configured/installed.
			command if command.starts_with("languagePacks:") => {
				LanguagePacks::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languagePacks.{}",

						command.trim_start_matches("languagePacks:")
					))
				})
			},

			// Extension tips channel: no tips provider configured.
			command if command.starts_with("extensionTipsService:") => {
				ExtensionTipsService::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionTipsService.{}",

						command.trim_start_matches("extensionTipsService:")
					))
				})
			},

			// Language detection channel: no detection model configured.
			command if command.starts_with("languageDetection:") => {
				LanguageDetection::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languageDetection.{}",

						command.trim_start_matches("languageDetection:")
					))
				})
			},

			// Diagnostics channel: real system/performance info via sysinfo.
			command if command.starts_with("diagnostics:") => {
				Diagnostics::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: diagnostics.{}",

						command.trim_start_matches("diagnostics:")
					))
				})
			},

			// Browser view group channel: single Tauri webview, no Electron views.
			command if command.starts_with("browserViewGroup:") => {
				BrowserViewGroup::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: browserViewGroup.{}",

						command.trim_start_matches("browserViewGroup:")
					))
				})
			},

			// Extension gallery manifest channel: process-local setter.
			command if command.starts_with("extensionGalleryManifest:") => {
				ExtensionGalleryManifest::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionGalleryManifest.{}",

						command.trim_start_matches("extensionGalleryManifest:")
					))
				})
			},

			// Extension gallery channel family (`extensionGallery:*` /
			// `extensionsGallery:*`): manifest and gallery service requests
			// delegate to `ExtensionManagement::Gallery`.
			command
				if command.starts_with("extensionGallery:")

					|| command.starts_with("extensionsGallery:") =>
			{
				Extensions::GalleryManifest::Contract::Route::Fn(&command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: {}",

							command.replacen(':', ".", 1)
						))
					})
			},

			// Product channel family: product configuration and host version.
			command if command.starts_with("product:") => {
				Product::ProductRouter::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: product.{}",

						command.trim_start_matches("product:")
					))
				})
			},

			// V8 inspector profiling channel: process-local start/stop timestamps.
			command if command.starts_with("v8InspectProfiling:") => {
				V8InspectProfiling::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: v8InspectProfiling.{}",

						command.trim_start_matches("v8InspectProfiling:")
					))
				})
			},

			// Test results channel: process-local results list.
			command if command.starts_with("test:") => {
				TestResults::Route::Fn(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: test.{}",

						command.trim_start_matches("test:")
					))
				})
			},

			// Download channel - routed through Download
			command if command.starts_with("download:") => {
				Download::route::Fn(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Output channel commands - routed through OutputRouter
			command if command.starts_with("output:") => {
				Output::OutputRouter::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Text model + textFile commands - routed through ModelRouter
			command
				if command.starts_with("textFile:")

					|| command.starts_with("model:")

					|| command.starts_with("text:")

					|| command == Store::Foundation::Vocabulary::IPC::Workspace_Open_Text_Document =>
			{
				Model::ModelRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Storage commands (additional)
			Store::Foundation::Vocabulary::IPC::Storage_Delete => {
				call!(rt, "storage", Store::Foundation::Vocabulary::IPC::Storage_Delete, StorageDelete, Arguments)
			},

			Store::Foundation::Vocabulary::IPC::Storage_Keys => {
				dev_log!("storage", "{}", Store::Foundation::Vocabulary::IPC::Storage_Keys);

				StorageKeys(RunTime.clone()).await
			},

			// Progress commands
			Store::Foundation::Vocabulary::IPC::Progress_Begin => {
				call!(
					app,

					"progress",

					Store::Foundation::Vocabulary::IPC::Progress_Begin,

					ProgressBegin,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Progress_Report => {
				call!(
					app,

					"progress",

					Store::Foundation::Vocabulary::IPC::Progress_Report,

					ProgressReport,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Progress_End => {
				call!(app, "progress", Store::Foundation::Vocabulary::IPC::Progress_End, ProgressEnd, Arguments)
			},

			// QuickInput commands
			Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Quick_Pick => {
				call!(
					rt,

					"quickinput",

					Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Quick_Pick,

					QuickInputShowQuickPick,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Input_Box => {
				call!(
					rt,

					"quickinput",

					Store::Foundation::Vocabulary::IPC::Quick_Input_Show_Input_Box,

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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Extension host commands - routed through ExtensionHostRouter
			command
				if command.starts_with("extensionHostStarter:")

					|| command.starts_with("extensionhostdebugservice:")

					|| command == Store::Foundation::Vocabulary::IPC::Cocoon_Extension_Host_Message =>
			{
				ExtensionHost::ExtensionHostRouter::route::Fn(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// `workspace:find` (Wind swallow rule) and `workspace:findFiles`
			// (Grove's vscode.workspace.findFiles bridge) share the search
			// file-finder. Accept the positional include/exclude shape and the
			// `{ include, exclude }` object shape.
			"workspace:find" | "workspace:findFiles" => {
				let Object = Arguments
					.first()
					.and_then(Value::as_object)
					.map(|Object| {
						(
							Object.get("include").cloned(),

							Object.get("exclude").cloned(),
						)
					});

				let Effective = match Object {
					Some((Include, Exclude)) => vec![
						Include
							.filter(|Value| !Value.is_null())
							.unwrap_or_else(|| json!("**/*")),
						Exclude.unwrap_or(Value::Null),
					],

					None => {
						if Arguments.is_empty() {
							vec![json!("**/*")]
						} else {
							Arguments
						}
					},
				};

				SearchFindFiles(RunTime.clone(), Effective).await
			},

			// Decorations commands
			Store::Foundation::Vocabulary::IPC::Decorations_Get => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations_Get,

					DecorationsGet,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations_Get_Many => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations_Get_Many,

					DecorationsGetMany,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations_Set => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations_Set,

					DecorationsSet,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Decorations_Clear => {
				call!(
					rt,

					"decorations",

					Store::Foundation::Vocabulary::IPC::Decorations_Clear,

					DecorationsClear,

					Arguments
				)
			},

			// WorkingCopy commands
			Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty => {
				call!(
					rt,

					"workingcopy",

					Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty,

					WorkingCopyIsDirty,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty => {
				call!(
					rt,

					"workingcopy",

					Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty,

					WorkingCopySetDirty,

					Arguments
				)
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty => {
				dev_log!("workingcopy", "{}", Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty);

				WorkingCopyGetAllDirty(RunTime.clone()).await
			},

			Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count => {
				dev_log!("workingcopy", "{}", Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count);

				WorkingCopyGetDirtyCount(RunTime.clone()).await
			},

			// Keybinding commands - routed through KeybindingRouter
			command if command.starts_with("keybinding:") => {
				KeybindingRoute(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Label commands - routed through LabelRouter
			command if command.starts_with("label:") => {
				Label::route(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Navigation history commands - routed through HistoryRouter
			command if command.starts_with("history:") => {
				History::route(
					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Notification commands - routed through NotificationRouter
			command if command.starts_with("notification:") => {
				Notification::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// `nativeDialog:*` - the standalone dialog atoms (the same
			// implementations NativeHost delegates to).
			command if command.starts_with("nativeDialog:") => {
				match command {
					"nativeDialog:showOpenDialog" => {
						NativeDialog::ShowOpenDialog::Fn(
							ApplicationHandle.clone(),

							Arguments,
						)
						.await
					},

					"nativeDialog:parseDialogFilters" => {
						let Options = Arguments
							.first()
							.cloned()
							.unwrap_or(Value::Null);

						let Filters =
							NativeDialog::ParseDialogFilters::Fn(&Options);

						Ok(json!(Filters
							.into_iter()
							.map(|Filter| json!({
								"extensions": Filter.Extensions,
								"name": Filter.Name,
							}))
							.collect::<Vec<_>>()))
					},

					_ => Err(format!(
						"Method not found: nativeDialog.{}",

						command.trim_start_matches("nativeDialog:")
					)),
				}
			},

			// Extension lock commands - one exclusive lock per extension id
			// across every window (`IExtensionLockService`).
			command if command.starts_with("extensionLock:") => {
				ExtensionLock::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Managed settings channels - the desktop workbench reads the
			// well-known managed-settings.json file and the OS-native policy
			// store through these.
			command
				if command.starts_with("nativeManagedSettings:")

					|| command.starts_with("fileManagedSettings:")

					|| command.starts_with("managedSettings:") =>
			{
				ManagedSettings::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
			},

			// Configuration commands - routed through ConfigurationRouter
			// Also handles environment:get and workbench:getConfiguration
			command
				if command.starts_with("configuration:")

					|| command == Store::Foundation::Vocabulary::IPC::Environment_Get
					|| command == Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration =>
			{
				Configuration::Router::route::Fn(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled::Fn(&command))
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
				// Return the live effective configuration object: the merged
				// base, every open folder's workspaceFolder layer in index
				// order, and the in-memory `Memory` layer (shared read helper).
				let Config = crate::Environment::Workspace::ConfigurationProvider::Loading::Paths::EffectiveConfigurationForRead::Fn(
					RunTime.Environment.as_ref(),

					None,
				)
				.await
				.unwrap_or_else(|_| {
					RunTime
						.Environment
						.ApplicationState
						.Configuration
						.GetGlobalConfiguration()
				});

				Ok(Config)
			},

			"mountain_get_services_status" => {
				let CocoonConnected =
					crate::Vine::Client::Connection::IsClientConnected::Fn("cocoon-main");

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
					.GetWorkSpaceFolders()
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
			Store::Foundation::Vocabulary::IPC::File_Realpath => FileRealpath(Arguments).await,

			Store::Foundation::Vocabulary::IPC::File_Open => {
				// Buffered saves (file:open -> file:write numeric fd ->
				// file:close) bypass the whole-file write hooks below. Capture
				// the previous user settings text before the descriptor is
				// created (create:true truncates) and remember it for
				// file:close, where NotifySavedConfiguration diffs the file now
				// on disk and notifies Sky/Cocoon once.
				let Target = Arguments.first().cloned().unwrap_or(Value::Null);

				let Previous =
					CaptureSavedConfiguration(&RunTime.Environment, &Target).await;

				let Outcome = FileOpenFd(Arguments).await;

				if let (Some(PreviousText), Ok(FdValue)) = (Previous, &Outcome) {
					if let Some(Fd) = FdValue.as_u64() {
						RecordPendingFdConfigurationSave(
							Fd,

							PreviousText,

							Target,
						);
					}
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File_Close => {
				let Fd =
					Arguments.first().and_then(Value::as_u64).unwrap_or(0);

				let Outcome = FileCloseFd(Arguments).await;

				if let Some((PreviousText, Target)) =
					TakePendingFdConfigurationSave(Fd)

				{
					NotifySavedConfiguration(
						&RunTime.Environment,

						&PreviousText,

						&Target,
					)
					.await;
				}

				Outcome
			},

			Store::Foundation::Vocabulary::IPC::File_Clone_File => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			// =====================================================================

			// Wind's `Files/Live.ts` calls `UserInterface.ShowOpenDialog` via
			// IPC and expects a bare `string[]` (file paths). The
			// `NativeShowOpenDialog` handler returns `{ canceled, filePaths }`.
			// Unwrap here so Wind's `Array.isArray(Result) ? Result : []`
			// finds the array rather than silently falling back to `[]`.
			// Wind's dialog redirects (`dialog:showOpenDialog`/`showOpenDialog`)
			// land on the same handler.
			"UserInterface.ShowOpenDialog"
			| "dialog:showOpenDialog"
			| "showOpenDialog" => {
				match NativeShowOpenDialog(ApplicationHandle.clone(), Arguments)
					.await
				{
					Ok(Response) => {
						let Paths = M!(Response
							|> Key("filePaths")
							|> Listed
							|> Map(|V| V.clone())
							|> Default);

						Ok(Value::Array(Paths))
					},

					Err(Error) => Err(Error),
				}
			},

			// Wind's `Files/Live.ts` calls `UserInterface.ShowSaveDialog` via
			// IPC and expects a bare path string (or undefined).
			// Wind's dialog redirects (`dialog:showSaveDialog`/`showSaveDialog`)
			// land on the same handler.
			"UserInterface.ShowSaveDialog"
			| "dialog:showSaveDialog"
			| "showSaveDialog" => {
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
			Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count => Ok(json!(1)),

			// `window:setTitle` - explicit title override from extensions
			// or the workbench title service.
			Store::Foundation::Vocabulary::IPC::Window_Set_Title => {
				dev_log!("window", "{}", command);

				let Title = ArgString(&Arguments, 0);

				match Title.is_empty() {
					false => {
						match ApplicationHandle.get_webview_window("main") {
							Some(Win) => {
								// swallow-policy: justified: window may already be closed; title update failure is an expected failure
								let _ = Win.set_title(&Title);
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Window:TitleSet"))
			},

			// `window:setZoom` / `window:getZoom` - real native webview zoom
			// backed by Tauri's `WebviewWindow::set_zoom` and the workspace
			// `WindowStateDTO.ZoomLevel`. Literal wire names: the Common
			// Channel registry does not carry them yet; Wind's `webFrame`
			// calls these exact names and keeps the `--zoom-level` CSS
			// property as a browser fallback.
			"window:setZoom" => {
				dev_log!("window", "window:setZoom");

				#[cfg(not(feature = "ReactorWorkspaceState"))]
				{
				NativeHost::Window::Chrome::WindowExtras::Set_Zoom::Fn(
					&ApplicationHandle,

					&RunTime,

					&Arguments,
				)
				}

				#[cfg(feature = "ReactorWorkspaceState")]
				{
					NativeHost::Window::Chrome::WindowExtras::Set_Zoom::Fn(
						&ApplicationHandle,

						&RunTime,

						&Arguments,
					)
					.await
				}
			},

			"window:getZoom" => {
				NativeHost::Window::Chrome::WindowExtras::Get_Zoom::Fn(&ApplicationHandle, &RunTime)
			},

			// Electron BrowserView management - not applicable under Tauri.
			// updateKeybindings/updateTheme/updateConfiguration forward the
			// payload to Sky so webview overlays receive live config updates.
			// openDevTools/closeDevTools are no-ops (devtools are native).
			Store::Foundation::Vocabulary::IPC::Browser_View_Update_Keybindings => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/keybindings-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:KeybindingsForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View_Update_Theme => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/theme-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:ThemeForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View_Update_Configuration => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://webview/configuration-update", &Payload);

				Discard::Ack::Fn(Reason::New("BrowserView:ConfigurationForwarded"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View_Open_Dev_Tools | Store::Foundation::Vocabulary::IPC::Browser_View_Close_Dev_Tools => {
				Discard::Ack::Fn(Reason::New("BrowserView:DevToolsNoOp"))
			},

			Store::Foundation::Vocabulary::IPC::Browser_View_Get_Browser_Views => Ok(serde_json::json!([])),

			// =====================================================================
			// Update service - release feed check; install stays the platform's job
			// =====================================================================
			"update:_getInitialState" => UpdateGetInitialState().await,

			Store::Foundation::Vocabulary::IPC::Update_Is_Latest_Version => UpdateIsLatestVersion().await,

			Store::Foundation::Vocabulary::IPC::Update_Check_For_Updates => UpdateCheckForUpdates().await,

			Store::Foundation::Vocabulary::IPC::Update_Download_Update => UpdateDownloadUpdate().await,

			Store::Foundation::Vocabulary::IPC::Update_Apply_Update => UpdateApplyUpdate().await,

			Store::Foundation::Vocabulary::IPC::Update_Quit_And_Install => {
				UpdateQuitAndInstall(ApplicationHandle.clone()).await
			},

			"update:_applySpecificUpdate" => {
				UpdateApplySpecificUpdate(Arguments).await
			},

			// Internal-org and early-staging feed selection have no Land
			// backing feed (the public GitHub release feed is the only one),
			// so these stay documented no-op acks.
			"update:setEarlyStagingDefault"
			| "update:setInternalOrg" => Discard::Ack::Fn(Reason::New("Update:StubAck")),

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
			Store::Foundation::Vocabulary::IPC::URL_Register_External_URI_Opener => {
				// Two accepted shapes:
				//   positional: [0] opener_id: String, [1] schemes: String |
				//     String[], [2] extension_id: String, [3] options?: Object
				//   object: { id | openerId, schemes, extensionId, options?,
				//     label?, priority? }
				let (
					OpenerID,

					SchemesValue,

					ExtensionIDValue,

					OptionsValue,

					LabelValue,
				) = match Arguments.first() {
					Some(Value::Object(Object)) => (
						Object
							.get("id")
							.or_else(|| Object.get("openerId"))
							.or_else(|| Object.get("openerID"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Object
							.get("schemes")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("extensionId")
							.or_else(|| Object.get("extension"))
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("options")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("label")
							.cloned()
							.unwrap_or(Value::Null),
					),

					_ => (
						Arguments
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Arguments
							.get(1)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(2)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(3)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(4)
							.cloned()
							.unwrap_or(Value::Null),
					),
				};

				let ExtensionID = match &ExtensionIDValue {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("value")
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),

					_ => String::new(),
				};

				let mut Schemes:Vec<String> = Vec::new();

				match &SchemesValue {
					Value::Array(Items) => {
						for Item in Items {
							if let Some(Text) = Item.as_str() {
								let Scheme = Text.trim().to_lowercase();

								if !Scheme.is_empty()

									&& !Schemes.contains(&Scheme)

								{
									Schemes.push(Scheme);
								}
							}
						}
					},

					Value::String(Text) => {
						let Scheme = Text.trim().to_lowercase();

						if !Scheme.is_empty() {
							Schemes.push(Scheme);
						}
					},

					_ => {},
				}

				let Label = match &LabelValue {
					Value::String(Text) => Text.clone(),

					_ => OptionsValue
						.get("label")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),
				};

				let Priority = OptionsValue
					.get("priority")
					.and_then(Value::as_i64)
					.or_else(|| {
						OptionsValue
							.get("priority")
							.and_then(Value::as_f64)
							.map(|Number| Number as i64)
					});

				let RegisteredAt = Hosted::Time::Now_Millis::Fn();

				dev_log!(
					"url",

					"url:registerExternalUriOpener: id={} ext={} schemes={:?}",

					OpenerID,

					ExtensionID,

					Schemes
				);

				if !OpenerID.is_empty() {
					let State = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services;crate::MainThreadWrite!(

					State.URIOpeners, Insert(
						OpenerID.clone(),

						json!({
							"extensionId": ExtensionID.clone(),
							"id": OpenerID.clone(),
							"kind": "externalUriOpener",
							"label": Label.clone(),
							"options": OptionsValue.clone(),
							"priority": Priority,
							"registeredAt": RegisteredAt,
							"schemes": Schemes.clone(),
							"source": "url:registerExternalUriOpener",
							"state": "Registered",
						}),
					));

					use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration::Struct as ExternalURIOpenerRegistration;

					for Scheme in &Schemes {
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.InsertExternalURIOpener(
								Scheme.to_string(),

								ExternalURIOpenerRegistration {
									Scheme:Scheme.to_string(),
									ExtensionID:ExtensionID.clone(),
									OpenerID:OpenerID.clone(),
								},
							)
							.await;
					}
				}

				Discard::Ack::Fn(Reason::New("URL:OpenerRegistered"))
			},

			// =====================================================================
			// Encryption
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::Encryption_Encrypt => Encrypt(Arguments).await,

			Store::Foundation::Vocabulary::IPC::Encryption_Decrypt => Decrypt(Arguments).await,

			// =====================================================================
			// Process introspection - Wind queries platform/arch/pid/memory
			// =====================================================================
			// VS Code's shared-process service calls these for diagnostics and
			// for the "About" dialog. Most values are also in
			// ISandboxConfiguration but Wind may request them independently
			// after boot.
			"process:createTunnel"
			| "process:startTunnel"
			| "process:setAddress"
			| "process:setTunnelInUse"
			| "process:destroyTunnel" => ProcessTunnel::Route(&command, &Arguments)
				.unwrap_or_else(|| Err(format!("Method not found: {command}"))),

			Store::Foundation::Vocabulary::IPC::Process_Get_Platform => {
				Ok(json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}))
			},

			Store::Foundation::Vocabulary::IPC::Process_Get_Arch => {
				Ok(json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}))
			},

			Store::Foundation::Vocabulary::IPC::Process_Get_PID => Ok(json!(std::process::id())),

			Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path => {
				Ok(json!(
					M!(std::env::current_exe() |> Default)
						.to_string_lossy()
						.into_owned()
				))
			},

			Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info => {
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

			Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info => {
				// Return a single-entry array matching Node.js `os.cpus()`
				// shape.
				Ok(json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "user": 0u64, "nice": 0u64, "sys": 0u64, "idle": 0u64, "irq": 0u64 },
				}]))
			},

			// Tree-view child lookup from the renderer side. Sends the
			// vanilla `ExtHostTreeViews.$getChildren` request to Cocoon;
			// the legacy typed gRPC `GetTreeChildren` handler was removed
			// (no RPC in `Vine.proto` reaches it). Invoked by the Wind/Sky
			// tree-view bridge so the UI can request children directly
			// without waiting for Cocoon to ask first. Delegated to atomic
			// handler.
			Store::Foundation::Vocabulary::IPC::Tree_Get_Children => {
				TreeGetChildren(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// Workbench checkbox toggles (`onDidChangeCheckboxState`): mirror
			// `{ viewId, updates: [{ treeItemHandle, newState }] }` into
			// `ActiveTreeViews[viewId].CheckboxStates` and forward
			// `$treeView:checkboxChanged` to Cocoon (which calls
			// `ExtHostTreeViews.$changeCheckboxState`).
			"tree:checkboxChanged" | "tree.checkboxChanged" => {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Change::CheckboxChanged::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `tree:hasResolve` asks the ext host whether the tree data provider
			// implements `resolveTreeItem` (`ExtHostTreeViews.$hasResolve`) and
			// mirrors the boolean into `ActiveTreeViews[viewId].HasResolve`.
			"tree:hasResolve" | "tree.hasResolve" => {
				crate::IPC::WindServiceHandlers::Editor::TreeView::Resolve::HasResolve::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `treeView.reveal(element)` - focus/expand a specific item in the
			// tree. Emits a Sky event that triggers
			// `IViewsService.openView(viewID)`.
			"tree.reveal" | Store::Foundation::Vocabulary::IPC::Tree_Reveal => {
				use tauri::Emitter;

				let ViewID = ArgString(&Arguments, 0);

				let Handle = ArgString(&Arguments, 1);

				let Options = ArgVal(&Arguments, 2);

				dev_log!(
					"ipc",

					"tree.reveal viewId={} handle={}",

					ViewID,

					Handle
				);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle.emit(
					"sky://tree-view/reveal",

					json!({
						"viewId": ViewID,
						"handle": Handle,
						"options": Options,
					}),
				);

				Discard::Ack::Fn(Reason::New("Tree:RevealForwarded"))
			},

			// Tree view UI interaction events forwarded from Sky -> Mountain ->
			// Cocoon. Sky emits these when the VS Code workbench fires
			// treeView.onDidChangeSelection, onDidCollapseElement,
			// onDidExpandElement, onDidChangeVisibility.
			Store::Foundation::Vocabulary::IPC::Tree_Selection_Changed
			| Store::Foundation::Vocabulary::IPC::Tree_Collapse_Element
			| Store::Foundation::Vocabulary::IPC::Tree_Expand_Element
			| Store::Foundation::Vocabulary::IPC::Tree_Visibility_Changed => {
				let Payload = ArgVal(&Arguments, 0);

				let Method = match command.as_str() {
					Store::Foundation::Vocabulary::IPC::Tree_Selection_Changed => "$treeView:selectionChanged",

					Store::Foundation::Vocabulary::IPC::Tree_Collapse_Element => "$treeView:collapseElement",

					Store::Foundation::Vocabulary::IPC::Tree_Expand_Element => "$treeView:expandElement",

					_ => "$treeView:visibilityChanged",
				};

				// Mirror visibility state into ApplicationState so native
				// queries (sky:replay-events, treeView.visible getter) read
				// the current value without a Cocoon round-trip.
				match command.as_str() {
					Store::Foundation::Vocabulary::IPC::Tree_Visibility_Changed => {
						match (
							M!(Payload |> Key("viewId") |> Texted),

							M!(Payload |> Key("visible") |> Flagged),
						) {
							(Some(ViewID), Some(Visible)) => {
								#[cfg(not(feature = "ReactorSurfaceState"))]
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible);

								#[cfg(feature = "ReactorSurfaceState")]
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible)
									.await;
							},

							_ => {},
						}
					},

					_ => {},
				}

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					match crate::Vine::Client::Dispatch::SendNotification::Fn(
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
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Tree:EventForwarded"))
			},

			// SkyBridge event replay - delegated to atomic handler.
			"sky:replay-events" => {
				SkyReplayEvents(ApplicationHandle.clone(), RunTime.clone())
					.await
			},

			// `sky:comments:snapshot` - Sky's comment bridge asks for the full
			// current comment state on install and on `cel:services-ready` so
			// its mirror starts populated (`CommentLoaded` -> `Synced`). The
			// reply is `{ controllers, threads, activeThread }`, the same shape
			// as Sky's `__CEL_COMMENTS_SEED__`/`cel:comments:seed` seed, built
			// from `ServiceState.{CommentControllers,CommentThreads,
			// CommentingRanges}` by `CommentsProvider::CommentsSnapshot::Fn`.
			"sky:comments:snapshot" => Ok(
				crate::Environment::CommentsProvider::CommentsSnapshot::Fn(
					&RunTime.Environment,
				),
			),

			// `sky:chat:agents` - Sky's `InstallChatAgents` bridge asks for the
			// current `MainThread.Chat.Agents` registrations on install (and
			// after a renderer reload) so a participant registered before the
			// `sky://chat/agent-registered` listener attached still appears on
			// the workbench `IChatAgentService`. Each row is the stored agent
			// entry `{ handle, extensionId, id, metadata, dynamicProps }`.
			"sky:chat:agents" => {
				let Agents = &RunTime
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat
					.Agents;

				let mut Rows = Vec::new();

				for Key in Agents.Keys() {
					if let Some(Entry) = Agents.Get(&Key) {
						Rows.push(Entry);
					}
				}

				Ok(json!({ "agents": Rows }))
			},

			// `sky:notebook:closed` - Sky closed a notebook editor. Run the
			// MainThreadNotebooks close effect so the document, its editors
			// and its executions are evicted and the ext host receives the
			// removedDocuments/removedEditors delta.
			"sky:notebook:closed" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let URIValue = if !Direct.is_empty() {
					json!(Direct)
				} else {
					Arguments
						.first()
						.and_then(|Item| Item.get("uri"))
						.cloned()
						.unwrap_or(Value::Null)
				};

				if !URIValue.is_null() {
					M!(crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::CloseNotebook::Fn(
						&RunTime,

						json!([{ "uri": URIValue }]),
					)
					.await |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
							Hosted::Diagnostic::Code::MountainNotebookCloseEffectFailed,

							"sky:notebook:closed effect failed: {}",

							Error;

							"error" => Error,

							"method" => "sky:notebook:closed"
						)));
				}

				Discard::Ack::Fn(Reason::New("Sky:NotebookClosed"))
			},

			// `sky:notebook:provideKernelSourceActions` - Sky asks Mountain to
			// pull the kernel source actions for one provider handle through
			// `ExtHostNotebookKernels$provideKernelSourceActions`; returns the
			// action DTO array and caches it in `Notebooks.KernelSourceActions`.
			"sky:notebook:provideKernelSourceActions" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let Handle = if Handle.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("handle"))
						.and_then(|Handle| {
							Handle.as_str().map(str::to_string).or_else(
								|| {
									Handle
										.as_u64()
										.map(|Each| Each.to_string())
								},
							)
						})
						.unwrap_or_default()
				} else {
					Handle
				};

				if Handle.is_empty() {
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideKernelSourceActions::Fn(
						&RunTime,

						&Handle,
					)
					.await
				}
			},

			// `sky:notebook:provideVariables` - Sky asks Mountain to pull
			// notebook variables for one kernel handle; the ext host streams
			// each variable back through `receiveVariable` and the reply
			// carries the variables received for the request.
			"sky:notebook:provideVariables" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let RequestID = ArgStringOr(&Arguments, 1, "");

				let NotebookURI = Arguments
					.get(2)
					.cloned()
					.filter(|Value| !Value.is_null())
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Item| {
								Item.get("notebookURI").or_else(|| Item.get("notebookUri")).cloned()
							})
					})
					.unwrap_or(Value::Null);

				let ParentID =
					Arguments.get(3).cloned().unwrap_or(Value::Null);

				let Kind = ArgStringOr(&Arguments, 4, "named");

				let Start = Arguments
					.get(5)
					.and_then(Value::as_u64)
					.unwrap_or(0);

				if Handle.is_empty()

					|| RequestID.is_empty()

					|| NotebookURI.is_null()

				{
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::ProvideVariables::Fn(
						&RunTime,

						&Handle,

						&RequestID,

						NotebookURI,

						ParentID,

						if Kind.is_empty() {
							"named"
						} else {
							Kind.as_str()
						},

						Start,
					)
					.await
				}
			},

			// `sky:notebook:postRendererMessage` - Sky's notebook renderer
			// posts a message to an extension; Mountain forwards it through
			// `ExtHostNotebookRenderers$postRendererMessage(editorId,
			// rendererId, message)`.
			"sky:notebook:postRendererMessage" => {
				let EditorID = ArgStringOr(&Arguments, 0, "");

				let RendererID = ArgStringOr(&Arguments, 1, "");

				let Message = ArgVal(&Arguments, 2);

				if EditorID.is_empty() && RendererID.is_empty() {
					Discard::Ack::Fn(Reason::New(
						"Sky:NotebookPostRendererMessage",
					))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Kernel::PostRendererMessage::Fn(
						&RunTime,

						&EditorID,

						&RendererID,

						Message,
					)
					.await
				}
			},

			// `sky:test:refresh` - Sky's Testing adapter asks Mountain to
			// refresh a test controller. `Testing::Trait::RefreshTestController`
			// records the reverse state, reverse-calls Cocoon
			// `test.refreshTests` and emits `sky://test/payload`; a native
			// (sidecar-less) controller reports an explicit unsupported state.
			"sky:test:refresh" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let ControllerID = if Direct.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("controllerID"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				} else {
					Direct
				};

				if ControllerID.is_empty() {
					Err(
						"sky:test:refresh requires a controllerID".to_string()
					)
				} else {
					match Common::Testing::Trait::RefreshTestController(
						&*RunTime.Environment,

						ControllerID,
					)
					.await
					{
						Ok(_) => Ok(json!(true)),

						Err(Error) => {
							Err(format!("test refresh failed: {:?}", Error))
						},
					}
				}
			},

			// `editor.revealRange` - sky-side shortcut to scroll Monaco to a
			// range. Extensions can also call this via `Context.SendToMountain`
			// (gRPC Track Effect path). This IPC arm lets Wind call it directly
			// without gRPC.
			Store::Foundation::Vocabulary::IPC::Editor_Reveal_Range | Store::Foundation::Vocabulary::IPC::Window_Reveal_Range => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://editor/revealRange", &Payload);

				Discard::Ack::Fn(Reason::New("Editor:RevealRangeForwarded"))
			},

			// =====================================================================
			// Sky -> Mountain editor state pushes
			// =====================================================================

			// Sky pushes current selection whenever the user changes cursor
			// position. Mountain stores it and forwards to Cocoon so
			// `activeTextEditor.selection` and `onDidChangeTextEditorSelection`
			// stay live.
			"sky:editor:selectionChanged" => {
				let URI = M!(Arguments
					|> First
					|> Child("uri")
					|> Texted
					|> Default)
				.to_string();

				let Selections = M!(Arguments
					|> First
					|> Child("selections")
					|> Clone
					|> Or(Value::Array(Vec::new())));

				dev_log!("model", "[SelectionChanged] uri={}", URI);

				// Store on workspace state
				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				let ViewColumn = M!(Arguments
					|> First
					|> Child("viewColumn")
					|> Numbered
					|> Or(1));

				// Forward to Cocoon - include viewColumn so extensions
				// calling `activeTextEditor.viewColumn` see the correct
				// pane number in split-editor layouts.
				let Payload = json!({ "uri": URI, "selections": Selections, "viewColumn": ViewColumn });

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeTextEditorSelection".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:SelectionForwarded"))
			},

			// Sky sends model content changes (debounced) so Cocoon's
			// DocumentContentCache stays in sync with what the user is typing.
			// This enables LSP-backed diagnostics, completions, hover to see
			// up-to-date content without waiting for a file save.
			//
			// Incremental `changes` / `batches` are preferred so a keystroke
			// burst does not ship the whole document; full `content` remains
			// accepted for first flushes and error fallbacks.
			"sky:model:contentChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URI.is_empty() {
					false => {
						let Version = M!(Payload
							|> Key("version")
							|> Signed
							|> Or(1));

						match ParseModelChangeBatches(&Payload, Version) {
							Some(Batches) => {
								let mut AppliedAny = false;

								let mut UpdateBatches = |_:&str,
								                         Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct| {
									for (BatchVersion, Changes) in &Batches {
										let ZeroBased =
											ToZeroBasedModelChanges(Changes);

										match Document.ApplyChanges(
											*BatchVersion,
											&ZeroBased,

											true,
										) {
											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum::Applied) => {
												AppliedAny = true;
											}

											Ok(crate::ApplicationState::DTO::Document::DocumentStateDTO::ApplyOutcome::Enum::Stale) => {
												dev_log!(
													"model",

													"warn: [sky:model:contentChanged] stale batch v{} for {}",

													BatchVersion,

													URI
												);
											}

											Err(Error) => {
												dev_log!(
													"model",

													"error: [sky:model:contentChanged] delta apply failed for {}: {:?}",

													URI,

													Error
												);
											}
										}
									}

									if AppliedAny {
										if Version > Document.Version {
											Document.Version = Version;
										}

										Document.IsDirty = true;
									}

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateBatches(Key.as_str(), Document)
									});

								#[cfg(feature = "ReactorDocuments")]
								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateBatches)
									.await;

								let IsDirty = match Tracked {
									Some(IsDirty) => IsDirty,

									None => {
										// Mountain does not track this URI,
										// but Cocoon may; still forward.
										AppliedAny = true;

										ContentChangedIsDirty(None)
									},
								};

								match AppliedAny {
									true => {
										let Events:Vec<Value> = Batches
											.iter()
											.map(|(BatchVersion, Changes)| {
												json!([
													{ "external": URI.clone(), "$mid": 1 },

													ContentDeltaEventData(
														json!(Changes),

														*BatchVersion,
														IsDirty
													)
												])
											})
											.collect();

										Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
											// Send in order: later batches'
											// ranges assume earlier ones
											// applied to Cocoon's model.
											for Event in Events {
												NotifyCocoon!(
													"cocoon-main".to_string(),

													"$acceptModelChanged".to_string(),

													Event
												);
											}
										}).expect("Hosted::Execution spawn requires a Tokio runtime");
									}

									false => {
										dev_log!(
											"model",

											"warn: [sky:model:contentChanged] ignored stale delta for {} at version {}",

											URI,

											Version
										);
									},
								}
							}

							None => {
								let Content = M!(Payload
									|> Key("content")
									|> Texted
									|> Or("")
									|> Genic);

								// Update in-memory document state. The dirty flag
								// Cocoon is told comes from that state, not a
								// literal.
								let mut UpdateContent = |_:&str,
								                         Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct| {
									Document.Version = Version;

									Document.Lines.clear();

									Document.Lines.extend(
										Content.lines().map(str::to_owned),
									);

									Document.IsDirty = true;

									ContentChangedIsDirty(Some(&*Document))
								};

								#[cfg(not(feature = "ReactorDocuments"))]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |Key:&String, Document| {
										UpdateContent(Key.as_str(), Document)
									})
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								#[cfg(feature = "ReactorDocuments")]
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), UpdateContent)
									.await
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								// Notify Cocoon so onDidChangeTextDocument fires in
								// extensions.
								let Payload2 = json!([
									{ "external": URI.clone(), "$mid": 1 },

									ContentReplacedEventData(
										&Content,

										Version,

										IsDirty
									)
								]);

								Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
									NotifyCocoon!(
										"cocoon-main".to_string(),

										"$acceptModelChanged".to_string(),

										Payload2
									);
								}).expect("Hosted::Execution spawn requires a Tokio runtime");
							},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ModelContentForwarded"))
			},

			"sky:editor:activeChanged" => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				dev_log!("model", "[ActiveEditorChanged] uri={}", URI);

				match URI.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorWorkspaceState"))]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()));

						#[cfg(feature = "ReactorWorkspaceState")]
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
							.await;
					},

					true => {},
				}

				// Canonical renderer event (SkyEvent.EditorActiveChanged)
				// so Wind's Editor layer tracks the
				// active editor.
				// swallow-policy: justified: fire-and-forget renderer emit; transport closed is an expected failure
				let _ = ApplicationHandle
					.emit("sky://editor/active-changed", Payload.clone());

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"window.didChangeActiveTextEditor".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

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

										NotifyCocoon!(
												"cocoon-main".to_string(),

												"$activateByEvent".to_string(),

												json!({ "activationEvent": format!("onLanguage:{}", LanguageID) })
											);
									},
								}
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack::Fn(Reason::New("Sky:ActiveEditorForwarded"))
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
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleEditorsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleEditorsForwarded"))
			},

			// Sky-detected tab-model snapshot. Forwarded whenever any
			// `IEditorGroupsService` group's model mutates (open / close /
			// move / activate / pin / dirty / split). Payload: `{ groups: [{
			// id, isActive, viewColumn, tabs: [{ id, label, uri, isActive,
			// isDirty, isPinned, isPreview, input }] }] }` (`viewColumn`
			// 1-based; `input` is the vanilla `AnyInputDTO` descriptor).
			// Mountain normalizes it and diffs it against the mirrored tab
			// model: tab changes become `$acceptTabOperation` (open / close /
			// move / update per tab, ext-host `onDidChangeTabs`), group-level
			// changes become `$acceptTabGroupUpdate` for the changed group
			// only (ext-host `onDidChangeTabGroups`), and only a group-set or
			// order change (or the first snapshot) sends the full
			// `$acceptTabsChanged` resync. The mirror in
			// `Feature.MainThread.Editors` keeps stable tab ids shared with
			// `closeTab`/`closeGroup`/`moveTab`. A tab already dropped from the
			// mirror by `closeTab`/`closeGroup` is not closed again here: a
			// matching snapshot emits no operation, while a workbench veto
			// (the tab still present) re-opens it with `TAB_OPEN`.
			"sky:editor:tabsChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let Groups = NormalizeSkyTabGroups(&Payload);

				let State = &RunTime
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Notifications = ApplySkyTabSnapshot(State, &Groups);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						for (Method, Body) in Notifications {
							NotifyCocoon!(
								"cocoon-main".to_string(),

								Method,

								Body
							);
						}
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:TabsForwarded"))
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
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptVisibleRangesChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:VisibleRangesForwarded"))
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
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorOptionsChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:OptionsForwarded"))
			},

			// `sky:editor:diffInformationChanged` - Sky detects when the
			// active editor pane is a diff editor and Monaco's
			// `onDidUpdateDiff` fires. Payload:
			//   `{ modifiedUri, originalUri, changes: LineChange[] }`.
			// Fans to Cocoon as `$acceptTextEditorDiffInformationChanged`
			// so subscribers of
			// `vscode.window.onDidChangeTextEditorDiffInformation` fire.
			"sky:editor:diffInformationChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				// Also feed quick-diff diff-information providers: every
				// `createSourceControlDiffInformation` handle remembered in
				// `Editors.DiffInformation` whose resource matches the diff
				// editor's modified URI receives
				// `ExtHostQuickDiff$acceptSourceControlDiffInformation`.
				let ModifiedText = Payload
					.get("modifiedUri")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let mut QuickDiffNotifications:Vec<(String, Value)> = Vec::new();

				if !ModifiedText.is_empty() {
					let State = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Editors;

					let RawChanges = Payload
						.get("changes")
						.and_then(Value::as_array)
						.cloned()
						.unwrap_or_default();

					// Monaco `LineChange` (inclusive end line, 0 for an empty
					// side) -> `ITextEditorChange` 4-tuple (exclusive end).
					let Changes:Vec<Value> = RawChanges
						.iter()
						.map(|Change| {
							let OriginalStart = Change
								.get("originalStartLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let OriginalEnd = Change
								.get("originalEndLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let ModifiedStart = Change
								.get("modifiedStartLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let ModifiedEnd = Change
								.get("modifiedEndLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let OriginalEndExclusive = if OriginalEnd >= OriginalStart
							{
								OriginalEnd + 1
							} else {
								OriginalStart
							};

							let ModifiedEndExclusive = if ModifiedEnd >= ModifiedStart
							{
								ModifiedEnd + 1
							} else {
								ModifiedStart
							};

							json!([
								OriginalStart,

								OriginalEndExclusive,

								ModifiedStart,

								ModifiedEndExclusive
							])
						})
						.collect();

					let Original = Payload
						.get("originalUri")
						.cloned()
						.unwrap_or(Value::Null);

					let Modified = Payload
						.get("modifiedUri")
						.cloned()
						.unwrap_or(Value::Null);

					let DocumentVersion = Payload
						.get("documentVersion")
						.and_then(Value::as_u64)
						.unwrap_or(0);

					for Key in State.DiffInformation.Keys() {
						if !Key.starts_with("quickDiff:") {
							continue;
						}

						let Some(Entry) = State.DiffInformation.Get(&Key) else {
							continue;
						};

						let ResourceText = match Entry.get("uri") {
							Some(Value::String(Text)) => Text.clone(),

							Some(Value::Object(Object)) => Object
								.get("external")
								.or_else(|| Object.get("path"))
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),

							_ => String::new(),
						};

						if ResourceText.is_empty()

							|| (!ModifiedText.ends_with(&ResourceText)
								&& ResourceText != ModifiedText)

						{
							continue;
						}

						let Handle = Entry
							.get("handle")
							.and_then(Value::as_u64)
							.unwrap_or(0);

						QuickDiffNotifications.push((
							"ExtHostQuickDiff$acceptSourceControlDiffInformation"
								.to_string(),

							json!([
								Handle,

								{
									"changes": Changes.clone(),
									"documentVersion": DocumentVersion,
									"modified": Modified.clone(),
									"original": Original.clone(),
								}
							]),
						));
					}
				}

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorDiffInformationChanged"
								.to_string(),

							Payload
						);

						for (Method, Params) in QuickDiffNotifications {
							NotifyCocoon!(
								"cocoon-main".to_string(),

								Method,

								Params
							);
						}
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:DiffInformationForwarded"))
			},

			// `sky:editor:viewColumnChanged` - Sky detects when an editor
			// is moved between editor groups (split-view shuffle,
			// drag-and-drop tab, `View: Move Editor to Group`) via
			// per-group `onDidMoveEditor`. Payload: `{ uri, viewColumn }`
			// where viewColumn is 1-based. Fans to Cocoon as
			// `$acceptTextEditorViewColumnChanged` so subscribers of
			// `vscode.window.onDidChangeTextEditorViewColumn` fire.
			"sky:editor:viewColumnChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
						NotifyCocoon!(
							"cocoon-main".to_string(),

							"$acceptTextEditorViewColumnChanged".to_string(),

							Payload
						);
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				}).expect("Hosted::Execution spawn requires a Tokio runtime");

				Discard::Ack::Fn(Reason::New("Sky:ViewColumnForwarded"))
			},

			// =====================================================================
			// Language features (Mountain provider registry)
			// =====================================================================
			// Inline completions and cancellation use Mountain's native
			// provider registry. The remaining provider calls
			// (`language:provide*` / `language:prepareRename`) are routed by
			// `LanguageFeatures::Routing::Route::Fn` below through the same registry;
			// hierarchy calls still forward to Cocoon. Sky Bridge inline
			// completion request: Sky's Monaco InlineCompletionsProvider
			// calls this when the editor requests ghost text for a cursor
			// position. Uses the public LanguageFeatureProviderRegistry trait
			// to call the same pipeline as Mountain's own gRPC
			// ProvideInlineCompletionItems handler.
			Store::Foundation::Vocabulary::IPC::Language_Provide_Inline_Completions => {
				let Payload = ArgVal(&Arguments, 0);

				let URIStr =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URIStr.is_empty() {
					true => Ok(json!({ "items": [] })),

					false => {
						let Line = M!(Payload
							|> Key("position")
							|> Child("line")
							|> Numbered
							|> Default)

							as i64;

						let Character = M!(Payload
							|> Key("position")
							|> Child("character")
							|> Numbered
							|> Default)

							as i64;

						let Context = M!(Payload
							|> Key("context")
							|> Clone
							|> Or(json!({ "triggerKind": 0 })));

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
										// Forward the whole annotated reply so Sky
										// receives the list-level `pid`, `commands`,
										// `enableForwardStability`,
										// `suppressSuggestions` and `_providerHandle`
										// fields, not only the items.
										Ok(match Result {
											Value::Object(_) => Result,

											Value::Array(Items) => {
												json!({ "items": Items })
											},

											_ => json!({ "items": [] }),
										})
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
			Store::Foundation::Vocabulary::IPC::Language_Cancel_Request => {
				let RequestID = M!(Arguments
					|> First
					|> Child("requestID")
					|> Texted
					|> Default);

				dev_log!("language", "[cancelRequest] requestId={}", RequestID);

				match RequestID.is_empty() {
					false => {
						#[cfg(not(feature = "ReactorProviders"))]
						let Cancelled = RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.remove(RequestID);

						#[cfg(feature = "ReactorProviders")]
						let Cancelled = RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.Take(RequestID.to_string())
							.await;

						match Cancelled {
							Some(Sender) => {
								// swallow-policy: justified: request waiter receiver already dropped is an expected failure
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

				Discard::Ack::Fn(Reason::New("Language:CancellationAcknowledged"))
			},

			Store::Foundation::Vocabulary::IPC::Language_Get_Languages | Store::Foundation::Vocabulary::IPC::Languages_Get_Languages => {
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
					.collect::<BBTreeMap<_, _>>();

				for Extension in Extensions.values() {
					match Extension
						.Contributes
						.as_ref()
						.and_then(|C| M!(C |> Key("languages") |> Listed))

					{
						Some(Contributed) => {
							for Entry in Contributed {
								match M!(Entry |> Key("id") |> Texted) {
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

			Store::Foundation::Vocabulary::IPC::Languages_Get_All => {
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
				if !crate::Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
					Ok(Value::Array(Vec::new()))
				} else {
					Ok(crate::Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						5_000,
					)
					.await
					.unwrap_or(Value::Array(Vec::new())))
				}
			},

			// `languages:getEncodedLanguageId` is answered natively from the
			// same sorted language list `Languages.GetAll` exposes, so the
			// renderer always receives a numeric id instead of the empty-array
			// Cocoon fallback.
			Store::Foundation::Vocabulary::IPC::Languages_Get_Encoded_Language_ID => {
				let Payload = ArgVal(&Arguments, 0);

				let LanguageID = match &Payload {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("languageId")
						.or_else(|| Object.get("language"))
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => String::new(),
				};

				RunTime
					.Environment
					.GetEncodedLanguageID(LanguageID)
					.await
					.map(|Encoded| json!(Encoded))
					.map_err(|Error| Error.to_string())
			},

			// =====================================================================
			// Sky language-feature bridge - provider trait dispatch
			// =====================================================================
			// Monaco language-feature providers registered by
			// `Sky/Bridge/InstallLanguageFeatures.ts` call these channels.
			// Each one resolves the registered Cocoon provider handle and
			// forwards through `Environment::LanguageFeatureProvider`; the
			// handler binds the payload's request id for
			// `language:cancelRequest`.
			command if LanguageFeatures::Routing::Matches::Fn(command) => {
				LanguageFeatures::Routing::Route::Fn(RunTime.clone(), command, &Arguments)
					.await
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
			Store::Foundation::Vocabulary::IPC::Language_Prepare_Call_Hierarchy
			| Store::Foundation::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Incoming_Calls
			| Store::Foundation::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Outgoing_Calls => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Type hierarchy - forward to Cocoon's LanguageProviderRegistry
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::Language_Prepare_Type_Hierarchy
			| Store::Foundation::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Supertypes
			| Store::Foundation::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Subtypes => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Linked editing ranges - forward to Cocoon
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::Language_Provide_Linked_Editing_Ranges => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// SCM - Mountain-native reads; mutations forwarded to Cocoon
			// =====================================================================

			// SCM providers are owned by the stock renderer `MainThreadSCM`;
			// Mountain keeps no provider mirror and reports an empty list.
			Store::Foundation::Vocabulary::IPC::SCM_Get_Source_Controls => {
				Ok(json!([]))
			},

			// SCM selection is owned by the stock renderer; acknowledge the
			// legacy wire without keeping a Mountain mirror.
			Store::Foundation::Vocabulary::IPC::SCM_Set_Active_Provider => {
				let Handle = ArgU64(&Arguments, 0) as u32;

				dev_log!("scm", "scm:setActiveProvider handle={}", Handle);

				Discard::Ack::Fn(Reason::New("SCM:ActiveProviderSet"))
			},

			Store::Foundation::Vocabulary::IPC::SCM_Create_Source_Control => {
				forward_to_cocoon!("scm", command, Arguments)
			},

			// =====================================================================
			// Debug - native state/provider queries + Cocoon relay fallback
			// =====================================================================
			// The Debug router owns the colon and Grove dot debug methods
			// (`debug:*` / `debug.*`) so the provider store, session state and
			// breakpoint fan-out are shared instead of duplicated per arm.
			command if command.starts_with("debug:") || command.starts_with("debug.") => {
				match Debug::route::Fn(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments.clone(),
				)
				.await
				{
					Some(Result) => Result,

					None => forward_to_cocoon!("debug", command, Arguments),
				}
			},

			// =====================================================================
			// Tasks - native provider/execution flow with Cocoon relay fallback
			// =====================================================================
			// The Task router owns the native `tasks:*` / Grove `tasks.*`
			// commands; anything it does not claim falls back to Cocoon's
			// vscode.tasks namespace.
			command if command.starts_with("tasks:") || command.starts_with("tasks.") => {
				match crate::Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn(
					&RunTime,

					&command,

					&Arguments,
				)
				.await
				{
					Some(Result) => Result,

					None => forward_to_cocoon!("tasks", command, Arguments),
				}
			},

			// =====================================================================
			// Authentication - forward to Cocoon's vscode.authentication
			// namespace
			// =====================================================================
			Store::Foundation::Vocabulary::IPC::Auth_Get_Sessions | Store::Foundation::Vocabulary::IPC::Auth_Create_Session
			| Store::Foundation::Vocabulary::IPC::Auth_Remove_Session | Store::Foundation::Vocabulary::IPC::Auth_Validate_Token => {
				forward_to_cocoon!("auth", command, Arguments)
			},

			// Unknown-command fallback.
			// When `TierIPC` is `NodeDeferred` or `Node`, forward unknown
			// commands to Cocoon's Node.js runtime via gRPC and answer `null`
			// if Cocoon rejects them. Otherwise report a registered channel
			// without a dispatch arm as unimplemented, and an unregistered
			// command as unknown.
			},

			Fallback: 'ReactorCoverageFallback: {
				// Opt-in runtime coverage proactor. Reached only for commands
				// that matched no native arm above; `None` keeps the existing
				// NodeDeferred/unhandled fallback unchanged. With the feature
				// off this block is absent and the label is inert.
				#[cfg(feature = "ReactorCoverage")]
				{
					let CoverageOutcome = {
						#[cfg(feature = "ReactorObservation")]
						{
							crate::IPC::ReactorObservation::Invocation::Scope(
								DispatchObservationToken.clone(),

								crate::IPC::ReactorCoverage::Dispatch::Fallback::Fn(
									&command,

									&Arguments,

									&RunTime,

									&ApplicationHandle,
								),
							)
							.await
						}

						#[cfg(not(feature = "ReactorObservation"))]
						{
							crate::IPC::ReactorCoverage::Dispatch::Fallback::Fn(
								&command,

								&Arguments,

								&RunTime,

								&ApplicationHandle,
							)
							.await
						}
					};

					if let Some(Result) = CoverageOutcome {
						break 'ReactorCoverageFallback Result;
					}
				}

				use std::{str::FromStr, sync::OnceLock};

				// Deferral is resolved once and cached: a runtime `TierIPC`
				// override wins, else the value baked from the resolved
				// profile/overlay env into the generated Environment table,
				// else `Mountain`. This runs per unknown command and env
				// lookup is a syscall.
				static TierIPCCache:OnceLock<String> = OnceLock::new();

				let TierIPC:&str = TierIPCCache.get_or_init(|| {
					crate::LandFixTier::Resolve("TierIPC")
						.unwrap_or_else(|| "Mountain".into())
				});

				let ShouldDefer =
					TierIPC == "NodeDeferred" || TierIPC == "Node";

				if ShouldDefer {
					// Forward to Cocoon via cocoon:request bridge.
					// Cocoon's RequestRoutingHandler + extension namespaces
					// cover language:*, scm:*, debug:*, tasks:*, auth:*,
					// etc.
					let Payload = Utilities::Wire::CocoonPayload::Fn(Arguments);

					dev_log!("ipc", "deferred → Cocoon: {}", command);

					// swallow-policy: justified: WaitForClientConnection answers whether the client connected; not a failure
					let _ = crate::Vine::Client::Connection::WaitForClientConnection::Fn(
						"cocoon-main",

						3000,
					)
					.await;

					match crate::Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						15_000,
					)
					.await
					{
						Ok(Response) => Ok(Response),

						Err(CocoonError) => {
							#[cfg(feature = "ReactorCoverage")]
							{
								crate::IPC::WindServiceHandlers::DispatchMatch::Invoke::ForwardToCocoon::Deferred::Rejected(
									&command,

									TierIPC,

									&CocoonError,
								)
							}

							#[cfg(not(feature = "ReactorCoverage"))]
							{
								dev_log!(
									"ipc",

									"warn: [NodeDeferred] {} deferred but Cocoon \
									 rejected: {:?}",
									command,

									CocoonError
								);

								Discard::Ack::Fn(Reason::New(
									"CocoonDeferredRejected",
								))
							}
						},
					}
				} else {
					match Common::IPC::Channel::Enum::from_str(&command)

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
		}).is_err() {
			dev_log!(
				"ipc",

				"warn: [WindServiceHandlers] IPC result receiver dropped \
				 before dispatch completed"
			);
		}
		},
	);

	#[cfg(feature = "ReactorLanes")]
	{
		// Priority is admission ordering only: the lane bounds how many
		// awaiting dispatch tasks of this class run at once; Tokio schedules
		// all continuations. The returned `JoinHandle` is detached because
		// the oneshot receiver below owns result delivery.
		let _LaneTask = crate::RunTime::Execute::ReactorLanes::Submit::Fn(
			crate::RunTime::Execute::ReactorLanes::Lane::Enum::from(
				CommandPriority,
			),
			Dispatch,
		)
		.await;
	}

	#[cfg(not(feature = "ReactorLanes"))]
	RunTime.Scheduler.clone().Submit(Dispatch, CommandPriority);

	let DispatchedResult = ResultReceiver.await;

	// Publish the per-invocation coverage receipt on the caller's task: when
	// the spawned dispatch task marked the token, the wrapper's
	// `Record::Invoke` consumes it and skips the native observation because
	// the fallback already recorded the call once under its own route.
	#[cfg(all(feature = "ReactorObservation", feature = "ReactorCoverage"))]
	crate::IPC::ReactorObservation::Invocation::Publish(&ObservationToken);

	let Result = M!(Take_Ok_Or(DispatchedResult, Dispatched, _, {
		dev_log!(
			"ipc",
			"error: [WindServiceHandlers] IPC task cancelled before producing \
			 a result"
		);

		Err("IPC task cancelled before result was produced".to_string())
	}));

	// The handler returned (or the task was dropped): the request is no longer
	// cancellable, so drop its in-flight entry. `Consume` may already have
	// taken it - the removal is idempotent.
	crate::IPC::Cancellation::Settle::Fn(&Cancellation);

	// Emit OTLP span for every IPC call - visible in Jaeger at localhost:16686
	// Skip for high-frequency silenced calls to avoid thousands of spans
	// per session (logger, file I/O, storage polling).
	if !IsHighFrequencyCommand {
		let SpanName = Common::Generated::TelemetrySchema::IPCSpanName(
			&command,
			Result.is_err(),
		);

		// The wrapper's `Record::Invoke` runs after this function returns, so
		// the latest retained attributes still describe the previous call.
		// Attach this call's own unified observation labels instead: a
		// coverage-fallback call carries the attributes the fallback recorded
		// on its per-invocation token before delivering the result, and a
		// native call projects the labels `Record::Invoke` is about to record
		// from the same classification and parity catalog. Only built when
		// Telemetry actually emits the span.
		#[cfg(all(feature = "ReactorObservation", feature = "Telemetry"))]
		let Attributes = {
			#[cfg(feature = "ReactorCoverage")]
			let ObservedFallback = ObservationToken.ObservedAttributes();

			#[cfg(not(feature = "ReactorCoverage"))]
			let ObservedFallback = None;

			crate::IPC::ReactorObservation::Record::SpanLabelsForOutcome(
				command.as_str(),
				Result.is_ok(),
				ObservedFallback,
			)
		};

		#[cfg(feature = "ReactorObservation")]
		otel_span!(&SpanName, OTLPStart, &Attributes);

		#[cfg(not(feature = "ReactorObservation"))]
		otel_span!(
			&SpanName,
			OTLPStart,
			&[(
				Common::Generated::TelemetrySchema::OTelAttributes::IPCCommand,
				command.as_str()
			)]
		);
	}

	// Paired entry/exit line per non-high-frequency invoke: `invoke: <cmd>` on
	// the way in (emitted at the top of this fn) and
	// `done: <cmd> ok=... t_ns=...` on the way out. High-frequency commands
	// skip both lines along with OTLP spans.
	if !IsHighFrequencyCommand {
		dev_log!(
			"ipc",
			"done: {} ok={} t_ns={}",
			command,
			!Result.is_err(),
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(OTLPStart)
		);
	}

	Result
}

use std::{path::PathBuf, sync::Arc};

use Common::{
	Command::{Executor, Executor::Trait as _},
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	FileSystem::{Reader, Writer},
	IPC::SkyEvent,
	LanguageFeature::{DTO::Position, Registry::Trait as _},
	Storage::Provider::Trait as _,
};

use Sky::Fn::Fn as SkyReplayEvents;

use TreeView::Query::Fn::Fn as TreeGetChildren;

use Update::{
	ApplySpecificUpdate::Fn as UpdateApplySpecificUpdate,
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
	ExtensionsGetInstalled::Dispatch::Fn::Fn as ExtensionsGetInstalled,
	ExtensionsIsActive::Fn as ExtensionsIsActive,
};

use FileSystem::{
	Managed::{
		Read::{
			FileExists::Fn as FileExists,
			FileRead::Fn as FileRead,
			FileReadBinary::Fn as FileReadBinary,
			FileReaddir::Fn as FileReaddir,
			FileStat::Fn as FileStat,
		},
		Write::{
			FileCopy::Fn as FileCopy,
			FileDelete::Fn as FileDelete,
			FileMkdir::Fn as FileMkdir,
			FileMove::Fn as FileMove,
			FileWrite::Fn as FileWrite,
			FileWriteBinary::Fn as FileWriteBinary,
		},
	},
	Native::{
		Descriptor::{
			FileCloseFd::Fn as FileCloseFd,
			FileOpenFd::Dispatch::Fn::Fn as FileOpenFd,
			FileReadFd::Fn as FileReadFd,
			FileRenameAtomic::Fn as FileRenameAtomic,
			FileWriteFd::Fn::Fn as FileWriteFd,
		},
		File::{
			FileCloneNative::Fn as FileCloneNative,
			FileDeleteNative::Fn as FileDeleteNative,
			FileExistsNative::Fn as FileExistsNative,
			FileMkdirNative::Fn as FileMkdirNative,
			FileReaddirNative::Fn as FileReaddirNative,
			FileReadNative::Fn as FileReadNative,
			FileRealpath::Fn as FileRealpath,
			FileRenameNative::Fn as FileRenameNative,
			FileStatNative::Fn as FileStatNative,
			FileUnwatch::Fn as FileUnwatch,
			FileWatch::Fn::Fn as FileWatch,
			FileWriteNative::Fn as FileWriteNative,
		},
	},
};

use crate::Environment::Workspace::ConfigurationProvider::UpdateValue::{
	CaptureSavedConfiguration::Fn as CaptureSavedConfiguration,
	NotifySavedConfiguration::Fn as NotifySavedConfiguration,
	PendingFdConfigurationSave::{
		Record as RecordPendingFdConfigurationSave,
		Take as TakePendingFdConfigurationSave,
	},
};

#[cfg(feature = "ReactorCommands")]
use crate::Environment::Workspace::ConfigurationProvider::UpdateValue::CaptureSavedConfiguration::WireAffectsSavedConfiguration as SavedConfigurationWire;

use NativeHost::{
	Clipboard::{
		ClipboardHas::Fn as NativeHasClipboard,
		ClipboardReadBuffer::Fn as NativeReadClipboardBuffer,
		ClipboardReadFindText::Fn as NativeReadClipboardFindText,
		ClipboardReadImage::Fn as NativeReadImage,
		ClipboardReadText::Fn as NativeReadClipboardText,
		ClipboardTriggerPaste::Fn as NativeTriggerPaste,
		ClipboardWriteBuffer::Fn as NativeWriteClipboardBuffer,
		ClipboardWriteFindText::Fn as NativeWriteClipboardFindText,
		ClipboardWriteText::Fn as NativeWriteClipboardText,
	},
	Host::{
		Info::{
			GetColorScheme::Fn::Fn as NativeGetColorScheme,
			GetEnvironmentPaths::Fn as NativeGetEnvironmentPaths,
			IsRunningUnderARM64Translation::Fn as NativeIsRunningUnderARM64Translation,
			OSProperties::Fn::Fn as NativeOSProperties,
			OSStatistics::Fn::Fn as NativeOSStatistics,
		},
		Process::{
			Exit::Fn as Exit,
			KillProcess::Fn as KillProcess,
			Quit::Fn as Quit,
			Relaunch::Fn as Relaunch,
			Reload::Fn::Fn as Reload,
		},
	},
	Shell::{
		Dialog::{
			PickFolder::Fn as NativePickFolder,
			ShowMessageBox::Fn as NativeShowMessageBox,
			ShowOpenDialog::Fn as NativeShowOpenDialog,
			ShowSaveDialog::Fn as NativeShowSaveDialog,
			ShowSaveDialogUI::Fn as UserInterfaceShowSaveDialog,
		},
		Install::{
			InstallShellCommand::Dispatch::Fn::Fn as InstallShellCommand,
			UninstallShellCommand::Fn::Fn as UninstallShellCommand,
		},
		Open::{
			MoveItemToTrash::Fn as NativeMoveItemToTrash,
			OpenDevTools::Fn as OpenDevTools,
			OpenExternal::Dispatch::Fn::Fn as OpenExternal,
			ShowItemInFolder::Fn as ShowItemInFolder,
			ToggleDevTools::Fn as ToggleDevTools,
		},
		Port::{
			FindFreePort::Fn as NativeFindFreePort,
		},
	},
};

use Search::{
	FindFiles::Fn as SearchFindFiles,
	FindInFiles::Fn::Fn as SearchFindInFiles,
};

use UI::{
	Decorations::{
		DecorationsClear::Fn as DecorationsClear,
		DecorationsGet::Fn as DecorationsGet,
		DecorationsGetMany::Fn as DecorationsGetMany,
		DecorationsSet::Fn as DecorationsSet,
	},
	Keybinding::{
		KeybindingAdd::Fn as KeybindingAdd,
		KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
		KeybindingGetAll::Fn as KeybindingGetAll,
		KeybindingLookup::Fn as KeybindingLookup,
		KeybindingRemove::Fn as KeybindingRemove,
		KeybindingResolve::Fn::Fn as KeybindingResolve,
	},
	Progress::{
		ProgressBegin::Fn as ProgressBegin,
		ProgressEnd::Fn as ProgressEnd,
		ProgressReport::Fn as ProgressReport,
	},
	QuickInput::{
		QuickInputShowInputBox::Fn as QuickInputShowInputBox,
		QuickInputShowQuickPick::Fn as QuickInputShowQuickPick,
	},
	Themes::{
		ThemesGetActive::Fn as ThemesGetActive,
		ThemesList::Fn as ThemesList,
		ThemesSet::Fn as ThemesSet,
	},
	WorkingCopy::{
		WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
		WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
		WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
		WorkingCopySetDirty::Fn as WorkingCopySetDirty,
	},
};

use Utilities::{
	Path::{
		ApplicationRoot::{
			Get::Fn as get_static_application_root,
			Set::Fn as set_static_application_root,
		},
		FiddeeRoot::Fn as FiddeeRoot,
		PathExtraction::{
			Fn::Fn as extract_path_from_arg,
			PercentDecode::Fn as PercentDecode,
		},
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
	},
	Wire::{
		ChannelPriority::Fn as ResolveChannelPriority,
		JSONValueHelpers::{ ArgBool::Fn as ArgBool, ArgBoolTrue::Fn as ArgBoolTrue, ArgF64::Fn as ArgF64, ArgI64::Fn as ArgI64, ArgStr::Fn as ArgStr, ArgString::Fn as ArgString, ArgStringOr::Fn as ArgStringOr, ArgU64::Fn as ArgU64, ArgU64Or::Fn as ArgU64Or, ArgVal::Fn as ArgVal, Fn::Fn as v_str, ReqString::Fn as ReqString },
		MetadataEncoding::Fn as metadata_to_istat,
	},
};

use Echo::Task::Priority::Enum as EchoPriority;

use Store::Foundation::Discard::{self, Reason::Struct as Reason};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, Manager};

use crate::IPC::WindServiceHandlers::{
	Editor::{
		Configuration::EnvironmentGet::Fn as EnvironmentGet,
		Model::Document::ModelUpdateContent::{
			ContentDeltaEventData::Fn as ContentDeltaEventData,
			ContentReplacedEventData::Fn as ContentReplacedEventData,
		},
		Storage::{
			StorageDelete::Fn as StorageDelete,
			StorageGet::Fn as StorageGet,
			StorageGetItems::Fn as StorageGetItems,
			StorageIsUsed::Fn::Fn as StorageIsUsed,
			StorageKeys::Fn as StorageKeys,
			StorageSet::Fn as StorageSet,
			StorageUpdateItems::Fn as StorageUpdateItems,
		},
	},
	Workspace::{
		Keybinding::route as KeybindingRoute,
		Themes::route as ThemesRoute,
	},
};

use crate::IPC::WindServiceHandlers::{
	Dispatch::*,
	Editor::*,
	ExtensionManagement::*,
	Native::*,
	Process::*,
	Shared::*,
	SourceControl::*,
	Telemetry::*,
	UserData::*,
	Workspace::*,
};

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::Struct as ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast::Fn as UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::super::{
	Invoke::LoggerMessage::Fn as LoggerMessage,
	Model::{
		ContentChangedIsDirty::Fn as ContentChangedIsDirty,
		ParseModelChangeBatches::Fn as ParseModelChangeBatches,
		ToZeroBasedModelChanges::Fn as ToZeroBasedModelChanges,
	},
	Tab::{
		ApplySkyTabSnapshot::Fn as ApplySkyTabSnapshot,
		NormalizeSkyTabGroups::Fn as NormalizeSkyTabGroups,
	},
	Tier::{
		Baseline::{
			Editor::{
				TierFileSystem::Const as TierFileSystem,
				TierLanguageFeatures::Const as TierLanguageFeatures,
				TierModel::Const as TierModel,
				TierOutputChannel::Const as TierOutputChannel,
				TierSearch::Const as TierSearch,
				TierStorage::Const as TierStorage,
				TierTreeView::Const as TierTreeView,
			},
			Native::{
				TierAuth::Const as TierAuth,
				TierDebug::Const as TierDebug,
				TierEncryption::Const as TierEncryption,
				TierNativeHost::Const as TierNativeHost,
				TierSCM::Const as TierSCM,
				TierTasks::Const as TierTasks,
				TierTerminal::Const as TierTerminal,
			},
		},
		Routing::TierRoutesToNode::Fn as TierRoutesToNode,
	},
};

#[cfg(feature = "ReactorBestEffort")]
use ::Hosted::Execution::BestEffort::Outcome;

/// Maximum bytes retained for a non-accepted notification's detail text.
#[cfg(feature = "ReactorBestEffort")]
const NOTIFY_DETAIL_LIMIT:usize = 160;

/// Submit one Cocoon notification to the bounded best-effort proactor and log
/// any non-accepted outcome with its bounded detail and kind.
#[cfg(feature = "ReactorBestEffort")]
fn SubmitCocoonNotification(Sidecar:String, Method:String, Payload:Value) {
	if let Some(Detail) = BestEffortNotifyDetail(&crate::Environment::Transport::IPCProvider::ReactorBestEffort::Submit::Fn(
			Sidecar, Method, Payload,
		)) {
		dev_log!(
			"ipc",

			"warn: [notify] Cocoon notification not accepted: {}",

			Detail
		);
	}
}

/// Describe a non-accepted best-effort notification outcome with bounded
/// diagnostics, or `None` when the proactor accepted it
/// (`Queued`/`Delivered`).
#[cfg(feature = "ReactorBestEffort")]
fn BestEffortNotifyDetail(Submitted:&Outcome<()>) -> Option<String> {
	Hosted::Execution::Recovery::Outcome::Describe_Clipped(
		Submitted,
		NOTIFY_DETAIL_LIMIT,
	)
}

/// OTLP span name for one IPC invocation outcome: the shared
/// `land:mountain:ipc:{command}` convention with an `:error` suffix on failure.
///
/// Used by the early-return Reactor fast paths, which never reach the tail
/// emission of `Fn`; the tail builds the same name. Only the wire method name
/// enters the name - arguments and error text never do.
#[cfg(any(feature = "Telemetry", test))]
fn IPCSpanName(command:&str, OutcomeOk:bool) -> String {
	Common::Generated::TelemetrySchema::IPCSpanName(command, !OutcomeOk)
}

/// Emit the one OTLP span for an outcome returned by a Reactor fast path
/// before the tail emission of `Fn` is reached.
///
/// Mirrors the tail emission: the span is named `land:mountain:ipc:{command}`
/// (`:error` on failure) and carries the labels of the native observation the
/// entry wrapper's `Record::Invoke` is about to record for this same outcome
/// (`Record::SpanLabelsForOutcome(command, ok, None)` - a fast-path outcome
/// has no coverage receipt or fallback attributes). With `ReactorObservation`
/// off but `Telemetry` on, only the static `ipc.command` label is attached.
///
/// High-frequency commands return before emitting anything: the caller's
/// `OTLPStart` is zero for them and the dispatcher never traces them. This
/// helper never records an observation, consumes a receipt or changes the
/// caller's result; it is compiled only when `Telemetry` is on (the
/// `otel_span!` macro compiles out otherwise) and at least one Reactor fast
/// path is compiled in.
#[cfg(all(
	feature = "Telemetry",
	any(feature = "ReactorCommands", feature = "ReactorDomainCommands")
))]
fn EmitFastPathSpan(
	Command:&str,

	StartNano:u64,

	OutcomeOk:bool,

	IsHighFrequency:bool,
) {
	if IsHighFrequency {
		return;
	}

	let SpanName = IPCSpanName(Command, OutcomeOk);

	#[cfg(feature = "ReactorObservation")]
	otel_span!(
		&SpanName,
		StartNano,
		&crate::IPC::ReactorObservation::Record::SpanLabelsForOutcome(
			Command, OutcomeOk, None,
		)
	);

	#[cfg(not(feature = "ReactorObservation"))]
	otel_span!(
		&SpanName,
		StartNano,
		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::IPCCommand,
			Command
		)]
	);
}

#[cfg(all(test, feature = "ReactorBestEffort"))]
mod Test {
	use ::Hosted::Execution::BestEffort::Outcome;

	use super::{BestEffortNotifyDetail, NOTIFY_DETAIL_LIMIT};

	#[test]
	fn accepted_outcomes_are_silent() {
		assert!(BestEffortNotifyDetail(&Outcome::queued(())).is_none());

		assert!(BestEffortNotifyDetail(&Outcome::delivered(())).is_none());
	}

	#[test]
	fn non_accepted_outcomes_report_kind_and_bounded_detail() {
		let Degraded = BestEffortNotifyDetail(&Outcome::degraded(
			(),
			"no Tokio runtime; notification not scheduled",
		))
		.expect("degraded outcome must be reported");

		assert!(Degraded.contains("no Tokio runtime"));

		assert!(Degraded.contains("kind=degraded"));

		let Dropped =
			BestEffortNotifyDetail(&Outcome::dropped("lane overflow"))
				.expect("dropped outcome must be reported");

		assert!(Dropped.contains("lane overflow"));

		assert!(Dropped.contains("kind=dropped"));

		let Failed = BestEffortNotifyDetail(&Outcome::<()>::failed(
			"x".repeat(NOTIFY_DETAIL_LIMIT + 100),
			2,
		))
		.expect("failed outcome must be reported");

		assert!(Failed.contains("kind=failed"));

		assert!(Failed.starts_with(&"x".repeat(NOTIFY_DETAIL_LIMIT)));

		assert!(Failed.contains('…'));

		assert!(
			Failed.len()
				<= NOTIFY_DETAIL_LIMIT
					+ '…'.len_utf8()
					+ " (kind=failed)".len()
		);
	}
}

/// The tier gate each domain family follows on the Echo dispatcher below.
/// `Ungated` families have no `Tier*` prefix guard there, so their native
/// arms are reached regardless of tier routing.
#[cfg(feature = "ReactorDomainCommands")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DomainFamilyTier {
	/// No `Tier*` gate on the Echo path: `configuration:`, `environment:`,
	/// `workbench:`, `workspaces:`, `commands:`, `process:`, `workingCopy:`,
	/// `themes:`, `window:`, `keybinding:`, `decorations:`, `notification:`,
	/// `progress:` and the native `scm:*` reads/mutations.
	Ungated,

	/// Gated by `TierStorage` (`storage:*`).
	Storage,

	/// Gated by `TierSearch` (`search:*`).
	Search,

	/// Gated by `TierTerminal` (`terminal:*` and `localPty:*`).
	Terminal,

	/// Gated by `TierOutputChannel` (`output:*`).
	Output,

	/// Gated by `TierDebug` (`debug:*`).
	Debug,

	/// Gated by `TierTasks` (`tasks:*`).
	Tasks,

	/// Gated by `TierSCM` (`git:*`).
	Git,
}

/// Resolved `TierRoutesToNode` flags the domain fast path mirrors from the
/// Echo dispatcher: `true` when the named family's tier routes to Node and
/// its Echo arm forwards the whole family to Cocoon.
#[cfg(feature = "ReactorDomainCommands")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DomainFastPathTier {
	/// `TierStorage` routes to Node.
	StorageToNode:bool,

	/// `TierSearch` routes to Node.
	SearchToNode:bool,

	/// `TierTerminal` routes to Node.
	TerminalToNode:bool,

	/// `TierOutputChannel` routes to Node.
	OutputToNode:bool,

	/// `TierDebug` routes to Node.
	DebugToNode:bool,

	/// `TierTasks` routes to Node.
	TasksToNode:bool,

	/// `TierSCM` routes to Node.
	GitToNode:bool,
}

/// Classify `Wire` into the domain family tier gate it follows, or `None`
/// when the domain fast path does not own the wire at all.
///
/// The prefix list matches the domain families of the Echo dispatcher below.
/// Provider-relay wires whose Echo arms always or sometimes forward to Cocoon
/// are excluded even though the rest of their family is native:
/// `auth:*` (all four wires forward to Cocoon unconditionally, even when
/// `TierAuth` is native), `debug:startDebugging` / `debug:stopDebugging` (run
/// their native effect and then always relay to Cocoon), `debug:getSessions`
/// (relays to Cocoon whenever the native provider tracks no sessions),
/// `scm:createSourceControl`, whose Echo arm forwards to Cocoon
/// unconditionally (a provider roundtrip), and `decorations:get`, whose
/// handler queries a Cocoon decoration provider on a cache miss and which
/// has no descriptor row. The high-frequency `progress:report` is not
/// excluded here, but it has no descriptor row, so the membership check in
/// `DomainFastPathApplies` keeps it on Echo.
#[cfg(feature = "ReactorDomainCommands")]
fn DomainFamilyTierOf(Wire:&str) -> Option<DomainFamilyTier> {
	if Wire == Store::Foundation::Vocabulary::IPC::SCM_Create_Source_Control {
		return None;
	}

	// `decorations:get` falls back to a Cocoon decoration provider on a cache
	// miss (and has no descriptor row), so it stays on the Echo path.
	if Wire == Store::Foundation::Vocabulary::IPC::Decorations_Get {
		return None;
	}

	// `auth:*` forwards to Cocoon unconditionally on the Echo path: the tier
	// gate sends the whole family to Cocoon when `TierAuth` routes to Node
	// (the baseline), and the four explicit Echo arms forward to Cocoon even
	// when `TierAuth` is native. No auth wire is ever served purely natively.
	if Wire.starts_with("auth:") {
		return None;
	}

	// `debug:startDebugging` and `debug:stopDebugging` run their native effect
	// and then always relay to Cocoon; `debug:getSessions` relays to Cocoon
	// whenever the native provider tracks no sessions. They have no descriptor
	// row and stay on the Echo path at every tier.
	if Wire == Store::Foundation::Vocabulary::IPC::Debug_Start_Debugging
		|| Wire == Store::Foundation::Vocabulary::IPC::Debug_Stop_Debugging
		|| Wire == Store::Foundation::Vocabulary::IPC::Debug_Get_Sessions
	{
		return None;
	}

	Some(
		if Wire.starts_with("configuration:")
			|| Wire.starts_with("environment:")
			|| Wire.starts_with("workbench:")
			|| Wire.starts_with("workspaces:")
			|| Wire.starts_with("commands:")
			|| Wire.starts_with("process:")
			|| Wire.starts_with("workingCopy:")
			|| Wire.starts_with("themes:")
			|| Wire.starts_with("window:")
			|| Wire.starts_with("keybinding:")
			|| Wire.starts_with("decorations:")
			|| Wire.starts_with("notification:")
			|| Wire.starts_with("progress:")
			|| Wire.starts_with("scm:")
		{
			DomainFamilyTier::Ungated
		} else if Wire.starts_with("storage:") {
			DomainFamilyTier::Storage
		} else if Wire.starts_with("search:") {
			DomainFamilyTier::Search
		} else if Wire.starts_with("terminal:") || Wire.starts_with("localPty:")
		{
			DomainFamilyTier::Terminal
		} else if Wire.starts_with("output:") {
			DomainFamilyTier::Output
		} else if Wire.starts_with("debug:") {
			DomainFamilyTier::Debug
		} else if Wire.starts_with("tasks:") {
			DomainFamilyTier::Tasks
		} else if Wire.starts_with("git:") {
			DomainFamilyTier::Git
		} else {
			return None;
		},
	)
}

/// Whether the Echo dispatcher leaves `Family` native under `Tier`: `true`
/// when the family's tier does not route to Node (or the family has no gate).
#[cfg(feature = "ReactorDomainCommands")]
fn DomainFamilyStaysNative(
	Family:DomainFamilyTier,

	Tier:DomainFastPathTier,
) -> bool {
	match Family {
		DomainFamilyTier::Ungated => true,

		DomainFamilyTier::Storage => !Tier.StorageToNode,

		DomainFamilyTier::Search => !Tier.SearchToNode,

		DomainFamilyTier::Terminal => !Tier.TerminalToNode,

		DomainFamilyTier::Output => !Tier.OutputToNode,

		DomainFamilyTier::Debug => !Tier.DebugToNode,

		DomainFamilyTier::Tasks => !Tier.TasksToNode,

		DomainFamilyTier::Git => !Tier.GitToNode,
	}
}

/// Whether the opt-in `ReactorDomainCommands` fast path may intercept `Wire`
/// under the current tier routing `Tier`.
///
/// Only descriptor-backed wires in the domain families this hook owns
/// (`configuration:`, `environment:`, `workbench:`, `search:`, `storage:`,
/// `workspaces:`, `terminal:`, `localPty:`, `output:`, `debug:`, `scm:`,
/// `commands:`, `process:`, `workingCopy:`, `themes:`, `window:`,
/// `keybinding:`, `decorations:`, `notification:`, `progress:`, `tasks:` and
/// `git:`) are eligible; every other wire returns `false` and keeps the
/// existing Echo dispatcher. A wire in one of those families is still only
/// eligible when `Descriptor::Find::Fn` has a row for it, so a prefix without
/// descriptor rows is never intercepted (`tasks:fetchTasks`,
/// `tasks:taskExecutions`, `git:status` and `progress:report` have no row).
///
/// Within those families the helper mirrors the per-family tier gates of the
/// Echo dispatcher: `storage:*` is skipped when `TierStorage` routes to Node,
/// `search:*` when `TierSearch` does, `terminal:*`/`localPty:*` when
/// `TierTerminal` does, `output:*` when `TierOutputChannel` does,
/// `debug:*` when `TierDebug` does, `tasks:*` when `TierTasks` does and
/// `git:*` when `TierSCM` does. `TierTasks` defaults to Node, so the three
/// `tasks:*` rows are only admitted when the tasks tier resolves to Mountain;
/// `TierSCM` defaults to Mountain, so the ten `git:*` rows are admitted by
/// default and follow the SCM tier when it routes to Node. No
/// `TierConfiguration`, `TierEnvironment`, `TierWorkbench`, `TierWorkspace`,
/// `TierCommands`, `TierProcess`, `TierWorkingCopy`, `TierThemes`,
/// `TierWindow`, `TierKeybinding`, `TierDecorations`, `TierNotification` or
/// `TierProgress` gate exists in this dispatcher, so those families are not
/// tier-gated here either. `scm:*` has no tier gate for its native
/// reads/mutations (`TierSCM` gates `git:*`), and the unconditionally
/// forwarded `scm:createSourceControl` is never admitted. `decorations:get`
/// is likewise never admitted because its handler falls back to a Cocoon
/// provider on a cache miss and it has no descriptor row. `auth:*` is never
/// admitted because its Echo arms forward to Cocoon unconditionally, and
/// `debug:startDebugging`, `debug:stopDebugging` and `debug:getSessions` are
/// never admitted because they relay to Cocoon on the Echo path (always for
/// the first two, on an empty native provider state for the third).
#[cfg(feature = "ReactorDomainCommands")]
fn DomainFastPathApplies(Wire:&str, Tier:DomainFastPathTier) -> bool {
	let Some(Family) = DomainFamilyTierOf(Wire) else {
		return false;
	};

	if crate::IPC::ReactorDomainCommands::Descriptor::Find::Fn(Wire).is_none() {
		return false;
	}

	DomainFamilyStaysNative(Family, Tier)
}

#[cfg(all(test, feature = "ReactorDomainCommands"))]
mod DomainFastPathTest {
	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::{
		DomainFamilyStaysNative,
		DomainFamilyTier,
		DomainFamilyTierOf,
		DomainFastPathApplies,
		DomainFastPathTier,
	};

	/// Every gated family on its Mountain baseline (nothing routes to Node).
	const Native:DomainFastPathTier = DomainFastPathTier {
		StorageToNode:false,
		SearchToNode:false,
		TerminalToNode:false,
		OutputToNode:false,
		DebugToNode:false,
		TasksToNode:false,
		GitToNode:false,
	};

	/// Tier routing with exactly the gated families selected by `Mask`
	/// routed to Node (bit 0 storage, bit 1 search, bit 2 terminal,
	/// bit 3 output, bit 4 debug, bit 5 tasks, bit 6 git).
	fn TierForMask(Mask:u8) -> DomainFastPathTier {
		DomainFastPathTier {
			StorageToNode:Mask & 1 != 0,
			SearchToNode:Mask & 2 != 0,
			TerminalToNode:Mask & 4 != 0,
			OutputToNode:Mask & 8 != 0,
			DebugToNode:Mask & 16 != 0,
			TasksToNode:Mask & 32 != 0,
			GitToNode:Mask & 64 != 0,
		}
	}

	/// Tier routing with only `Family`'s own gate routed to Node.
	fn OnlyFamilyToNode(Family:DomainFamilyTier) -> DomainFastPathTier {
		DomainFastPathTier {
			StorageToNode:Family == DomainFamilyTier::Storage,
			SearchToNode:Family == DomainFamilyTier::Search,
			TerminalToNode:Family == DomainFamilyTier::Terminal,
			OutputToNode:Family == DomainFamilyTier::Output,
			DebugToNode:Family == DomainFamilyTier::Debug,
			TasksToNode:Family == DomainFamilyTier::Tasks,
			GitToNode:Family == DomainFamilyTier::Git,
		}
	}

	/// Tier routing with every gate except `Family`'s own routed to Node.
	fn EveryOtherFamilyToNode(Family:DomainFamilyTier) -> DomainFastPathTier {
		DomainFastPathTier {
			StorageToNode:Family != DomainFamilyTier::Storage,
			SearchToNode:Family != DomainFamilyTier::Search,
			TerminalToNode:Family != DomainFamilyTier::Terminal,
			OutputToNode:Family != DomainFamilyTier::Output,
			DebugToNode:Family != DomainFamilyTier::Debug,
			TasksToNode:Family != DomainFamilyTier::Tasks,
			GitToNode:Family != DomainFamilyTier::Git,
		}
	}

	#[test]
	fn storage_wires_follow_the_storage_tier_gate() {
		for StorageWire in [
			Wire::Storage_Close,
			Wire::Storage_Log_Storage,
			Wire::Storage_On_Did_Change_Items,
		] {
			assert!(
				DomainFastPathApplies(StorageWire, Native),
				"{StorageWire} is interceptable when TierStorage is native"
			);

			assert!(
				DomainFastPathApplies(
					StorageWire,
					DomainFastPathTier {
						SearchToNode:true,
						TerminalToNode:true,
						OutputToNode:true,
						DebugToNode:true,
						TasksToNode:true,
						GitToNode:true,
						..Native
					}
				),
				"{StorageWire} ignores every tier but TierStorage"
			);

			assert!(
				!DomainFastPathApplies(
					StorageWire,
					DomainFastPathTier { StorageToNode:true, ..Native }
				),
				"{StorageWire} must reach Cocoon when TierStorage routes to Node"
			);
		}
	}

	#[test]
	fn search_wires_follow_the_search_tier_gate() {
		for SearchWire in
			[Wire::Search_Clear_Cache, Wire::Search_On_Did_Change_Result]
		{
			assert!(DomainFastPathApplies(SearchWire, Native));

			assert!(DomainFastPathApplies(
				SearchWire,
				DomainFastPathTier {
					StorageToNode:true,
					TerminalToNode:true,
					OutputToNode:true,
					DebugToNode:true,
					TasksToNode:true,
					GitToNode:true,
					..Native
				}
			));

			assert!(!DomainFastPathApplies(
				SearchWire,
				DomainFastPathTier { SearchToNode:true, ..Native }
			));
		}
	}

	#[test]
	fn terminal_and_local_pty_wires_follow_the_terminal_tier_gate() {
		for TerminalWire in [
			Wire::Terminal_Create,
			Wire::Terminal_Dispose,
			Wire::Terminal_Hide,
			Wire::Terminal_Send_Text,
			Wire::Terminal_Show,
			Wire::Local_PTY_Acknowledge_Data_Event,
			Wire::Local_PTY_Get_Profiles,
			Wire::Local_PTY_Get_Terminal_Layout_Info,
			Wire::Local_PTY_Start,
			Wire::Local_PTY_Set_Active,
			Wire::Local_PTY_Set_CWD,
			Wire::Local_PTY_Set_Interacted,
			Wire::Local_PTY_Set_Shell_Integration_Active,
			Wire::Local_PTY_Update_Property,
			Wire::Local_PTY_Shell_Execution_Start,
			Wire::Local_PTY_Shell_Execution_End,
			Wire::Local_PTY_Free_Port_Kill_Process,
			Wire::Local_PTY_Revive_Terminal_Processes,
		] {
			assert!(
				DomainFastPathApplies(TerminalWire, Native),
				"{TerminalWire} is interceptable when TierTerminal is native"
			);

			assert!(
				DomainFastPathApplies(
					TerminalWire,
					DomainFastPathTier {
						StorageToNode:true,
						SearchToNode:true,
						OutputToNode:true,
						DebugToNode:true,
						TasksToNode:true,
						GitToNode:true,
						..Native
					}
				),
				"{TerminalWire} ignores every tier but TierTerminal"
			);

			assert!(
				!DomainFastPathApplies(
					TerminalWire,
					DomainFastPathTier { TerminalToNode:true, ..Native }
				),
				"{TerminalWire} must reach Cocoon when TierTerminal routes to Node"
			);

			assert!(!DomainFastPathApplies(
				TerminalWire,
				DomainFastPathTier {
					StorageToNode:true,
					SearchToNode:true,
					TerminalToNode:true,
					OutputToNode:true,
					DebugToNode:true,
					TasksToNode:false,
					GitToNode:false,
				}
			));
		}
	}

	#[test]
	fn output_and_debug_families_follow_their_tier_gates() {
		// The `output:*` and `debug:*` descriptor rows are landing separately,
		// so exercise the pure family/tier decision here; the end-to-end
		// `DomainFastPathApplies` path composes it with the descriptor check.
		let OutputFamily = DomainFamilyTierOf("output:create")
			.expect("output:create belongs to the output family");

		assert_eq!(OutputFamily, DomainFamilyTier::Output);

		assert!(DomainFamilyStaysNative(OutputFamily, Native));

		assert!(DomainFamilyStaysNative(
			OutputFamily,
			DomainFastPathTier {
				StorageToNode:true,
				SearchToNode:true,
				TerminalToNode:true,
				DebugToNode:true,
				..Native
			}
		));

		assert!(!DomainFamilyStaysNative(
			OutputFamily,
			DomainFastPathTier { OutputToNode:true, ..Native }
		));

		let DebugFamily = DomainFamilyTierOf("debug:getBreakpoints")
			.expect("debug:getBreakpoints belongs to the debug family");

		assert_eq!(DebugFamily, DomainFamilyTier::Debug);

		assert!(DomainFamilyStaysNative(DebugFamily, Native));

		assert!(DomainFamilyStaysNative(
			DebugFamily,
			DomainFastPathTier {
				StorageToNode:true,
				SearchToNode:true,
				TerminalToNode:true,
				OutputToNode:true,
				..Native
			}
		));

		assert!(!DomainFamilyStaysNative(
			DebugFamily,
			DomainFastPathTier { DebugToNode:true, ..Native }
		));
	}

	#[test]
	fn tasks_wires_follow_the_tasks_tier_gate() {
		for TasksWire in [
			Wire::Tasks_Execute_Task,
			Wire::Tasks_Get_Task_Execution,
			Wire::Tasks_Get_Tasks,
		] {
			assert!(
				DomainFastPathApplies(TasksWire, Native),
				"{TasksWire} is interceptable when TierTasks is native"
			);

			assert!(
				DomainFastPathApplies(
					TasksWire,
					DomainFastPathTier {
						StorageToNode:true,
						SearchToNode:true,
						TerminalToNode:true,
						OutputToNode:true,
						DebugToNode:true,
						GitToNode:true,
						..Native
					}
				),
				"{TasksWire} ignores every tier but TierTasks"
			);

			assert!(
				!DomainFastPathApplies(
					TasksWire,
					DomainFastPathTier { TasksToNode:true, ..Native }
				),
				"{TasksWire} must reach Cocoon when TierTasks routes to Node"
			);
		}

		// `tasks:fetchTasks` and `tasks:taskExecutions` are claimed natively by
		// the Task router but have no Vocabulary/Channel constant or descriptor
		// row, so the family prefix never admits them.
		for Uncovered in ["tasks:fetchTasks", "tasks:taskExecutions"] {
			assert_eq!(
				DomainFamilyTierOf(Uncovered),
				Some(DomainFamilyTier::Tasks)
			);

			assert!(!DomainFastPathApplies(Uncovered, Native));
		}
	}

	#[test]
	fn git_wires_follow_the_scm_tier_gate() {
		for GitWire in [
			Wire::Git_Cancel,
			Wire::Git_Checkout,
			Wire::Git_Clone,
			Wire::Git_Exec,
			Wire::Git_Fetch,
			Wire::Git_Is_Available,
			Wire::Git_Pull,
			Wire::Git_Push,
			Wire::Git_Rev_List_Count,
			Wire::Git_Rev_Parse,
		] {
			assert!(
				DomainFastPathApplies(GitWire, Native),
				"{GitWire} is interceptable when TierSCM is native"
			);

			assert!(
				DomainFastPathApplies(
					GitWire,
					DomainFastPathTier {
						StorageToNode:true,
						SearchToNode:true,
						TerminalToNode:true,
						OutputToNode:true,
						DebugToNode:true,
						TasksToNode:true,
						..Native
					}
				),
				"{GitWire} ignores every tier but TierSCM"
			);

			assert!(
				!DomainFastPathApplies(
					GitWire,
					DomainFastPathTier { GitToNode:true, ..Native }
				),
				"{GitWire} must reach Cocoon when TierSCM routes to Node"
			);
		}

		// `git:status` is not a Vocabulary/Channel wire and has no descriptor
		// row, so the family prefix never admits it.
		assert_eq!(
			DomainFamilyTierOf("git:status"),
			Some(DomainFamilyTier::Git)
		);

		assert!(!DomainFastPathApplies("git:status", Native));
	}

	#[test]
	fn provider_relay_wires_that_forward_to_cocoon_are_excluded() {
		for Excluded in [
			Wire::Auth_Get_Sessions,
			Wire::Auth_Create_Session,
			Wire::Auth_Remove_Session,
			Wire::Auth_Validate_Token,
			Wire::Debug_Start_Debugging,
			Wire::Debug_Stop_Debugging,
			Wire::Debug_Get_Sessions,
		] {
			assert_eq!(
				DomainFamilyTierOf(Excluded),
				None,
				"{Excluded} relays to Cocoon on the Echo path"
			);

			for Mask in 0..128u8 {
				assert!(!DomainFastPathApplies(Excluded, TierForMask(Mask)));
			}
		}
	}

	#[test]
	fn ungated_domain_families_stay_native() {
		for UngatedWire in [
			Wire::Configuration_On_Did_Change,
			Wire::Environment_Get,
			Wire::Workspaces_Get_Recently_Opened,
			Wire::Process_Get_Platform,
			Wire::Window_Get_Active_Window_Count,
			Wire::Keybinding_Add,
			Wire::Decorations_Set,
			Wire::Notification_Show,
			Wire::Progress_Begin,
		] {
			for Mask in 0..128u8 {
				assert!(
					DomainFastPathApplies(UngatedWire, TierForMask(Mask)),
					"{UngatedWire} has no Node tier gate in this dispatcher"
				);
			}
		}
	}

	#[test]
	fn keybinding_and_decorations_families_are_ungated_descriptor_rows() {
		for UngatedWire in [
			Wire::Keybinding_Add,
			Wire::Keybinding_Evaluate_When,
			Wire::Keybinding_Get_All,
			Wire::Keybinding_Lookup,
			Wire::Keybinding_Remove,
			Wire::Keybinding_Resolve,
			Wire::Decorations_Clear,
			Wire::Decorations_Get_Many,
			Wire::Decorations_Set,
		] {
			assert_eq!(
				DomainFamilyTierOf(UngatedWire),
				Some(DomainFamilyTier::Ungated),
				"{UngatedWire} reaches a native Echo arm without a Tier* gate"
			);

			for Mask in 0..128u8 {
				assert!(
					DomainFastPathApplies(UngatedWire, TierForMask(Mask)),
					"{UngatedWire} is descriptor-backed and ignores tier routing mask {Mask}"
				);
			}
		}
	}

	#[test]
	fn notification_and_progress_families_are_ungated_descriptor_rows() {
		for UngatedWire in [
			Wire::Notification_Show,
			Wire::Notification_Show_Progress,
			Wire::Notification_Update_Progress,
			Wire::Notification_End_Progress,
			Wire::Progress_Begin,
			Wire::Progress_End,
		] {
			assert_eq!(
				DomainFamilyTierOf(UngatedWire),
				Some(DomainFamilyTier::Ungated),
				"{UngatedWire} reaches a native Echo arm without a Tier* gate"
			);

			for Mask in 0..128u8 {
				assert!(
					DomainFastPathApplies(UngatedWire, TierForMask(Mask)),
					"{UngatedWire} is descriptor-backed and ignores tier routing mask {Mask}"
				);
			}
		}

		// `progress:report` is high-frequency (short-circuited above this hook)
		// and has no descriptor row, so the family prefix never admits it.
		assert_eq!(
			DomainFamilyTierOf(Wire::Progress_Report),
			Some(DomainFamilyTier::Ungated)
		);

		assert!(!DomainFastPathApplies(Wire::Progress_Report, Native));
	}

	#[test]
	fn provider_backed_decoration_read_is_excluded_from_the_fast_path() {
		assert_eq!(
			DomainFamilyTierOf(Wire::Decorations_Get),
			None,
			"decorations:get queries a Cocoon provider on a cache miss"
		);

		for Mask in 0..128u8 {
			assert!(!DomainFastPathApplies(
				Wire::Decorations_Get,
				TierForMask(Mask)
			));
		}
	}

	#[test]
	fn every_descriptor_row_is_classified_and_follows_only_its_own_tier_gate() {
		let Descriptors =
			crate::IPC::ReactorDomainCommands::Descriptor::All::Fn();

		assert!(
			!Descriptors.is_empty(),
			"the descriptor table must not be empty"
		);

		for Descriptor in Descriptors {
			let DescriptorWire = Descriptor.wire;

			let Family = DomainFamilyTierOf(DescriptorWire).unwrap_or_else(|| {
				panic!(
					"{DescriptorWire} has a descriptor row but no domain family classification"
				)
			});

			assert!(
				DomainFastPathApplies(DescriptorWire, Native),
				"{DescriptorWire} ({Family:?}) is descriptor-backed and native on the Mountain baseline"
			);

			assert!(
				DomainFastPathApplies(
					DescriptorWire,
					EveryOtherFamilyToNode(Family)
				),
				"{DescriptorWire} ({Family:?}) ignores every tier except its own"
			);

			assert_eq!(
				DomainFastPathApplies(DescriptorWire, OnlyFamilyToNode(Family)),
				Family == DomainFamilyTier::Ungated,
				"{DescriptorWire} ({Family:?}) only stays interceptable when its own tier is native"
			);
		}
	}

	#[test]
	fn ungated_families_are_classified_without_a_tier_gate() {
		for UngatedWire in [
			"configuration:get",
			"environment:get",
			"workbench:getConfiguration",
			"workspaces:getRecentlyOpened",
			"workspaces:enterWorkspace",
			"workspaces:createUntitledWorkspace",
			"workspaces:deleteUntitledWorkspace",
			"workspaces:addRecentlyOpened",
			"workspaces:removeRecentlyOpened",
			"workspaces:clearRecentlyOpened",
			"commands:getAll",
			"commands:getCommands",
			"process:getPlatform",
			"workingCopy:isDirty",
			"themes:getActive",
			"window:getActiveWindowCount",
			"keybinding:add",
			"keybinding:resolve",
			"decorations:set",
			"decorations:clear",
			"decorations:getMany",
			"notification:show",
			"progress:begin",
			"scm:getSourceControls",
			"scm:setActiveProvider",
		] {
			assert_eq!(
				DomainFamilyTierOf(UngatedWire),
				Some(DomainFamilyTier::Ungated),
				"{UngatedWire} has no tier gate on the Echo path"
			);
		}
	}

	#[test]
	fn unconditionally_forwarded_scm_mutation_is_never_admitted() {
		assert_eq!(
			DomainFamilyTierOf(Wire::SCM_Create_Source_Control),
			None,
			"scm:createSourceControl always forwards to Cocoon on the Echo path"
		);

		assert!(!DomainFastPathApplies(
			Wire::SCM_Create_Source_Control,
			Native
		));
	}

	#[test]
	fn uncovered_and_unknown_wires_are_not_intercepted() {
		assert!(!DomainFastPathApplies("", Native));

		assert!(!DomainFastPathApplies("unknown:wire", Native));

		assert!(!DomainFastPathApplies("file:stat", Native));

		// `terminal:layoutInfo` is only the storage key used by
		// `localPty:get/setTerminalLayoutInfo`; it has no descriptor row and
		// must never be intercepted.
		assert!(!DomainFastPathApplies("terminal:layoutInfo", Native));

		// Admitted prefixes still only intercept descriptor-backed wires:
		// `keybinding:set` is not a descriptor row.
		assert!(!DomainFastPathApplies("keybinding:set", Native));

		// `decorations:get` queries a Cocoon provider on a cache miss and is
		// excluded from the classifier as well as from the descriptor table.
		assert!(!DomainFastPathApplies(Wire::Decorations_Get, Native));

		// `progress:report` is high-frequency and has no descriptor row.
		assert!(!DomainFastPathApplies(Wire::Progress_Report, Native));

		// Uncovered wires in the newly admitted families stay on the Echo
		// dispatcher even when their tiers are native.
		assert!(!DomainFastPathApplies("git:status", Native));

		assert!(!DomainFastPathApplies("tasks:fetchTasks", Native));

		assert!(!DomainFastPathApplies("tasks:taskExecutions", Native));

		// Provider-relay wires whose Echo arms forward to Cocoon are excluded
		// from the classifier as well as from the descriptor table.
		assert!(!DomainFastPathApplies("auth:getSessions", Native));

		assert!(!DomainFastPathApplies("debug:startDebugging", Native));

		assert!(!DomainFastPathApplies("debug:stopDebugging", Native));

		assert!(!DomainFastPathApplies("debug:getSessions", Native));
	}
}

#[cfg(test)]
mod FastPathSpanTest {
	use super::IPCSpanName;

	#[test]
	fn span_name_matches_the_ipc_convention() {
		assert_eq!(
			IPCSpanName("file:readFile", true),
			"land:mountain:ipc:file:readFile"
		);

		assert_eq!(
			IPCSpanName("environment:get", true),
			"land:mountain:ipc:environment:get"
		);
	}

	#[test]
	fn only_failed_outcomes_carry_the_error_suffix() {
		assert_eq!(
			IPCSpanName("file:readFile", false),
			"land:mountain:ipc:file:readFile:error"
		);

		assert_eq!(
			IPCSpanName("environment:get", false),
			"land:mountain:ipc:environment:get:error"
		);

		assert!(
			!IPCSpanName("environment:get", true).ends_with(":error"),
			"successful fast-path spans keep the plain command name"
		);
	}
}

use bbtree::unsync::BBTreeMap;
