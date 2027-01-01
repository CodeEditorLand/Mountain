//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState: DebugState

/// Debug state: provider registrations, sessions, breakpoints, focused
/// session/stack item, console buffers and configuration caches.
#[cfg(not(feature = "ReactorDebug"))]
#[derive(Clone)]
pub struct DebugDebugStateRow {
	/// Debug configuration providers organized by debug type.
	pub DebugConfigurationProviders:
		Arc<BBTreeMap<String, DebugConfigurationProviderRegistration>>,

	/// Every configuration provider registered for each debug type, in
	/// registration order (a debug type may register several providers).
	pub DebugConfigurationProviderLists:
		Arc<BBTreeMap<String, Vec<DebugConfigurationProviderRegistration>>>,

	/// Pending awaited DAP responses keyed by request `seq`; resolved when a
	/// DAP `response` message with that `request_seq` arrives.
	pub PendingDAPRequests: Arc<
		Mutex<
			bbtree::unsync::BBTreeMap<
				u64,
				tokio::sync::oneshot::Sender<serde_json::Value>,
			>,
		>,
	>,

	/// Monotonic DAP request sequence counter.
	pub NextDAPSeq: Arc<AtomicU64>,

	/// Debug adapter descriptor factories organized by debug type.
	pub DebugAdapterDescriptorFactories:
		Arc<BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration>>,

	/// Active debug sessions indexed by session-id. Populated by
	/// `DebugProvider::StartDebugging` after the adapter is resolved
	/// (and optionally spawned); removed by `DebugProvider::StopDebugging`.
	/// `SendCommand` reads this map to find
	/// the writer for the targeted session.
	pub DebugSessions: Arc<BBTreeMap<String, DebugSessionEntry>>,

	/// Numeric ext-host debug adapter handles for inline-implementation
	/// adapters, keyed by session id. `SendCommand` calls
	/// `ExtHostDebugService.$sendDAMessage` with this handle and
	/// `StopDebugging` calls `$stopDASession`.
	pub DebugAdapterHandles: Arc<BBTreeMap<String, u32>>,

	/// Breakpoints registered via `debug:addBreakpoints`, keyed by
	/// breakpoint id. Mountain keeps this as the authoritative store so
	/// `debug:getBreakpoints` can be served locally without a Cocoon
	/// round-trip.
	pub Breakpoints: Arc<BBTreeMap<String, BreakpointEntry>>,

	/// Focused debug session id (`None` when no session is focused).
	pub ActiveDebugSessionID: Arc<Mutex<Option<String>>>,

	/// Focused stack item (`stackFrame` or `thread` DTO) or `None`.
	pub ActiveStackItem: Arc<Mutex<Option<serde_json::Value>>>,

	/// Per-session debug console buffers keyed by session id. Each value is
	/// `{ sessionId, lines: [{ category, output }] }`.
	pub DebugConsoles: Arc<BBTreeMap<String, serde_json::Value>>,

	/// Last configurations provided per debug type.
	pub ProvidedConfigurations: Arc<BBTreeMap<String, serde_json::Value>>,

	/// Last resolved configuration per debug type.
	pub ResolvedConfigurations: Arc<BBTreeMap<String, serde_json::Value>>,

	/// Typed provider-registration broker: one owner per debug provider key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

/// Debug state: handles to the three typed debug reactors.
///
/// `ReactorDebug` mode replaces the shared maps/mutexes with:
/// - `Sessions`: session, adapter-handle, breakpoint, focus and console state
///   owned by `Reactor::SessionReactor::SessionReactor`;
/// - `Registry`: provider, adapter-factory and configuration-cache state owned
///   by `Reactor::RegistryReactor::RegistryReactor`;
/// - `Pending`: pending DAP request senders and sequence counter owned by
///   `Reactor::PendingReactor::PendingReactor`.
///
/// Getters stay synchronous and borrow the latest immutable snapshot from
/// `Reactor::Latest`; writers are async typed commands.
#[cfg(feature = "ReactorDebug")]
#[derive(Clone)]
pub struct DebugDebugStateRow {
	/// Handle to the session/breakpoint/console reactor.
	pub Sessions: super::Reactor::SessionHandle::Handle,

	/// Handle to the provider/configuration registry reactor.
	pub Registry: super::Reactor::RegistryHandle::Handle,

	/// Handle to the pending DAP request reactor.
	pub Pending: super::Reactor::PendingHandle::Handle,

	/// Typed provider-registration broker: one owner per debug provider key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

pub mod RegisterDebugConfigurationProvider;

pub mod GetDebugConfigurationProvider;

pub mod GetDebugConfigurationProviders;

pub mod SetDebugConfigurationProviderCapabilities;

pub mod UnregisterDebugConfigurationProviderByHandle;

pub mod NextDAPSequence;

pub mod RegisterPendingDAPRequest;

pub mod ResolvePendingDAPRequest;

pub mod CancelPendingDAPRequest;

pub mod RegisterDebugAdapterDescriptorFactory;

pub mod GetDebugAdapterDescriptorFactory;

pub mod UnregisterDebugAdapterDescriptorFactoryByHandle;

pub mod GetAllDebugConfigurationProviders;

pub mod GetAllDebugAdapterDescriptorFactories;

pub mod RegisterDebugSession;

pub mod GetDebugSession;

pub mod UnregisterDebugSession;

pub mod RegisterDebugAdapterHandle;

pub mod GetDebugAdapterHandle;

pub mod UnregisterDebugAdapterHandle;

pub mod GetDebugSessionIDByAdapterHandle;

pub mod GetAllDebugSessions;

pub mod AddBreakpoints;

pub mod RemoveBreakpoints;

pub mod GetBreakpoints;

pub mod SetActiveDebugSession;

pub mod GetActiveDebugSessionID;

pub mod ClearActiveDebugSession;

pub mod SetActiveStackItem;

pub mod GetActiveStackItem;

pub mod AppendDebugConsole;

pub mod GetDebugConsole;

pub mod GetAllDebugConsoles;

pub mod SetProvidedConfigurations;

pub mod GetProvidedConfigurations;

pub mod SetResolvedConfiguration;

pub mod GetResolvedConfiguration;

pub mod MaxRetainedConsoleLines;

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
		DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
		DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
		DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
	},
	dev_log,
};
