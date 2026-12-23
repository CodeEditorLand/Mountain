//! # LibraryMountain::ApplicationState::State::FeatureState::Debug: debug session, provider and breakpoint state
//!
//! ## Contract
//!
//! - `DebugState`: holds provider and adapter-factory registrations keyed by
//!   debug type, active sessions keyed by session id, and breakpoints keyed by
//!   breakpoint id.
//! - `RegisterDebugConfigurationProvider` and
//!   `RegisterDebugAdapterDescriptorFactory`: insert a registration and return
//!   `Ok(())`.
//! - `SetDebugConfigurationProviderCapabilities`: updates the
//!   `HasProvideMethod` / `HasResolveMethod` / `HasResolve2Method` flags on an
//!   existing provider registration so `StartDebugging` can call
//!   `$resolveDebugConfigurationWithSubstitutedVariables` only for providers
//!   that implement it.
//! - `UnregisterDebugConfigurationProviderByHandle` and
//!   `UnregisterDebugAdapterDescriptorFactoryByHandle`: remove the
//!   registration whose numeric handle matches and return it (`None` when no
//!   entry matches).
//! - `RegisterDebugSession`: replaces any entry with the same `SessionID`.
//! - `RegisterDebugAdapterHandle` / `GetDebugAdapterHandle` /
//!   `UnregisterDebugAdapterHandle`: store, read and remove the numeric
//!   ext-host debug adapter handle allocated for an inline-implementation
//!   session (used by `SendCommand` and `StopDebugging`).
//! - `GetDebugSessionIDByAdapterHandle`: reverse-looks up the session id that
//!   owns an inline adapter handle (used by the `acceptDA*` effects to emit
//!   messages under the workbench session id).
//! - `AddBreakpoints`/`RemoveBreakpoints`/`GetBreakpoints`: insert or replace
//!   entries by id, remove by id, and return stored `raw` payloads.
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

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

/// Debug state: provider registrations, sessions and breakpoints.
#[derive(Clone)]
pub struct DebugState {
	/// Debug configuration providers organized by debug type.
	pub DebugConfigurationProviders:
		Arc<BBTreeMap<String, DebugConfigurationProviderRegistration>>,

	/// Debug adapter descriptor factories organized by debug type.
	pub DebugAdapterDescriptorFactories:
		Arc<BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration>>,

	/// Active debug sessions indexed by session-id. Populated by
	/// `DebugProvider::StartDebugging` after the adapter is resolved
	/// (and optionally spawned); removed by `DebugProvider::StopDebugging`
	/// or when the adapter exits. `SendCommand` reads this map to find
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
}

impl Default for DebugState {
	fn default() -> Self {
		dev_log!("exthost", "[DebugState] Initializing default debug state...");

		Self {
			Breakpoints:Arc::new(BBTreeMap::new()),

			DebugAdapterDescriptorFactories:Arc::new(BBTreeMap::new()),

			DebugAdapterHandles:Arc::new(BBTreeMap::new()),

			DebugConfigurationProviders:Arc::new(BBTreeMap::new()),

			DebugSessions:Arc::new(BBTreeMap::new()),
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
		let _ = self.DebugConfigurationProviders.insert(
			debug_type,
			DebugConfigurationProviderRegistration {
				HasProvideMethod:false,

				HasResolve2Method:false,

				HasResolveMethod:false,

				ProviderHandle:provider_handle,

				SideCarIdentifier:sidecar_identifier,
			},
		);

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

		let _ = self
			.DebugConfigurationProviders
			.insert(debug_type.to_string(), Registration);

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
		}

		Removed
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
		let _ = self.DebugSessions.insert(Entry.SessionID.clone(), Entry);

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
		self.DebugSessions.remove(SessionID)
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
}
