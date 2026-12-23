//! # LibraryMountain::ApplicationState::State::FeatureState::Debug: debug session, provider and breakpoint state
//!
//! ## Contract
//!
//! - `DebugState`: holds provider and adapter-factory registrations keyed by
//!   debug type, active sessions keyed by session id, breakpoints keyed by
//!   breakpoint id, the focused session/stack-item/console buffers and the
//!   provided/resolved configuration caches.
//! - `RegisterDebugConfigurationProvider` and
//!   `RegisterDebugAdapterDescriptorFactory`: insert a registration and return
//!   `Ok(())`. Configuration providers are kept both as the latest
//!   per-type entry (`DebugConfigurationProviders`) and in the ordered
//!   `DebugConfigurationProviderLists` so a debug type can register several
//!   providers (`GetDebugConfigurationProviders`).
//! - `NextDapSequence`/`RegisterPendingDapRequest`/`ResolvePendingDapRequest`/
//!   `CancelPendingDapRequest`: correlate awaited DAP responses by request
//!   `seq`; `ResolvePendingDapRequest` returns whether a waiter existed.
//! - `SetDebugConfigurationProviderCapabilities`: updates the
//!   `HasProvideMethod` / `HasResolveMethod` / `HasResolve2Method` flags on an
//!   existing provider registration so `StartDebugging` can call
//!   `$resolveDebugConfigurationWithSubstitutedVariables` only for providers
//!   that implement it.
//! - `UnregisterDebugConfigurationProviderByHandle` and
//!   `UnregisterDebugAdapterDescriptorFactoryByHandle`: remove the
//!   registration whose numeric handle matches and return it (`None` when no
//!   entry matches).
//! - `RegisterDebugSession`: replaces any entry with the same `SessionID`,
//!   focuses the newly registered session and clears the focused stack item.
//! - `UnregisterDebugSession`: removes the entry and, when it was the focused
//!   session, clears or promotes the active pointer and clears a focused
//!   stack item owned by that session.
//! - `RegisterDebugAdapterHandle` / `GetDebugAdapterHandle` /
//!   `UnregisterDebugAdapterHandle`: store, read and remove the numeric
//!   ext-host debug adapter handle allocated for an inline-implementation
//!   session (used by `SendCommand` and `StopDebugging`).
//! - `GetDebugSessionIDByAdapterHandle`: reverse-looks up the session id that
//!   owns an inline adapter handle (used by the `acceptDA*` effects to emit
//!   messages under the workbench session id).
//! - `AddBreakpoints`/`RemoveBreakpoints`/`GetBreakpoints`: insert or replace
//!   entries by id, remove by id, and return stored `raw` payloads.
//! - `SetActiveDebugSession`/`GetActiveDebugSessionID`/
//!   `ClearActiveDebugSession`: maintain the focused session id recorded by
//!   `StartDebugging` and cleared by `StopDebugging` (the pointer may promote
//!   another still-running session after the active one stops).
//! - `SetActiveStackItem`/`GetActiveStackItem`: maintain the focused
//!   `stackFrame`/`thread` DTO derived from DAP `stopped`, `stackTrace`,
//!   `continued` and exit messages.
//! - `AppendDebugConsole`/`GetDebugConsole`/`GetAllDebugConsoles`: maintain a
//!   per-session console buffer (`{ sessionId, lines }`) for
//!   `GetActiveDebugConsole` and diagnostics.
//! - `SetProvidedConfigurations`/`GetProvidedConfigurations` and
//!   `SetResolvedConfiguration`/`GetResolvedConfiguration`: cache the last
//!   configurations a provider supplied/resolved per debug type.
//!
//! ## Limits
//!
//! - The `Result<(), String>` register methods never return `Err`.
//! - A missing debug type, session id or breakpoint id yields `None`; removing
//!   an absent breakpoint is a no-op.
//! - Capability flags default to `false` when the provider was registered
//!   without them; `SetDebugConfigurationProviderCapabilities` returns `Err`
//!   when no provider is registered for the type.
//! - `AddBreakpoints` stores `Entry.raw` as given; it does not populate `raw`
//!   from the other fields.
//! - Active session, stack item, console buffers and configuration caches are
//!   process-local and are not persisted across restarts.
//! - Debug console buffers grow with every recorded line and are not evicted.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::dev_log;

/// Debug configuration provider registration info
#[derive(Clone, Debug)]
pub struct DebugConfigurationProviderRegistration {
	/// The provider handle
	pub ProviderHandle:u32,

	/// The sidecar identifier hosting this provider
	pub SideCarIdentifier:String,

	/// Whether the provider implements `provideDebugConfigurations`.
	pub HasProvideMethod:bool,

	/// Whether the provider implements `resolveDebugConfiguration`.
	pub HasResolveMethod:bool,

	/// Whether the provider implements
	/// `resolveDebugConfigurationWithSubstitutedVariables`.
	pub HasResolve2Method:bool,
}

/// Debug adapter descriptor factory registration info
#[derive(Clone, Debug)]
pub struct DebugAdapterDescriptorFactoryRegistration {
	/// The factory handle
	pub FactoryHandle:u32,

	/// The sidecar identifier hosting this factory
	pub SideCarIdentifier:String,
}

/// Active debug session entry. Lives in the `DebugSessions` map keyed by
/// session-id (`Uuid::new_v4()` allocated by `DebugProvider::StartDebugging`)
/// so subsequent `SendCommand` calls can resolve the writer end of the
/// spawned adapter's stdin pipe and `DisposeSession` can kill the process.
/// `StdinSender` is `None` for debug-types whose adapter descriptor wasn't
/// of the executable kind we know how to spawn (TCP `server` descriptors,
/// `inlineImplementation` descriptors handled entirely in Cocoon, etc.).
/// In those cases we still record the session so command routing can fall
/// through to a reverse-RPC into Cocoon instead of dropping silently.
#[derive(Clone)]
pub struct DebugSessionEntry {
	/// Session ID assigned at `StartDebugging` time.
	pub SessionID:String,

	/// Debug type (e.g. `node`, `chrome`) - mirrors the configuration
	/// `type` field, used for diagnostics and routing.
	pub DebugType:String,

	/// Sidecar that owns the configuration-provider / adapter-descriptor
	/// factory. Used for reverse-RPC dispatch when the adapter is not a
	/// spawned executable.
	pub SideCarIdentifier:String,

	/// Channel that writes raw DAP frame bytes to the adapter's stdin.
	/// `None` for non-executable adapter kinds.
	pub StdinSender:Option<tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,

	/// PID of the spawned adapter process (when applicable). `None` for
	/// non-executable kinds. Mountain doesn't keep a live `Child` handle
	/// here because `Child` isn't `Clone`; the process termination is
	/// signalled via dropping `StdinSender`, which the spawn's
	/// stdout/stderr drain tasks treat as shutdown.
	pub ChildPID:Option<u32>,
}

/// A single breakpoint stored in Mountain's debug state. Mirrors the
/// shape VS Code's `debug:addBreakpoints` IPC argument carries.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BreakpointEntry {
	/// Opaque identifier assigned by VS Code (a UUID string).
	pub id:String,

	/// Breakpoint kind: `"source"`, `"function"`, `"data"`, etc.
	#[serde(default)]
	pub kind:String,

	/// Source URI string (present for source breakpoints).
	#[serde(default)]
	pub uri:String,

	/// 1-based line number (present for source breakpoints).
	#[serde(default)]
	pub line:u64,

	/// 1-based column (optional, source breakpoints).
	#[serde(default)]
	pub column:Option<u64>,

	/// Whether the breakpoint is currently enabled.
	#[serde(default = "DefaultTrue")]
	pub enabled:bool,

	/// Raw JSON value of the full breakpoint payload, preserved so
	/// `debug:getBreakpoints` can round-trip the original shape.
	#[serde(skip)]
	pub raw:serde_json::Value,
}

/// Serde default for `BreakpointEntry::enabled`.
fn DefaultTrue() -> bool { true }

/// Debug state: provider registrations, sessions, breakpoints, focused
/// session/stack item, console buffers and configuration caches.
#[derive(Clone)]
pub struct DebugState {
	/// Debug configuration providers organized by debug type.
	pub DebugConfigurationProviders:
		Arc<BBTreeMap<String, DebugConfigurationProviderRegistration>>,

	/// Every configuration provider registered for each debug type, in
	/// registration order (a debug type may register several providers).
	pub DebugConfigurationProviderLists:
		Arc<BBTreeMap<String, Vec<DebugConfigurationProviderRegistration>>>,

	/// Pending awaited DAP responses keyed by request `seq`; resolved when a
	/// DAP `response` message with that `request_seq` arrives.
	pub PendingDapRequests:Arc<
		Mutex<HashMap<u64, tokio::sync::oneshot::Sender<serde_json::Value>>>,
	>,

	/// Monotonic DAP request sequence counter.
	pub NextDapSeq:Arc<AtomicU64>,

	/// Debug adapter descriptor factories organized by debug type.
	pub DebugAdapterDescriptorFactories:
		Arc<BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration>>,

	/// Active debug sessions indexed by session-id. Populated by
	/// `DebugProvider::StartDebugging` after the adapter is resolved
	/// (and optionally spawned); removed by `DebugProvider::StopDebugging`.
	/// `SendCommand` reads this map to find
	/// the writer for the targeted session.
	pub DebugSessions:Arc<BBTreeMap<String, DebugSessionEntry>>,

	/// Numeric ext-host debug adapter handles for inline-implementation
	/// adapters, keyed by session id. `SendCommand` calls
	/// `ExtHostDebugService.$sendDAMessage` with this handle and
	/// `StopDebugging` calls `$stopDASession`.
	pub DebugAdapterHandles:Arc<BBTreeMap<String, u32>>,

	/// Breakpoints registered via `debug:addBreakpoints`, keyed by
	/// breakpoint id. Mountain keeps this as the authoritative store so
	/// `debug:getBreakpoints` can be served locally without a Cocoon
	/// round-trip.
	pub Breakpoints:Arc<BBTreeMap<String, BreakpointEntry>>,

	/// Focused debug session id (`None` when no session is focused).
	pub ActiveDebugSessionID:Arc<Mutex<Option<String>>>,

	/// Focused stack item (`stackFrame` or `thread` DTO) or `None`.
	pub ActiveStackItem:Arc<Mutex<Option<serde_json::Value>>>,

	/// Per-session debug console buffers keyed by session id. Each value is
	/// `{ sessionId, lines: [{ category, output }] }`.
	pub DebugConsoles:Arc<BBTreeMap<String, serde_json::Value>>,

	/// Last configurations provided per debug type.
	pub ProvidedConfigurations:Arc<BBTreeMap<String, serde_json::Value>>,

	/// Last resolved configuration per debug type.
	pub ResolvedConfigurations:Arc<BBTreeMap<String, serde_json::Value>>,
}

impl Default for DebugState {
	fn default() -> Self {
		dev_log!("exthost", "[DebugState] Initializing default debug state...");

		Self {
			ActiveDebugSessionID:Arc::new(Mutex::new(None)),

			ActiveStackItem:Arc::new(Mutex::new(None)),

			Breakpoints:Arc::new(BBTreeMap::new()),

			DebugAdapterDescriptorFactories:Arc::new(BBTreeMap::new()),

			DebugAdapterHandles:Arc::new(BBTreeMap::new()),

			DebugConfigurationProviders:Arc::new(BBTreeMap::new()),

			DebugConfigurationProviderLists:Arc::new(BBTreeMap::new()),

			DebugConsoles:Arc::new(BBTreeMap::new()),

			DebugSessions:Arc::new(BBTreeMap::new()),

			NextDapSeq:Arc::new(AtomicU64::new(1)),

			PendingDapRequests:Arc::new(Mutex::new(HashMap::new())),

			ProvidedConfigurations:Arc::new(BBTreeMap::new()),

			ResolvedConfigurations:Arc::new(BBTreeMap::new()),
		}
	}
}

impl DebugState {
	/// Registers a debug configuration provider.
	pub fn RegisterDebugConfigurationProvider(
		&self,

		debug_type:String,

		provider_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		let Registration = DebugConfigurationProviderRegistration {
			HasProvideMethod:false,

			HasResolve2Method:false,

			HasResolveMethod:false,

			ProviderHandle:provider_handle,

			SideCarIdentifier:sidecar_identifier,
		};

		let _ = self.DebugConfigurationProviders.insert(
			debug_type.clone(),
			Registration.clone(),
		);

		let mut Providers = self
			.DebugConfigurationProviderLists
			.read(&debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default();

		Providers.retain(|Provider| Provider.ProviderHandle != provider_handle);

		Providers.push(Registration);

		let _ = self
			.DebugConfigurationProviderLists
			.insert(debug_type, Providers);

		Ok(())
	}

	/// Gets a debug configuration provider registration by debug type.
	pub fn GetDebugConfigurationProvider(
		&self,

		debug_type:&str,
	) -> Option<DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders
			.read(debug_type, |_, Provider| Provider.clone())
	}

	/// Gets every configuration provider registered for `debug_type`, in
	/// registration order.
	pub fn GetDebugConfigurationProviders(
		&self,

		debug_type:&str,
	) -> Vec<DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviderLists
			.read(debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default()
	}

	/// Updates the provider capability flags recorded at registration time.
	pub fn SetDebugConfigurationProviderCapabilities(
		&self,

		debug_type:&str,

		has_provide:bool,

		has_resolve:bool,

		has_resolve2:bool,
	) -> Result<(), String> {
		let mut Registration = self
			.DebugConfigurationProviders
			.read(debug_type, |_, Provider| Provider.clone())
			.ok_or_else(|| {
				format!(
					"debug configuration provider not registered for type \
					 '{}'",
					debug_type
				)
			})?;

		Registration.HasProvideMethod = has_provide;

		Registration.HasResolveMethod = has_resolve;

		Registration.HasResolve2Method = has_resolve2;

		let ProviderHandle = Registration.ProviderHandle;

		let _ = self
			.DebugConfigurationProviders
			.insert(debug_type.to_string(), Registration);

		if let Some(mut Providers) = self
			.DebugConfigurationProviderLists
			.read(debug_type, |_, Providers| Providers.clone())
		{
			let mut Updated = false;

			for Provider in &mut Providers {
				if Provider.ProviderHandle == ProviderHandle {
					Provider.HasProvideMethod = has_provide;

					Provider.HasResolveMethod = has_resolve;

					Provider.HasResolve2Method = has_resolve2;

					Updated = true;
				}
			}

			if !Updated {
				if let Some(Last) = Providers.last_mut() {
					Last.HasProvideMethod = has_provide;

					Last.HasResolveMethod = has_resolve;

					Last.HasResolve2Method = has_resolve2;
				}
			}

			let _ = self
				.DebugConfigurationProviderLists
				.insert(debug_type.to_string(), Providers);
		}

		Ok(())
	}

	/// Removes the configuration provider whose handle matches.
	pub fn UnregisterDebugConfigurationProviderByHandle(
		&self,

		handle:u32,
	) -> Option<DebugConfigurationProviderRegistration> {
		let mut Keys = Vec::new();

		let _ = self.DebugConfigurationProviders.scan::<String, ()>(
			..,
			|DebugType, Provider| {
				if Provider.ProviderHandle == handle {
					Keys.push(DebugType.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut Removed = None;

		for Key in Keys {
			Removed = self.DebugConfigurationProviders.remove(&Key);

			if let Some(mut Providers) = self
				.DebugConfigurationProviderLists
				.read(&Key, |_, Providers| Providers.clone())
			{
				Providers
					.retain(|Provider| Provider.ProviderHandle != handle);

				if Providers.is_empty() {
					let _ = self.DebugConfigurationProviderLists.remove(&Key);
				} else {
					let _ = self
						.DebugConfigurationProviderLists
						.insert(Key.clone(), Providers);
				}
			}
		}

		Removed
	}

	/// Allocates the next DAP request sequence number.
	pub fn NextDapSequence(&self) -> u64 {
		self.NextDapSeq.fetch_add(1, Ordering::SeqCst)
	}

	/// Registers a pending DAP request for `seq` and returns its response
	/// receiver.
	pub fn RegisterPendingDapRequest(
		&self,

		seq:u64,
	) -> tokio::sync::oneshot::Receiver<serde_json::Value> {
		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		self.PendingDapRequests.lock().insert(seq, Sender);

		Receiver
	}

	/// Resolves the pending DAP request for `seq` with `Message`; returns
	/// whether a waiter existed.
	pub fn ResolvePendingDapRequest(
		&self,

		seq:u64,

		Message:&serde_json::Value,
	) -> bool {
		match self.PendingDapRequests.lock().remove(&seq) {
			Some(Sender) => Sender.send(Message.clone()).is_ok(),

			None => false,
		}
	}

	/// Drops a pending DAP request that timed out or was abandoned.
	pub fn CancelPendingDapRequest(&self, seq:u64) {
		self.PendingDapRequests.lock().remove(&seq);
	}

	/// Registers a debug adapter descriptor factory.
	pub fn RegisterDebugAdapterDescriptorFactory(
		&self,

		debug_type:String,

		factory_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		let _ = self.DebugAdapterDescriptorFactories.insert(
			debug_type,
			DebugAdapterDescriptorFactoryRegistration {
				FactoryHandle:factory_handle,
				SideCarIdentifier:sidecar_identifier,
			},
		);

		Ok(())
	}

	/// Gets a debug adapter descriptor factory registration by debug type.
	pub fn GetDebugAdapterDescriptorFactory(
		&self,

		debug_type:&str,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		self.DebugAdapterDescriptorFactories
			.read(debug_type, |_, Factory| Factory.clone())
	}

	/// Removes the adapter descriptor factory whose handle matches.
	pub fn UnregisterDebugAdapterDescriptorFactoryByHandle(
		&self,

		handle:u32,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		let mut Keys = Vec::new();

		let _ = self.DebugAdapterDescriptorFactories.scan::<String, ()>(
			..,
			|DebugType, Factory| {
				if Factory.FactoryHandle == handle {
					Keys.push(DebugType.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut Removed = None;

		for Key in Keys {
			Removed = self.DebugAdapterDescriptorFactories.remove(&Key);
		}

		Removed
	}

	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> HashMap<String, DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders.range_cloned::<String, _>(..).collect()
	}

	/// Gets all registered debug adapter descriptor factories.
	pub fn GetAllDebugAdapterDescriptorFactories(
		&self,
	) -> HashMap<String, DebugAdapterDescriptorFactoryRegistration> {
		self.DebugAdapterDescriptorFactories
			.range_cloned::<String, _>(..)
			.collect()
	}

	/// Records an active debug session. Replaces any prior entry under the
	/// same `SessionID` (defensive: shouldn't happen since IDs are uuids).
	pub fn RegisterDebugSession(
		&self,

		Entry:DebugSessionEntry,
	) -> Result<(), String> {
		let SessionID = Entry.SessionID.clone();

		let _ = self.DebugSessions.insert(SessionID.clone(), Entry);

		*self.ActiveDebugSessionID.lock() = Some(SessionID);

		*self.ActiveStackItem.lock() = None;

		Ok(())
	}

	/// Resolves an active session by id, returning a clone of the entry.
	pub fn GetDebugSession(&self, SessionID:&str) -> Option<DebugSessionEntry> {
		self.DebugSessions.read(SessionID, |_, Session| Session.clone())
	}

	/// Removes a session from the registry. Dropping the returned entry's
	/// `StdinSender` triggers the adapter-spawn drain tasks to wind down
	/// (their `recv()` returns `None`) which closes the adapter stdin and
	/// the adapter shuts itself down.
	pub fn UnregisterDebugSession(
		&self,

		SessionID:&str,
	) -> Option<DebugSessionEntry> {
		let Removed = self.DebugSessions.remove(SessionID);

		if Removed.is_some() {
			{
				let mut Guard = self.ActiveDebugSessionID.lock();

				if Guard.as_deref() == Some(SessionID) {
					*Guard = None;

					let mut Remaining:Vec<String> = self
						.GetAllDebugSessions()
						.keys()
						.cloned()
						.collect();

					Remaining.sort();

					if let Some(Next) = Remaining.first() {
						*Guard = Some(Next.clone());
					}
				}
			}

			{
				let mut Stack = self.ActiveStackItem.lock();

				let FocusedSession = Stack
					.as_ref()
					.and_then(|Item| Item.get("sessionId"))
					.and_then(serde_json::Value::as_str)
					.map(str::to_string);

				if FocusedSession.as_deref() == Some(SessionID) {
					*Stack = None;
				}
			}
		}

		Removed
	}

	/// Records the ext-host debug adapter handle allocated for `SessionID`.
	pub fn RegisterDebugAdapterHandle(
		&self,

		SessionID:&str,

		Handle:u32,
	) -> Result<(), String> {
		let _ = self.DebugAdapterHandles.insert(SessionID.to_string(), Handle);

		Ok(())
	}

	/// Returns the ext-host debug adapter handle for `SessionID`.
	pub fn GetDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.read(SessionID, |_, Handle| *Handle)
	}

	/// Removes the ext-host debug adapter handle for `SessionID`.
	pub fn UnregisterDebugAdapterHandle(&self, SessionID:&str) -> Option<u32> {
		self.DebugAdapterHandles.remove(SessionID)
	}

	/// Resolves the session id that owns an ext-host debug adapter handle.
	pub fn GetDebugSessionIDByAdapterHandle(&self, Handle:u32) -> Option<String> {
		let mut Found = None;

		let _ = self.DebugAdapterHandles.scan::<String, ()>(
			..,
			|SessionID, StoredHandle| {
				if *StoredHandle == Handle {
					Found = Some(SessionID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		Found
	}

	/// Snapshot of all active sessions. Used by diagnostic dev_log surfaces
	/// and the reverse-RPC dispatch when no session-id is supplied.
	pub fn GetAllDebugSessions(&self) -> HashMap<String, DebugSessionEntry> {
		self.DebugSessions.range_cloned::<String, _>(..).collect()
	}

	/// Inserts or replaces breakpoints from a `debug:addBreakpoints` call.
	/// The stored `raw` field is returned by `GetBreakpoints` for
	/// round-tripping the payload shape VS Code expects.
	pub fn AddBreakpoints(&self, Entries:Vec<BreakpointEntry>) {
		for Entry in Entries {
			let _ = self.Breakpoints.insert(Entry.id.clone(), Entry);
		}
	}

	/// Removes breakpoints by id. IDs not present are silently skipped.
	pub fn RemoveBreakpoints(&self, IDs:&[String]) {
		for ID in IDs {
			self.Breakpoints.remove(ID.as_str());
		}
	}

	/// Returns the raw JSON values for all stored breakpoints, suitable for
	/// returning directly from `debug:getBreakpoints`.
	pub fn GetBreakpoints(&self) -> Vec<serde_json::Value> {
		let mut Raw = Vec::new();

		let _ = self.Breakpoints.scan::<String, ()>(.., |_, Entry| {
			Raw.push(Entry.raw.clone());

			std::ops::ControlFlow::Continue(())
		});

		Raw
	}

	/// Records `SessionID` as the focused debug session.
	pub fn SetActiveDebugSession(&self, SessionID:Option<String>) {
		*self.ActiveDebugSessionID.lock() = SessionID;
	}

	/// Returns the focused debug session id, if one is recorded.
	pub fn GetActiveDebugSessionID(&self) -> Option<String> {
		self.ActiveDebugSessionID.lock().clone()
	}

	/// Clears the focused session when it matches `SessionID` and returns the
	/// remaining focused session id.
	pub fn ClearActiveDebugSession(&self, SessionID:&str) -> Option<String> {
		let mut Guard = self.ActiveDebugSessionID.lock();

		if Guard.as_deref() == Some(SessionID) {
			*Guard = None;
		}

		Guard.clone()
	}

	/// Records the focused stack item (`stackFrame` or `thread` DTO).
	pub fn SetActiveStackItem(&self, Item:Option<serde_json::Value>) {
		*self.ActiveStackItem.lock() = Item;
	}

	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.ActiveStackItem.lock().clone()
	}

	/// Appends one line to `SessionID`'s debug console buffer and returns the
	/// updated `{ sessionId, lines }` snapshot.
	pub fn AppendDebugConsole(
		&self,

		SessionID:&str,

		Category:&str,

		Output:&str,
	) -> serde_json::Value {
		let Key = SessionID.to_string();

		let mut Lines:Vec<serde_json::Value> = self
			.DebugConsoles
			.read(&Key, |_, Entry| {
				Entry.get("lines").and_then(serde_json::Value::as_array).cloned()
			})
			.flatten()
			.unwrap_or_default();

		Lines.push(serde_json::json!({
			"category": Category,
			"output": Output,
		}));

		let Snapshot = serde_json::json!({
			"lines": Lines,
			"sessionId": SessionID,
		});

		let _ = self.DebugConsoles.insert(Key, Snapshot.clone());

		Snapshot
	}

	/// Returns the debug console snapshot recorded for `SessionID`.
	pub fn GetDebugConsole(
		&self,

		SessionID:&str,
	) -> Option<serde_json::Value> {
		self.DebugConsoles.read(SessionID, |_, Entry| Entry.clone())
	}

	/// Returns every recorded debug console snapshot.
	pub fn GetAllDebugConsoles(&self) -> Vec<serde_json::Value> {
		self.DebugConsoles
			.range_cloned::<String, _>(..)
			.map(|(_, Entry)| Entry)
			.collect()
	}

	/// Caches the configurations provided for `DebugType`.
	pub fn SetProvidedConfigurations(
		&self,

		DebugType:&str,

		Configurations:Vec<serde_json::Value>,
	) {
		let _ = self.ProvidedConfigurations.insert(
			DebugType.to_string(),
			serde_json::Value::Array(Configurations),
		);
	}

	/// Returns the cached configurations provided for `DebugType`.
	pub fn GetProvidedConfigurations(
		&self,

		DebugType:&str,
	) -> Option<Vec<serde_json::Value>> {
		self.ProvidedConfigurations
			.read(DebugType, |_, Entry| Entry.as_array().cloned())
			.flatten()
	}

	/// Caches the last resolved configuration for `DebugType`.
	pub fn SetResolvedConfiguration(
		&self,

		DebugType:&str,

		Configuration:serde_json::Value,
	) {
		let _ = self
			.ResolvedConfigurations
			.insert(DebugType.to_string(), Configuration);
	}

	/// Returns the cached resolved configuration for `DebugType`.
	pub fn GetResolvedConfiguration(
		&self,

		DebugType:&str,
	) -> Option<serde_json::Value> {
		self.ResolvedConfigurations.read(DebugType, |_, Entry| Entry.clone())
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	/// Pending DAP requests resolve by sequence and unknown sequences report
	/// no waiter.
	#[tokio::test]
	async fn resolves_pending_dap_requests_by_sequence() {
		let State = DebugState::default();

		let Seq = State.NextDapSequence();

		assert_eq!(Seq, 1);

		let Receiver = State.RegisterPendingDapRequest(Seq);

		let Message = serde_json::json!({
			"type": "response",
			"request_seq": Seq
		});

		assert!(State.ResolvePendingDapRequest(Seq, &Message));

		assert_eq!(Receiver.await.expect("resolved"), Message);

		assert!(!State.ResolvePendingDapRequest(Seq, &Message));

		assert!(!State.ResolvePendingDapRequest(99, &Message));

		let Cancelled = State.RegisterPendingDapRequest(5);

		State.CancelPendingDapRequest(5);

		assert!(Cancelled.await.is_err());
	}
}
