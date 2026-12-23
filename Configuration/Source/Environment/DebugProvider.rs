//! # LibraryMountain::Environment::DebugProvider: debug provider facade
//!
//! ## Contract
//!
//! - `Debug::Trait` for `MountainEnvironment`: the impl delegates
//!   `RegisterDebugConfigurationProvider`,
//!   `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand`
//!   and `StopDebugging` to the child modules. `StartDebugging` also records
//!   the session metadata in `MainThread.Services.DebugSessions`, focuses the
//!   new session in `Feature.Debug.ActiveDebugSessionID` and fans
//!   `ExtHostDebugService.$acceptDebugSessionActiveChanged` out to the owning
//!   sidecar; `StopDebugging` clears or promotes the focused session and fans
//!   the same notification when the focused session changed.
//! - Defaults are backed by state/registries: `GetDebugSessions` and
//!   `GetActiveDebugSession` read `Feature.Debug` sessions plus the
//!   MainThread name/configuration metadata; `GetActiveStackItem` reads the
//!   focused DAP stack item; `GetActiveDebugConsole` reads the per-session
//!   console buffer for the focused session (falling back to the global
//!   `""` console when no session is focused);
//!   `GetBreakpoints`/`AddBreakpoints`/`RemoveBreakpoints` read and mutate
//!   `Feature.Debug.Breakpoints`, emit `sky://debug/breakpointsChanged` and
//!   send `$onDidChangeBreakpoints` to Cocoon; both deltas carry normalized
//!   breakpoint records (preserved `id`, `type`/`kind`, `uri`, 0-based
//!   `line`/`character` and 1-based `lineNumber`/`column` for source
//!   breakpoints, function/data identifying fields for the other kinds), and
//!   `RemoveBreakpoints` emits the stored record for each removed id (or
//!   `{ id }` when the id was not stored) instead of bare id strings;
//!   `RegisterDebugAdapterTrackerFactory` stores in
//!   `MainThread.Services.DebugTrackerFactories` and the two visualization
//!   registrations store in `DebugVisualizers`/`DebugVisualizerTrees`;
//!   `Evaluate` sends a DAP `evaluate` command through `SendCommand` only when
//!   the named session (or its inline adapter handle) exists;
//!   `FetchDebugTasks` returns the stored task definitions;
//!   `ResolveDebugConfiguration`/`ProvideDebugConfigurations` reverse-call
//!   `ExtHostDebugService.$resolveDebugConfiguration`/
//!   `$provideDebugConfigurations` for every provider registered for the debug
//!   type (in registration order), caching the result in
//!   `Feature.Debug.ResolvedConfigurations`/`ProvidedConfigurations`; every
//!   `OnDid*` subscription records its handle through `SubscriptionProvider`.
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Active-session, stack-item, console-buffer and configuration caches are
//!   process-local and are not persisted across restarts.
//! - `ResolveDebugConfiguration` returns the input configuration unchanged
//!   when no provider or no resolve method is registered, and `None` when the
//!   provider returns null; `ProvideDebugConfigurations` returns cached
//!   configurations or an empty list when no provider is registered.
//! - `Evaluate` refuses an unknown session id; a known session without a
//!   live stdin pipe or inline adapter handle still falls through
//!   `SendCommand`'s legacy reverse-RPC path. On the stdio and inline-adapter
//!   paths `SendCommand` now registers a pending request by DAP `seq` and
//!   awaits the correlated `response` (resolved from the adapter reader tasks
//!   and `ObserveDapMessage`) for up to 15 s, returning the real DAP response;
//!   only a timeout or an unreadable adapter returns the transport ack.
//! - Spawned/connected adapter reader tasks resolve pending DAP requests and,
//!   when the adapter stream ends, unregister the session, emit
//!   `sky://debug/sessionEnd` and notify the owning sidecar
//!   `$acceptDebugSessionTerminated` (`HandleAdapterExit`).
//! - Stack-item and console state are observed from messages routed through
//!   the `debug.dap-response`/`acceptDAMessage`/`acceptDAError`/`acceptDAExit`
//!   effects and through `ObserveDapMessage`; the spawned/connected adapter
//!   readers also route every parsed DAP message through `ObserveDapMessage`
//!   before the next frame, so they share the same stack-item, console and
//!   custom-event fan-out path.
//! - The active-session and custom-event fan-out notifications use the vanilla
//!   `ExtHostDebugService` method names; Cocoon's reverse dispatcher must map
//!   them to the ext-host proxy for delivery.
//! - `FetchDebugTasks` returns every stored task definition; it does not filter
//!   by debug-configuration task references.
//! - `MainThread.Services.DebugTrackerFactories` is bookkeeping only: Mountain
//!   records each `RegisterDebugAdapterTrackerFactory` registration there but
//!   never reads the registry. The compiled extension host keeps its own
//!   tracker-factory list (`ExtHostDebugService._trackerFactories`) and
//!   creates trackers only inside `$startDASession` for inline
//!   `implementation` adapters, which `StartDebugging` already calls for that
//!   descriptor type. Adapters Mountain spawns or connects itself
//!   (`executable`, `server`, `pipeServer`) do not receive tracker callbacks;
//!   this matches vanilla VS Code, where extension trackers attach to the
//!   extension-host `ExtensionHostDebugAdapter` only.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; debug events fan out out-of-band through Cocoon
//!   `ExtHostDebugService` `$accept*` notifications and `sky://debug/*` events.
//!
//! Cohesive mechanism: the Debug::Trait impl delegates to the child modules;
//! splitting the impl would separate one provider surface.

/// Connects to a debug adapter over a Unix pipe or Windows named pipe.
pub mod ConnectPipeServerAdapter;

/// Connects to a debug adapter via a TCP host:port endpoint.
pub mod ConnectServerAdapter;

/// Registers adapter descriptor factories keyed by debug type.
pub mod RegisterDebugAdapterDescriptorFactory;

/// Registers configuration provider callbacks keyed by debug type.
pub mod RegisterDebugConfigurationProvider;

/// Forwards a DAP command to an active debug adapter session.
pub mod SendCommand;

/// Spawns a debug adapter as a child process from a configured executable.
pub mod SpawnExecutableAdapter;

/// Initiates a new debug session from a folder URI and configuration.
pub mod StartDebugging;

/// Gracefully disconnects and tears down a running debug session.
pub mod StopDebugging;

use std::sync::Arc;

use Common::{
	Debug,
	Debug::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	ApplicationState::State::FeatureState::Debug::{
		BreakpointEntry,
		DebugSessionEntry,
	},
	IPC::WindServiceHandlers::Debug::BreakpointEntries,
};
use crate::dev_log;

#[async_trait]
impl Debug::Trait for MountainEnvironment {
	/// Registers a debug configuration provider for `DebugType`.
	async fn RegisterDebugConfigurationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterDebugConfigurationProvider::Fn(
			self,
			DebugType,
			ProviderHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Registers a debug adapter descriptor factory for `DebugType`.
	async fn RegisterDebugAdapterDescriptorFactory(
		&self,

		DebugType:String,

		FactoryHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterDebugAdapterDescriptorFactory::Fn(
			self,
			DebugType,
			FactoryHandle,
			SideCarIdentifier,
		)
		.await
	}

	/// Starts a debug session for the given configuration.
	async fn StartDebugging(
		&self,

		FolderURI:Option<Url>,

		Configuration:Value,
	) -> Result<String, Error_Common::Enum> {
		let SessionID =
			StartDebugging::Fn(self, FolderURI.clone(), Configuration.clone())
				.await?;

		self.RecordStartedSession(&SessionID, FolderURI.as_ref(), &Configuration);

		if let Some(SessionDto) = SessionDtoOf(self, &SessionID) {
			FanOutActiveDebugSession(self, Some(SessionDto), None).await;
		}

		Ok(SessionID)
	}

	/// Forwards a DAP command to the active session.
	async fn SendCommand(
		&self,

		SessionID:String,

		Command:String,

		Arguments:Value,
	) -> Result<Value, Error_Common::Enum> {
		SendCommand::Fn(self, SessionID, Command, Arguments).await
	}

	/// Stops a debug session and notifies the extension host.
	async fn StopDebugging(
		&self,

		SessionID:String,
	) -> Result<(), Error_Common::Enum> {
		let StoppedSidecar = self
			.ApplicationState
			.Feature
			.Debug
			.GetDebugSession(&SessionID)
			.map(|Session| Session.SideCarIdentifier);

		let ActiveBefore =
			self.ApplicationState.Feature.Debug.GetActiveDebugSessionID();

		let Result = StopDebugging::Fn(self, SessionID.clone()).await;

		let State = &self.ApplicationState.Feature.Debug;

		State.ClearActiveDebugSession(&SessionID);

		if let Some(Item) = State.GetActiveStackItem() {
			if Item.get("sessionId").and_then(Value::as_str)
				== Some(SessionID.as_str())
			{
				State.SetActiveStackItem(None);
			}
		}

		// Promote a still-running session so the active pointer never dangles.
		if State.GetActiveDebugSessionID().is_none() {
			let mut Remaining:Vec<String> =
				State.GetAllDebugSessions().keys().cloned().collect();

			Remaining.sort();

			if let Some(Next) = Remaining.first() {
				State.SetActiveDebugSession(Some(Next.clone()));
			}
		}

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugSessions
			.UpdateEntry(&SessionID, |Session| {
				Session.insert("terminated".to_string(), json!(true));

				Session.insert("terminatedAt".to_string(), json!(NowMillis()));
			});

		let ActiveAfter = State.GetActiveDebugSessionID();

		if ActiveBefore != ActiveAfter {
			let ActiveDto = ActiveAfter
				.as_deref()
				.and_then(|ActiveID| SessionDtoOf(self, ActiveID));

			FanOutActiveDebugSession(self, ActiveDto, StoppedSidecar).await;
		}

		Result
	}

	/// Returns every tracked debug session.
	async fn GetDebugSessions(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		let Active = State.GetActiveDebugSessionID();

		let mut Sessions:Vec<Value> = State
			.GetAllDebugSessions()
			.values()
			.map(|Session| SessionValue(self, Session, Active.as_deref()))
			.collect();

		Sessions.sort_by(|Left, Right| {
			Left.get("id")
				.and_then(Value::as_str)
				.unwrap_or("")
				.cmp(
					Right
						.get("id")
						.and_then(Value::as_str)
						.unwrap_or(""),
				)
		});

		Ok(Sessions)
	}

	/// Returns every stored breakpoint.
	async fn GetBreakpoints(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		Ok(self.ApplicationState.Feature.Debug.GetBreakpoints())
	}

	/// Adds breakpoints to the debug state and emits
	/// `sky://debug/breakpointsChanged`.
	async fn AddBreakpoints(
		&self,

		Breakpoints:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		let Entries = BreakpointEntries(&Breakpoints);

		if Entries.is_empty() {
			return Ok(());
		}

		let Added:Vec<Value> = Breakpoints
			.iter()
			.filter_map(|Raw| {
				BreakpointEntries(std::slice::from_ref(Raw))
					.into_iter()
					.next()
					.map(|Entry| BreakpointDeltaRecord(&Entry, Raw))
			})
			.collect();

		self.ApplicationState.Feature.Debug.AddBreakpoints(Entries);

		FanOutBreakpointsChanged(self, Added, Vec::new()).await;

		Ok(())
	}

	/// Removes breakpoints from the debug state and emits
	/// `sky://debug/breakpointsChanged`.
	async fn RemoveBreakpoints(
		&self,

		Breakpoints:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		let mut IDs:Vec<String> = Breakpoints
			.iter()
			.filter_map(|Each| match Each {
				Value::String(Text) => Some(Text.clone()),

				Value::Object(Object) => Object
					.get("id")
					.or_else(|| Object.get("breakpointId"))
					.or_else(|| Object.get("Id"))
					.and_then(Value::as_str)
					.map(str::to_string),

				_ => None,
			})
			.filter(|ID| !ID.is_empty())
			.collect();

		IDs.sort();

		IDs.dedup();

		if IDs.is_empty() {
			return Ok(());
		}

		let State = &self.ApplicationState.Feature.Debug;

		let Removed:Vec<Value> = IDs
			.iter()
			.map(|ID| {
				State
					.Breakpoints
					.read(ID, |_, Entry| {
						BreakpointDeltaRecord(Entry, &Entry.raw)
					})
					.unwrap_or_else(|| json!({ "id": ID }))
			})
			.collect();

		State.RemoveBreakpoints(&IDs);

		FanOutBreakpointsChanged(self, Vec::new(), Removed).await;

		Ok(())
	}

	/// Registers a debug adapter tracker factory.
	async fn RegisterDebugAdapterTrackerFactory(
		&self,

		DebugType:String,

		FactoryHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugTrackerFactories
			.Insert(
				format!("{}:{}", DebugType, FactoryHandle),
				json!({
					"debugType": DebugType,
					"handle": FactoryHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a debug visualization provider.
	async fn RegisterDebugVisualizationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugVisualizers
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"debugType": DebugType,
					"handle": ProviderHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a debug visualization tree provider.
	async fn RegisterDebugVisualizationTreeProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugVisualizerTrees
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"debugType": DebugType,
					"handle": ProviderHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Evaluates `Expression` in the debug session through a DAP
	/// `evaluate` command.
	async fn Evaluate(
		&self,

		SessionID:String,

		FrameID:Option<u32>,

		Expression:String,

		Context:Option<String>,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		if State.GetDebugSession(&SessionID).is_none()
			&& State.GetDebugAdapterHandle(&SessionID).is_none()
		{
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"SessionID".to_string(),

				Reason:format!(
					"No active debug session '{}' for evaluate",
					SessionID
				),
			});
		}

		let mut Arguments = json!({ "expression": Expression });

		if let Some(FrameID) = FrameID {
			Arguments["frameId"] = json!(FrameID);
		}

		if let Some(Context) = Context {
			Arguments["context"] = json!(Context);
		}

		self.SendCommand(SessionID, "evaluate".to_string(), Arguments)
			.await
	}

	/// Returns the stored task definitions as debug tasks.
	async fn FetchDebugTasks(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		Ok(self
			.ApplicationState
			.Feature
			.Tasks
			.TaskDefinitions
			.range_cloned::<u64, _>(..)
			.map(|(_, Task)| Task)
			.collect())
	}

	/// Returns the first tracked debug session as the active session, or
	/// `None` when no session is running.
	async fn GetActiveDebugSession(
		&self,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		if let Some(ActiveID) = State.GetActiveDebugSessionID() {
			if let Some(Session) = State.GetDebugSession(&ActiveID) {
				return Ok(Some(SessionValue(
					self,
					&Session,
					Some(ActiveID.as_str()),
				)));
			}

			State.ClearActiveDebugSession(&ActiveID);
		}

		let Sessions = State.GetAllDebugSessions();

		if Sessions.len() == 1 {
			if let Some((ID, Session)) = Sessions.iter().next() {
				State.SetActiveDebugSession(Some(ID.clone()));

				return Ok(Some(SessionValue(self, Session, Some(ID.as_str()))));
			}
		}

		Ok(None)
	}

	/// Returns the focused debug stack item, or `None` when no stack frame or
	/// thread is focused.
	async fn GetActiveStackItem(&self) -> Result<Option<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		let Some(Item) = State.GetActiveStackItem() else {
			return Ok(None);
		};

		if let Some(SessionID) =
			Item.get("sessionId").and_then(Value::as_str)
		{
			if State.GetDebugSession(SessionID).is_none() {
				State.SetActiveStackItem(None);

				return Ok(None);
			}
		}

		Ok(Some(Item))
	}

	/// Returns the debug console state for the focused session, or the global
	/// console buffer when no session is focused.
	async fn GetActiveDebugConsole(
		&self,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		if let Some(ActiveID) = State.GetActiveDebugSessionID() {
			if State.GetDebugSession(&ActiveID).is_some() {
				return Ok(State.GetDebugConsole(&ActiveID));
			}

			State.ClearActiveDebugSession(&ActiveID);
		}

		Ok(State.GetDebugConsole(""))
	}

	/// Resolves a debug configuration through the registered configuration
	/// provider for its `type`.
	async fn ResolveDebugConfiguration(
		&self,

		FolderURI:Option<Url>,

		Configuration:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let DebugType = Configuration
			.get("type")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		if DebugType.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Configuration".to_string(),

				Reason:"Missing 'type' field in debug configuration."
					.to_string(),
			});
		}

		let State = &self.ApplicationState.Feature.Debug;

		let Providers = State.GetDebugConfigurationProviders(&DebugType);

		if Providers.is_empty() {
			State.SetResolvedConfiguration(&DebugType, Configuration.clone());

			return Ok(Some(Configuration));
		}

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		let FolderUriValue = FolderURI.as_ref().map(|Url| Url.as_str());

		let mut ResolvedValue:Option<Value> = None;

		for Registration in &Providers {
			if !Registration.HasResolveMethod {
				continue;
			}

			let Resolved = IPCProvider
				.SendRequestToSideCar(
					Registration.SideCarIdentifier.clone(),
					format!(
						"{}$resolveDebugConfiguration",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([
						Registration.ProviderHandle,
						FolderUriValue,
						Configuration,
					]),
					5000,
				)
				.await?;

			if Resolved.is_null() {
				return Ok(None);
			}

			ResolvedValue = Some(Resolved);

			break;
		}

		match ResolvedValue {
			Some(Resolved) => {
				State.SetResolvedConfiguration(&DebugType, Resolved.clone());

				Ok(Some(Resolved))
			},

			None => {
				State.SetResolvedConfiguration(&DebugType, Configuration.clone());

				Ok(Some(Configuration))
			},
		}
	}

	/// Returns the debug configurations provided by the registered provider
	/// for `DebugType`.
	async fn ProvideDebugConfigurations(
		&self,

		DebugType:String,

		FolderURI:Option<Url>,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Debug;

		let Providers = State.GetDebugConfigurationProviders(&DebugType);

		if Providers.is_empty() {
			return Ok(State
				.GetProvidedConfigurations(&DebugType)
				.unwrap_or_default());
		}

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		let FolderUriValue = FolderURI.as_ref().map(|Url| Url.as_str());

		let mut Configurations:Vec<Value> = Vec::new();

		let mut Called = false;

		for Registration in &Providers {
			if !Registration.HasProvideMethod {
				continue;
			}

			Called = true;

			let Response = IPCProvider
				.SendRequestToSideCar(
					Registration.SideCarIdentifier.clone(),
					format!(
						"{}$provideDebugConfigurations",
						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),
					json!([Registration.ProviderHandle, FolderUriValue]),
					5000,
				)
				.await?;

			match Response {
				Value::Null => {},

				Value::Array(Provided) => Configurations.extend(Provided),

				Other => {
					return Err(Error_Common::Enum::IPCError {
						Description:format!(
							"provideDebugConfigurations returned a \
							 non-array response: {}",
							Other
						),
					});
				},
			}
		}

		if !Called {
			return Ok(State
				.GetProvidedConfigurations(&DebugType)
				.unwrap_or_default());
		}

		State.SetProvidedConfigurations(&DebugType, Configurations.clone());

		Ok(Configurations)
	}

	/// Subscribes to breakpoint changes.
	async fn OnDidChangeBreakpoints(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"debug.onDidChangeBreakpoints",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to debug-session start events.
	async fn OnDidStartDebugSession(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"debug.onDidStartDebugSession",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to debug-session termination events.
	async fn OnDidTerminateDebugSession(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"debug.onDidTerminateDebugSession",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active debug-session changes.
	async fn OnDidChangeActiveDebugSession(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"debug.onDidChangeActiveDebugSession",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to debug-session custom events.
	async fn OnDidReceiveDebugSessionCustomEvent(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"debug.onDidReceiveDebugSessionCustomEvent",
			ListenerHandle,
		);

		Ok(())
	}
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Resolves a pending awaited DAP request when `Message` is a DAP `response`
/// carrying `request_seq`; returns whether a waiter existed.
pub(crate) fn ResolveDapResponse(
	State:&Arc<ApplicationState>,

	Message:&Value,
) -> bool {
	if Message.get("type").and_then(Value::as_str) != Some("response") {
		return false;
	}

	let Some(Seq) = Message.get("request_seq").and_then(Value::as_u64) else {
		return false;
	};

	State.Feature.Debug.ResolvePendingDapRequest(Seq, Message)
}

/// Handles an adapter exit detected by a reader task: unregisters the
/// session, emits `sky://debug/sessionEnd` and notifies the owning sidecar
/// `$acceptDebugSessionTerminated` when the session was still tracked.
pub(crate) async fn HandleAdapterExit(
	State:&Arc<ApplicationState>,

	Handle:&tauri::AppHandle<tauri::Wry>,

	IPCProvider:Arc<dyn IPC::Provider::Trait>,

	SessionID:&str,
) {
	let Removed = State.Feature.Debug.UnregisterDebugSession(SessionID);

	let _ = State.Feature.Debug.UnregisterDebugAdapterHandle(SessionID);

	let Some(Entry) = Removed else {
		return;
	};

	let _ = Handle.emit(
		"sky://debug/sessionEnd",
		json!({ "sessionId": SessionID }),
	);

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			Entry.SideCarIdentifier.clone(),
			format!(
				"{}$acceptDebugSessionTerminated",
				Target::Enum::ExtHostDebugService.GetTargetPrefix()
			),
			json!([{
				"id": SessionID,
				"type": Entry.DebugType,
			}]),
		)
		.await
	{
		dev_log!(
			"exthost",
			"warn: [DebugProvider] adapter exit notification failed for '{}': {:?}",
			SessionID,
			Error
		);
	}
}

/// Builds the session DTO returned by `GetDebugSessions` and
/// `GetActiveDebugSession` from the tracked session entry and the MainThread
/// name/configuration metadata.
fn SessionValue(
	Environment:&MountainEnvironment,

	Session:&DebugSessionEntry,

	Active:Option<&str>,
) -> Value {
	let Meta = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Get(&Session.SessionID);

	let Name = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("name"))
		.and_then(Value::as_str)
		.unwrap_or(Session.DebugType.as_str())
		.to_string();

	let Configuration = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("configuration"))
		.cloned()
		.unwrap_or(Value::Null);

	let FolderUri = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("folderUri"))
		.cloned()
		.unwrap_or(Value::Null);

	json!({
		"active": Active == Some(Session.SessionID.as_str()),
		"configuration": Configuration,
		"folderUri": FolderUri.clone(),
		"hasStdin": Session.StdinSender.is_some(),
		"id": Session.SessionID,
		"name": Name,
		"pid": Session.ChildPID,
		"sidecar": Session.SideCarIdentifier,
		"type": Session.DebugType,
		"workspaceFolder": FolderUri.clone(),
	})
}

/// Builds the ext-host `IDebugSessionDto` for `SessionID`, or `None` when the
/// session is not tracked.
pub(crate) fn SessionDtoOf(
	Environment:&MountainEnvironment,

	SessionID:&str,
) -> Option<Value> {
	let Session = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)?;

	let Meta = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Get(SessionID);

	let Name = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("name"))
		.and_then(Value::as_str)
		.unwrap_or(Session.DebugType.as_str())
		.to_string();

	let Configuration = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("configuration"))
		.cloned()
		.unwrap_or(Value::Null);

	let FolderUri = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("folderUri"))
		.cloned()
		.unwrap_or(Value::Null);

	Some(json!({
		"configuration": Configuration,
		"folderUri": FolderUri,
		"id": SessionID,
		"name": Name,
		"type": Session.DebugType,
	}))
}

/// Builds a Sky/Cocoon-facing breakpoint record from a parsed entry and its
/// raw payload: normalizes `id`, `type`/`kind`, `uri`, 0-based `line`/
/// `character` and 1-based `lineNumber`/`column` for source breakpoints and
/// preserves any extra fields (function name, data id, condition, ...).
fn BreakpointDeltaRecord(Entry:&BreakpointEntry, Raw:&Value) -> Value {
	let mut Record = match Raw {
		Value::Object(Object) => Value::Object(Object.clone()),

		_ => json!({}),
	};

	let Declared = Entry.kind.to_lowercase();

	let Kind = if Declared == "function" || Declared == "data" {
		Declared
	} else if Raw.get("dataId").is_some() || Raw.get("src").is_some() {
		"data".to_string()
	} else if Raw.get("functionName").is_some()
		|| (Raw.get("name").is_some()
			&& Raw.get("uri").is_none()
			&& Raw.get("line").is_none()
			&& Raw.get("lineNumber").is_none()
			&& Entry.uri.is_empty())
	{
		"function".to_string()
	} else {
		"source".to_string()
	};

	Record["id"] = json!(Entry.id);

	Record["kind"] = json!(Kind.clone());

	Record["type"] = json!(Kind);

	Record["enabled"] = json!(Entry.enabled);

	if !Entry.uri.is_empty() {
		Record["uri"] = json!(Entry.uri);
	}

	if Kind == "source" {
		let RawStart = Raw
			.get("location")
			.and_then(|Location| Location.get("range"))
			.and_then(|Range| Range.get("start"));

		let Line = match (
			Raw.get("line").and_then(Value::as_u64),
			Raw.get("lineNumber").and_then(Value::as_u64),
			RawStart
				.and_then(|Start| Start.get("line"))
				.and_then(Value::as_u64),
			Entry.line,
		) {
			(Some(Zero), _, _, _) => Some((Zero, Zero + 1)),

			(_, Some(One), _, _) => Some((One.saturating_sub(1), One)),

			(_, _, Some(Zero), _) => Some((Zero, Zero + 1)),

			(_, _, _, One) if One > 0 => Some((One - 1, One)),

			_ => None,
		};

		if let Some((Zero, One)) = Line {
			Record["line"] = json!(Zero);

			Record["lineNumber"] = json!(One);
		}

		let Column = match (
			Raw.get("character").and_then(Value::as_u64),
			Raw.get("column").and_then(Value::as_u64),
			RawStart
				.and_then(|Start| Start.get("character"))
				.and_then(Value::as_u64),
			Entry.column,
		) {
			(Some(Zero), _, _, _) => Some((Zero, Zero + 1)),

			(_, Some(One), _, _) => Some((One.saturating_sub(1), One)),

			(_, _, Some(Zero), _) => Some((Zero, Zero + 1)),

			(_, _, _, Some(One)) if One > 0 => Some((One - 1, One)),

			_ => None,
		};

		if let Some((Zero, One)) = Column {
			Record["character"] = json!(Zero);

			Record["column"] = json!(One);
		}
	}

	Record
}

/// Emits `sky://debug/breakpointsChanged` and sends the same delta to Cocoon
/// as `$onDidChangeBreakpoints`.
pub(crate) async fn FanOutBreakpointsChanged(
	Environment:&MountainEnvironment,

	Added:Vec<Value>,

	Removed:Vec<Value>,
) {
	let Delta = json!({
		"added": Added,
		"changed": [],
		"removed": Removed,
	});

	let _ = Environment.ApplicationHandle.emit(
		Common::IPC::SkyEvent::Enum::DebugBreakpointsChanged.AsStr(),
		Delta.clone(),
	);

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$onDidChangeBreakpoints".to_string(),
			Delta,
		)
		.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] breakpoint fan-out failed: {:?}",
			Error
		);
	}
}

/// Sends `ExtHostDebugService.$acceptDebugSessionActiveChanged` for the given
/// session DTO (or `null` when no session is focused).
pub(crate) async fn FanOutActiveDebugSession(
	Environment:&MountainEnvironment,

	SessionDto:Option<Value>,

	TargetSideCarHint:Option<String>,
) {
	let TargetSideCar = SessionDto
		.as_ref()
		.and_then(|Dto| Dto.get("id").and_then(Value::as_str))
		.and_then(|ID| {
			Environment
				.ApplicationState
				.Feature
				.Debug
				.GetDebugSession(ID)
		})
		.map(|Session| Session.SideCarIdentifier)
		.or(TargetSideCarHint)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Method = format!(
		"{}$acceptDebugSessionActiveChanged",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(TargetSideCar, Method, json!([SessionDto]))
		.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] active session fan-out failed: {:?}",
			Error
		);
	}
}

/// Returns whether `EventName` is a DAP event the workbench's raw debug
/// session handles itself (and therefore not a custom session event).
fn IsStandardDapEvent(EventName:&str) -> bool {
	matches!(
		EventName,
		"initialized"
			| "loadedSource" | "capabilities" | "stopped" | "continued"
			| "thread" | "output" | "breakpoint" | "terminated" | "exited"
			| "progressStart" | "progressUpdate" | "progressEnd"
			| "invalidated" | "memory" | "process" | "module"
	)
}

/// Records the active stack item and debug console lines from one DAP
/// message, and forwards non-standard events to Cocoon as
/// `ExtHostDebugService.$acceptDebugSessionCustomEvent`.
pub(crate) async fn ObserveDapMessage(
	Environment:&MountainEnvironment,

	SessionID:&str,

	Message:&Value,
) {
	let Debug = &Environment.ApplicationState.Feature.Debug;

	let MessageType =
		Message.get("type").and_then(Value::as_str).unwrap_or("");

	// Wake any awaited DAP request (Evaluate/customDebugAdapterRequest) before
	// recording stack/console side effects.
	ResolveDapResponse(&Environment.ApplicationState, Message);

	let EventName = Message.get("event").and_then(Value::as_str);

	let Body = Message.get("body");

	if MessageType == "event" {
		match EventName {
			Some("stopped") => {
				let ThreadID = Body
					.and_then(|Body| Body.get("threadId"))
					.cloned()
					.unwrap_or(Value::Null);

				let Reason = Body
					.and_then(|Body| Body.get("reason"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				Debug.SetActiveStackItem(Some(json!({
					"id": ThreadID.clone(),
					"kind": "thread",
					"reason": Reason,
					"sessionId": SessionID,
					"threadId": ThreadID,
				})));
			},

			Some("continued") | Some("terminated") | Some("exited") => {
				let FocusedSession = Debug
					.GetActiveStackItem()
					.and_then(|Item| {
						Item.get("sessionId")
							.and_then(Value::as_str)
							.map(str::to_string)
					});

				if FocusedSession.as_deref() == Some(SessionID) {
					Debug.SetActiveStackItem(None);
				}
			},

			Some("output") => {
				if let Some(Body) = Body {
					let Category = Body
						.get("category")
						.and_then(Value::as_str)
						.unwrap_or("console");

					let Output = Body
						.get("output")
						.and_then(Value::as_str)
						.unwrap_or("");

					Debug.AppendDebugConsole(SessionID, Category, Output);
				}
			},

			_ => {},
		}
	} else if MessageType == "response"
		&& Message.get("command").and_then(Value::as_str)
			== Some("stackTrace")
	{
		if let Some(Frame) = Body
			.and_then(|Body| Body.get("stackFrames"))
			.and_then(Value::as_array)
			.and_then(|Frames| Frames.first())
		{
			Debug.SetActiveStackItem(Some(json!({
				"column": Frame
					.get("column")
					.cloned()
					.unwrap_or(Value::Null),
				"frameId": Frame.get("id").cloned().unwrap_or(Value::Null),
				"id": Frame.get("id").cloned().unwrap_or(Value::Null),
				"kind": "stackFrame",
				"line": Frame.get("line").cloned().unwrap_or(Value::Null),
				"name": Frame.get("name").cloned().unwrap_or(Value::Null),
				"sessionId": SessionID,
				"sourceUri": Frame
					.get("source")
					.and_then(|Source| Source.get("path"))
					.cloned()
					.unwrap_or(Value::Null),
				"threadId": Frame
					.get("threadId")
					.cloned()
					.unwrap_or(Value::Null),
			})));
		}
	}

	let Some(EventName) = EventName else {
		return;
	};

	if IsStandardDapEvent(EventName) {
		return;
	}

	let Some(SessionDto) = SessionDtoOf(Environment, SessionID) else {
		return;
	};

	let SideCar = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)
		.map(|Session| Session.SideCarIdentifier)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let IPCProvider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Method = format!(
		"{}$acceptDebugSessionCustomEvent",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			SideCar,
			Method,
			json!([
				SessionDto,
				{
					"body": Message.get("body").cloned().unwrap_or(Value::Null),
					"event": EventName,
				}
			]),
		)
		.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] custom event fan-out failed: {:?}",
			Error
		);
	}
}

impl MountainEnvironment {
	/// Records the session metadata in MainThread state and focuses the new
	/// session.
	fn RecordStartedSession(
		&self,

		SessionID:&str,

		FolderURI:Option<&Url>,

		Configuration:&Value,
	) {
		let TrackedType = self
			.ApplicationState
			.Feature
			.Debug
			.GetDebugSession(SessionID)
			.map(|Session| Session.DebugType);

		let ConfiguredType = Configuration
			.get("type")
			.and_then(Value::as_str)
			.unwrap_or("");

		let DebugType = TrackedType.as_deref().unwrap_or(ConfiguredType);

		let ConfiguredName = Configuration
			.get("name")
			.and_then(Value::as_str)
			.unwrap_or(DebugType)
			.to_string();

		let Existing = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugSessions
			.Get(SessionID);

		let ExistingName = Existing.as_ref().and_then(|Entry| {
			Entry
				.get("name")
				.and_then(Value::as_str)
				.map(str::to_string)
		});

		let Name = ExistingName.unwrap_or(ConfiguredName);

		let SessionType = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("type").and_then(Value::as_str))
			.unwrap_or(DebugType)
			.to_string();

		let ConfigurationValue = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("configuration").cloned())
			.unwrap_or_else(|| Configuration.clone());

		let FolderUriValue = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("folderUri").cloned())
			.unwrap_or_else(|| {
				FolderURI
					.map(|Url| Value::String(Url.as_str().to_string()))
					.unwrap_or(Value::Null)
			});

		self.ApplicationState
			.Feature
			.Debug
			.SetActiveDebugSession(Some(SessionID.to_string()));

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugSessions
			.Merge(
				SessionID.to_string(),
				json!({
					"configuration": ConfigurationValue,
					"folderUri": FolderUriValue,
					"name": Name,
					"sessionId": SessionID,
					"startedAt": NowMillis(),
					"type": SessionType,
				}),
			);
	}
}
