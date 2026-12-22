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
//! - `RegisterDebugSession`: replaces any entry with the same `SessionID`.
//! - `AddBreakpoints`/`RemoveBreakpoints`/`GetBreakpoints`: insert or replace
//!   entries by id, remove by id, and return stored `raw` payloads.
//!
//! ## Limits
//!
//! - The `Result<(), String>` register methods never return `Err`.
//! - A missing debug type, session id or breakpoint id yields `None`; removing
//!   an absent breakpoint is a no-op.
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
