//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn: Wind IPC dispatcher entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command, Arguments, CorrelationID) -> Result<Value,
//!   String>`: internal dispatcher for the Wind IPC path used by the Tauri
//!   command `MountainIPCInvoke` and the `mountain_ipc_invoke` /
//!   `mountain_ipc_invoke_correlated` wrappers; classifies high-frequency
//!   commands, runs the shim, disabled-wire and Reactor fast paths, admits
//!   cancellation, schedules `DispatchRows::Fn` under the cancellation scope
//!   and emits the tail OTLP span and dev logs.
//!
//! ## Errors
//!
//! - Returns an error string when the request is cancelled before or during
//!   dispatch, or when the method is unknown or registered without a dispatch
//!   arm and `TierIPC` does not defer to Cocoon.
//!
//! ## Limits
//!
//! - High-frequency commands skip invoke logging and OTLP spans.
//! - Wire dispatch rows live in `DispatchRows`; fast-path span and domain
//!   admission helpers live in `Span` and `DomainFastPath`.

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
	ApplicationHandle: AppHandle,

	command: String,

	Arguments: Vec<Value>,

	CorrelationID: Option<String>,
) -> Result<Value, String> {
	// Determine high-frequency status first - used to skip OTLP timing,
	// dev-logs and span emission for noisy calls.
	let IsHighFrequencyCommand = matches!(
		command.as_str(),

		Store::Foundation::Vocabulary::IPC::Logger::Log::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Info::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Debug::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Trace::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Warn::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Error::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Critical::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Flush::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Set_Level::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Get_Level::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Register_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Create_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Deregister_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Get_Registered_Loggers::Const
			| Store::Foundation::Vocabulary::IPC::Logger::Set_Visibility::Const
			| Store::Foundation::Vocabulary::IPC::Log::Register_Logger::Const
			| Store::Foundation::Vocabulary::IPC::Log::Create_Logger::Const
			// File system - high-frequency VS Code workbench calls
			| Store::Foundation::Vocabulary::IPC::File::Stat::Const
			| Store::Foundation::Vocabulary::IPC::File::Read_File::Const
			| Store::Foundation::Vocabulary::IPC::File::Readdir::Const
			| Store::Foundation::Vocabulary::IPC::File::Write_File::Const
			| Store::Foundation::Vocabulary::IPC::File::Delete::Const
			| Store::Foundation::Vocabulary::IPC::File::Rename::Const
			| Store::Foundation::Vocabulary::IPC::File::Realpath::Const
			| Store::Foundation::Vocabulary::IPC::File::Read::Const
			| Store::Foundation::Vocabulary::IPC::File::Write::Const
			// fd-table ops - called per-file during project open cascades
			| Store::Foundation::Vocabulary::IPC::File::Open::Const
			| Store::Foundation::Vocabulary::IPC::File::Close::Const
			// Auto-save intent - fires once/second per dirty file
			| Store::Foundation::Vocabulary::IPC::Text_File::Save::Const
			// Storage - polled constantly by VS Code services
			| Store::Foundation::Vocabulary::IPC::Storage::Get_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Update_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Compare_And_Swap::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Keys::Const
			// Configuration - scoped-lookup hot path
			| Store::Foundation::Vocabulary::IPC::Configuration::Lookup::Const
			| Store::Foundation::Vocabulary::IPC::Configuration::Inspect::Const
			// Themes - queried on every decoration/token change
			| Store::Foundation::Vocabulary::IPC::Themes::Get_Color_Theme::Const
			// Output/Progress - emitted in tight loops
			| Store::Foundation::Vocabulary::IPC::Output::Append::Const
			| Store::Foundation::Vocabulary::IPC::Progress::Report::Const
			// Menubar - updated on every editor/selection change
			| Store::Foundation::Vocabulary::IPC::Menubar::Update_Menubar::Const
			// Ack-only event stubs - zero-cost dispatch
			| Store::Foundation::Vocabulary::IPC::Storage::On_Did_Change_Items::Const
			| Store::Foundation::Vocabulary::IPC::Storage::Log_Storage::Const
			// Storage close is a client-side dispose with no Mountain work;
			// `storage:isUsed` is a real query and must stay on the Echo path.
			| Store::Foundation::Vocabulary::IPC::Storage::Close::Const
			| Store::Foundation::Vocabulary::IPC::Configuration::On_Did_Change::Const
			| Store::Foundation::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Folders::Const
			| Store::Foundation::Vocabulary::IPC::Workspaces::On_Did_Change_Workspace_Name::Const
			// Command registry stubs
			| Store::Foundation::Vocabulary::IPC::Commands::Register_Command::Const
			| Store::Foundation::Vocabulary::IPC::Commands::Unregister_Command::Const
			| Store::Foundation::Vocabulary::IPC::Commands::On_Did_Register_Command::Const
			| Store::Foundation::Vocabulary::IPC::Commands::On_Did_Execute_Command::Const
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
	let RunTime: Arc<ApplicationRunTime> =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	// Shim interception pre-check (gated behind TierShim)
	match crate::Shim::Gate::Enabled::Fn() {
		true => {
			match crate::Shim::SwallowMap::ShouldSwallow::Fn(&command) {
				true => {
					match crate::Shim::SwallowMap::GetRedirectTarget::Fn(&command) {
			crate::Shim::SwallowMap::RedirectTarget::SwallowMapRedirectTarget::Mountain => {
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

			crate::Shim::SwallowMap::RedirectTarget::SwallowMapRedirectTarget::None => {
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
		if let Some(Outcome) = super::DispatchRows::HighFrequencyAck(
			&ApplicationHandle,
			command.as_str(),
			&Arguments,
		)
		.await
		{
			return Outcome;
		}
	}

	// Typed Disabled IPC wires (`Common::IPC::Channel::Route::DisabledWire`):
	// a wire in that table has no Mountain host action, so acknowledge it with
	// the typed reason. A family whose configured tier routes to Node is
	// excluded here so the Echo tier gate forwards it to Cocoon instead (for
	// example `storage:close` under `TierStorage=Node`).
	if let Some(Outcome) = DisabledWireAcknowledge(command.as_str()) {
		if !FamilyRoutesToNode(
			command.split(':').next().unwrap_or(command.as_str()),
		) {
			return Outcome;
		}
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
	// reaches the tail OTLP emission of `Fn`, so `Span::EmitFastPathSpan::Fn`
	// emits the call's one OTLP span at the early return instead: only with
	// `Telemetry` on and the command not high-frequency (the high-frequency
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
	if !FamilyRoutesToNode("file")
		&& !SavedConfigurationWire(
			&RunTime.Environment,
			command.as_str(),
			&Arguments,
		) {
		if let Some(Outcome) =
			crate::IPC::CommandRuntime::Dispatch::TryWithContext::Fn::<
				crate::IPC::CommandRuntime::Slice::File,
			>(
				command.as_str(),
				&Arguments,
				crate::IPC::CommandRuntime::Plan::Current::Fn::<
					crate::IPC::CommandRuntime::Slice::File,
				>(),
				&crate::IPC::CommandRuntime::ExecutionContext::Struct::Create(
					RunTime.clone(),
					ApplicationHandle.clone(),
				),
			)
			.await
		{
			#[cfg(feature = "Telemetry")]
			super::Span::EmitFastPathSpan::Fn(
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
	// reaches the tail OTLP emission, so `Span::EmitFastPathSpan::Fn` emits the
	// call's one OTLP span here with the labels projected for that same native
	// observation (`Record::SpanLabelsForOutcome`, no fallback attributes),
	// only with `Telemetry` on and the command not high-frequency. A wire that
	// falls through keeps the existing token/receipt/span flow unchanged.
	//
	// Tier routing is mirrored per family from the Echo dispatcher below:
	// `storage:*` is never intercepted when `TierStorage` routes to Node,
	// `search:*` when `TierSearch` does, `terminal:*`/`localPty:*` when
	// `TierTerminal` does, `output:*` when `TierOutputChannel` does,
	// `debug:*` when `TierDebug` does and `git:*` when `TierSCM` does, so the
	// existing forward-to-Cocoon arms keep ownership. `TierSCM` defaults to
	// Mountain, so the `git:*` rows are intercepted natively by default and
	// follow the SCM tier when it routes to Node. `tasks:*`/`tasks.*` are owned
	// by the stock TypeScript/Node Tasks service (FeatureCore
	// TierGate::External) and always forward to Cocoon; they are never admitted
	// to the native fast path and have no Mountain tier gate.
	// `configuration:*`, `environment:*`, `workbench:*`, `workspaces:*`,
	// `commands:*`, `process:*`, `workingCopy:*`, `themes:*`, `window:*`,
	// `keybinding:*`, `decorations:*`, `notification:*`, `progress:*` and the
	// native `scm:*` reads/mutations have no `Tier*` gate on the Echo path, so
	// they stay native here exactly as they do there; `keybinding:*` and
	// `notification:*` reach native routers and `decorations:*`/`progress:*`
	// reach native handler atoms without any forward-to-Cocoon guard.
	// Provider-relay wires are never admitted to the fast path: `auth:*`
	// (served natively through `Authentication::ContractAuthentication`, but
	// every wire may await the registered extension provider's reverse
	// callback), `scm:createSourceControl` (forwards unconditionally),
	// `debug:startDebugging` / `debug:stopDebugging` (relay-only to Cocoon; the
	// Grove dot wires run the native effect), `debug:getSessions` (relays to
	// Cocoon first and falls back to native provider sessions only when Cocoon
	// returns no list) and `decorations:get`
	// (queries a Cocoon decoration provider on a cache miss, and has no
	// descriptor row). Note that the high-frequency acknowledgement
	// short-circuit above already returns for `configuration:onDidChange`,
	// `output:append`, `themes:getColorTheme`, `progress:report`, the command
	// registry stubs and the native-tier `storage:*` event wires; this hook
	// serves the remaining reachable domain wires and any future
	// descriptor-backed row in the same families. With the feature off this
	// block is absent and the existing Echo path below is unchanged.
	#[cfg(feature = "ReactorDomainCommands")]
	if super::DomainFastPath::Applies::Fn(
		command.as_str(),
		super::DomainFastPath::Tier::Struct {
			StorageToNode: FamilyRoutesToNode("storage"),

			SearchToNode: FamilyRoutesToNode("search"),

			TerminalToNode: FamilyRoutesToNode("terminal"),

			OutputToNode: FamilyRoutesToNode("output"),

			DebugToNode: FamilyRoutesToNode("debug"),

			GitToNode: FamilyRoutesToNode("git"),
		},
	) {
		if let Some(Outcome) =
			crate::IPC::CommandRuntime::Dispatch::TryWithContext::Fn::<
				crate::IPC::CommandRuntime::Slice::Domain,
			>(
				command.as_str(),
				&Arguments,
				crate::IPC::CommandRuntime::Plan::Current::Fn::<
					crate::IPC::CommandRuntime::Slice::Domain,
				>(),
				&crate::IPC::CommandRuntime::ExecutionContext::Struct::Create(
					RunTime.clone(),
					ApplicationHandle.clone(),
				),
			)
			.await
		{
			#[cfg(feature = "Telemetry")]
			super::Span::EmitFastPathSpan::Fn(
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

			let DispatchOutcome = super::DispatchRows::Fn(
				RunTime,
				ApplicationHandle,
				command,
				Arguments,
				#[cfg(all(
					feature = "ReactorObservation",
					feature = "ReactorCoverage"
				))]
				DispatchObservationToken,
			)
			.await;

			if ResultSender.send(DispatchOutcome).is_err() {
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
			crate::RunTime::Execute::ReactorLanes::Lane::ReactorLanesLaneEnum::from(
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

use std::sync::Arc;

use serde_json::Value;

use tauri::{AppHandle, Manager};

use Store::Foundation::Discard::{self, Reason::DiscardReasonRow as Reason};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;

use crate::dev_log;

use crate::IPC::WindServiceHandlers::Shared::Utilities::{
	Path::UserdataDir::Ensure::Fn as ensure_userdata_dirs,
	Wire::ChannelPriority::Fn as ResolveChannelPriority,
};

use super::super::super::{
	Invoke::DisabledWire::Acknowledge as DisabledWireAcknowledge,
	Tier::Routing::FamilyRoutesToNode::Fn as FamilyRoutesToNode,
};

#[cfg(feature = "ReactorCommands")]
use crate::Environment::Workspace::ConfigurationProvider::UpdateValue::CaptureSavedConfiguration::WireAffectsSavedConfiguration as SavedConfigurationWire;
