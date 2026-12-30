//! # LibraryMountain::Environment::Runtime::DebugProvider::Contract::ImplDebug: leaf

#[async_trait]
impl Debug::Trait for MountainEnvironment {
	/// Registers a debug configuration provider for `DebugType`.
	async fn RegisterDebugConfigurationProvider(
		&self,

		DebugType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal(
				"Debug::RegisterDebugConfigurationProvider",
			));
		}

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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal(
				"Debug::RegisterDebugAdapterDescriptorFactory",
			));
		}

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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::StartDebugging"));
		}

		let SessionID = StartDebugging::Fn::Fn(
			self,
			FolderURI.clone(),
			Configuration.clone(),
		)
		.await?;

		#[cfg(not(feature = "ReactorDebug"))]
		self.RecordStartedSession(
			&SessionID,
			FolderURI.as_ref(),
			&Configuration,
		);

		#[cfg(feature = "ReactorDebug")]
		self.RecordStartedSession(
			&SessionID,
			FolderURI.as_ref(),
			&Configuration,
		)
		.await;

		if let Some(SessionDTO) = SessionDTOOf(self, &SessionID) {
			FanOutActiveDebugSession(self, Some(SessionDTO), None).await;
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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::SendCommand"));
		}

		SendCommand::Fn(self, SessionID, Command, Arguments).await
	}

	/// Stops a debug session and notifies the extension host.
	async fn StopDebugging(
		&self,

		SessionID:String,
	) -> Result<(), Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::StopDebugging"));
		}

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

		#[cfg(not(feature = "ReactorDebug"))]
		State.ClearActiveDebugSession(&SessionID);

		#[cfg(feature = "ReactorDebug")]
		State.ClearActiveDebugSession(&SessionID).await;

		if let Some(Item) = State.GetActiveStackItem() {
			if Item.get("sessionId").and_then(Value::as_str)
				== Some(SessionID.as_str())
			{
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetActiveStackItem(None);

				#[cfg(feature = "ReactorDebug")]
				State.SetActiveStackItem(None).await;
			}
		}

		// Promote a still-running session so the active pointer never dangles.
		if State.GetActiveDebugSessionID().is_none() {
			let mut Remaining:Vec<String> =
				State.GetAllDebugSessions().keys().cloned().collect();

			Remaining.sort();

			if let Some(Next) = Remaining.first() {
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetActiveDebugSession(Some(Next.clone()));

				#[cfg(feature = "ReactorDebug")]
				State.SetActiveDebugSession(Some(Next.clone())).await;
			}
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.DebugSessions,
			UpdateEntry(&SessionID, |Session| {
				Session.insert("terminated".to_string(), json!(true));

				Session.insert("terminatedAt".to_string(), json!(NowMillis()));
			})
		);

		let ActiveAfter = State.GetActiveDebugSessionID();

		if ActiveBefore != ActiveAfter {
			let ActiveDTO = ActiveAfter
				.as_deref()
				.and_then(|ActiveID| SessionDTOOf(self, ActiveID));

			FanOutActiveDebugSession(self, ActiveDTO, StoppedSidecar).await;
		}

		Result
	}

	/// Returns every tracked debug session.
	async fn GetDebugSessions(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Ok(Vec::new());
		}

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
				.cmp(Right.get("id").and_then(Value::as_str).unwrap_or(""))
		});

		Ok(Sessions)
	}

	/// Returns every stored breakpoint.
	async fn GetBreakpoints(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::GetBreakpoints"));
		}

		Ok(self.ApplicationState.Feature.Debug.GetBreakpoints())
	}

	/// Adds breakpoints to the debug state and emits
	/// `sky://debug/breakpointsChanged`.
	async fn AddBreakpoints(
		&self,

		Breakpoints:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::AddBreakpoints"));
		}

		let Entries = BreakpointEntries::Fn(&Breakpoints);

		if Entries.is_empty() {
			return Ok(());
		}

		let Added:Vec<Value> = Breakpoints
			.iter()
			.filter_map(|Raw| {
				BreakpointEntries::Fn(std::slice::from_ref(Raw))
					.into_iter()
					.next()
					.map(|Entry| BreakpointDeltaRecord(&Entry, Raw))
			})
			.collect();

		#[cfg(not(feature = "ReactorDebug"))]
		self.ApplicationState.Feature.Debug.AddBreakpoints(Entries);

		#[cfg(feature = "ReactorDebug")]
		self.ApplicationState.Feature.Debug.AddBreakpoints(Entries).await;

		FanOutBreakpointsChanged(self, Added, Vec::new()).await;

		Ok(())
	}

	/// Removes breakpoints from the debug state and emits
	/// `sky://debug/breakpointsChanged`.
	async fn RemoveBreakpoints(
		&self,

		Breakpoints:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::RemoveBreakpoints"));
		}

		let mut IDs:Vec<String> = Breakpoints
			.iter()
			.filter_map(|Each| {
				match Each {
					Value::String(Text) => Some(Text.clone()),

					Value::Object(Object) => {
						Object
							.get("id")
							.or_else(|| Object.get("breakpointId"))
							.or_else(|| Object.get("ID"))
							.and_then(Value::as_str)
							.map(str::to_string)
					},

					_ => None,
				}
			})
			.filter(|ID| !ID.is_empty())
			.collect();

		IDs.sort();

		IDs.dedup();

		if IDs.is_empty() {
			return Ok(());
		}

		let State = &self.ApplicationState.Feature.Debug;

		#[cfg(not(feature = "ReactorDebug"))]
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

		#[cfg(feature = "ReactorDebug")]
		let Removed:Vec<Value> = State.Sessions.Read(|Snapshot| {
			IDs.iter()
				.map(|ID| {
					Snapshot
						.Breakpoints
						.get(ID)
						.map(|Entry| BreakpointDeltaRecord(Entry, &Entry.raw))
						.unwrap_or_else(|| json!({ "id": ID }))
				})
				.collect()
		});

		#[cfg(not(feature = "ReactorDebug"))]
		State.RemoveBreakpoints(&IDs);

		#[cfg(feature = "ReactorDebug")]
		State.RemoveBreakpoints(&IDs).await;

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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal(
				"Debug::RegisterDebugAdapterTrackerFactory",
			));
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.DebugTrackerFactories,
			Insert(
				format!("{}:{}", DebugType, FactoryHandle),
				json!({
					"debugType": DebugType,
					"handle": FactoryHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			)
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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal(
				"Debug::RegisterDebugVisualizationProvider",
			));
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.DebugVisualizers,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"debugType": DebugType,
					"handle": ProviderHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			)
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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal(
				"Debug::RegisterDebugVisualizationTreeProvider",
			));
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.DebugVisualizerTrees,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"debugType": DebugType,
					"handle": ProviderHandle,
					"registeredAt": NowMillis(),
					"sidecar": SideCarIdentifier,
				}),
			)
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
		if IsStockDebugOwner() {
			return Err(StockDebugOwnerRefusal("Debug::Evaluate"));
		}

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

		self.SendCommand(SessionID, "evaluate".to_string(), Arguments).await
	}

	/// Returns the stored task definitions as debug tasks.
	async fn FetchDebugTasks(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		#[cfg(not(feature = "ReactorTasks"))]
		{
			Ok(self
				.ApplicationState
				.Feature
				.Tasks
				.TaskDefinitions
				.range_cloned::<u64, _>(..)
				.map(|(_, Task)| Task)
				.collect())
		}

		#[cfg(feature = "ReactorTasks")]
		{
			Ok(self.ApplicationState.Feature.Tasks.Reactor.Read(|Snapshot| {
				Snapshot
					.TaskDefinitions
					.range_cloned::<u64, _>(..)
					.map(|(_, Task)| Task)
					.collect()
			}))
		}
	}

	/// Returns the first tracked debug session as the active session, or
	/// `None` when no session is running.
	async fn GetActiveDebugSession(
		&self,
	) -> Result<Option<Value>, Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Ok(None);
		}

		let State = &self.ApplicationState.Feature.Debug;

		if let Some(ActiveID) = State.GetActiveDebugSessionID() {
			if let Some(Session) = State.GetDebugSession(&ActiveID) {
				return Ok(Some(SessionValue(
					self,
					&Session,
					Some(ActiveID.as_str()),
				)));
			}

			#[cfg(not(feature = "ReactorDebug"))]
			State.ClearActiveDebugSession(&ActiveID);

			#[cfg(feature = "ReactorDebug")]
			State.ClearActiveDebugSession(&ActiveID).await;
		}

		let Sessions = State.GetAllDebugSessions();

		if Sessions.len() == 1 {
			if let Some((ID, Session)) = Sessions.iter().next() {
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetActiveDebugSession(Some(ID.clone()));

				#[cfg(feature = "ReactorDebug")]
				State.SetActiveDebugSession(Some(ID.clone())).await;

				return Ok(Some(SessionValue(
					self,
					Session,
					Some(ID.as_str()),
				)));
			}
		}

		Ok(None)
	}

	/// Returns the focused debug stack item, or `None` when no stack frame or
	/// thread is focused.
	async fn GetActiveStackItem(
		&self,
	) -> Result<Option<Value>, Error_Common::Enum> {
		if IsStockDebugOwner() {
			return Ok(None);
		}

		let State = &self.ApplicationState.Feature.Debug;

		let Some(Item) = State.GetActiveStackItem() else {
			return Ok(None);
		};

		if let Some(SessionID) = Item.get("sessionId").and_then(Value::as_str) {
			if State.GetDebugSession(SessionID).is_none() {
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetActiveStackItem(None);

				#[cfg(feature = "ReactorDebug")]
				State.SetActiveStackItem(None).await;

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
		if IsStockDebugOwner() {
			return Ok(None);
		}

		let State = &self.ApplicationState.Feature.Debug;

		if let Some(ActiveID) = State.GetActiveDebugSessionID() {
			if State.GetDebugSession(&ActiveID).is_some() {
				return Ok(State.GetDebugConsole(&ActiveID));
			}

			#[cfg(not(feature = "ReactorDebug"))]
			State.ClearActiveDebugSession(&ActiveID);

			#[cfg(feature = "ReactorDebug")]
			State.ClearActiveDebugSession(&ActiveID).await;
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
			#[cfg(not(feature = "ReactorDebug"))]
			State.SetResolvedConfiguration(&DebugType, Configuration.clone());

			#[cfg(feature = "ReactorDebug")]
			State
				.SetResolvedConfiguration(&DebugType, Configuration.clone())
				.await;

			return Ok(Some(Configuration));
		}

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		let FolderURIValue = FolderURI.as_ref().map(|Url| Url.as_str());

		let mut ResolvedValue:Option<Value> = None;

		for Registration in &Providers {
			if !Registration.HasResolveMethod {
				continue;
			}

			let Resolved =
				crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
					&IPCProvider,

					&Registration.SideCarIdentifier,

					&format!(
						"{}$resolveDebugConfiguration",

						Target::Enum::ExtHostDebugService.GetTargetPrefix()
					),

					json!([
						Registration.ProviderHandle,

						FolderURIValue,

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
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetResolvedConfiguration(&DebugType, Resolved.clone());

				#[cfg(feature = "ReactorDebug")]
				State
					.SetResolvedConfiguration(&DebugType, Resolved.clone())
					.await;

				Ok(Some(Resolved))
			},

			None => {
				#[cfg(not(feature = "ReactorDebug"))]
				State.SetResolvedConfiguration(
					&DebugType,
					Configuration.clone(),
				);

				#[cfg(feature = "ReactorDebug")]
				State
					.SetResolvedConfiguration(&DebugType, Configuration.clone())
					.await;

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

		let FolderURIValue = FolderURI.as_ref().map(|Url| Url.as_str());

		let mut Configurations:Vec<Value> = Vec::new();

		let mut Called = false;

		for Registration in &Providers {
			if !Registration.HasProvideMethod {
				continue;
			}

			Called = true;

			match crate::Environment::Runtime::DebugProvider::SendDebugRequest::Fn(
				&IPCProvider,

				&Registration.SideCarIdentifier,

				&format!(
					"{}$provideDebugConfigurations",

					Target::Enum::ExtHostDebugService.GetTargetPrefix()
				),

				json!([Registration.ProviderHandle, FolderURIValue]),

				5000,
			)
			.await?
			{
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

		#[cfg(not(feature = "ReactorDebug"))]
		State.SetProvidedConfigurations(&DebugType, Configurations.clone());

		#[cfg(feature = "ReactorDebug")]
		State
			.SetProvidedConfigurations(&DebugType, Configurations.clone())
			.await;

		Ok(Configurations)
	}

	/// Subscribes to breakpoint changes.
	async fn OnDidChangeBreakpoints(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"debug.onDidReceiveDebugSessionCustomEvent",

			ListenerHandle,
		);

		Ok(())
	}
}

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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Helpers::{
		BreakpointDeltaRecord::Fn as BreakpointDeltaRecord,
		FanOutActiveDebugSession::Fn as FanOutActiveDebugSession,
		FanOutBreakpointsChanged::Fn as FanOutBreakpointsChanged,
		NowMillis::Fn as NowMillis,
		SessionDTOOf::Fn as SessionDTOOf,
		SessionValue::Fn as SessionValue,
	},
	IsStockDebugOwner,
	RegisterDebugAdapterDescriptorFactory,
	RegisterDebugConfigurationProvider,
	SendCommand,
	StartDebugging,
	StockDebugOwnerRefusal,
	StopDebugging,
};
use crate::{
	ApplicationState::State::{
		ApplicationState::Struct as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::Struct as BreakpointEntry,
			DebugSessionEntry::Struct as DebugSessionEntry,
		},
	},
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
