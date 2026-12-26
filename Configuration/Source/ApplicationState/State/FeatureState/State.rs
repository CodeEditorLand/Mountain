//! # LibraryMountain::ApplicationState::State::FeatureState::State: composite feature state
//!
//! ## Contract
//!
//! - `Struct`: aggregates the feature-state components (`Debug`, `Decorations`,
//!   `Diagnostics`, `Documents`, `Keybindings`, `Lifecycle`, `MainThread`,
//!   `NavigationHistory`, `Markers`, `OutputChannels`, `Tasks`, `Terminals`,
//!   `TreeViews`, `Webviews`, `WorkingCopy`) plus `SCMHandleCounter`,
//!   `ExternalURIOpeners`, `ActiveSearches`, `SearchCancellationFlags`,
//!   `SearchIDCounter` and `LanguageProviderCancellations`.
//! - `GetNextTerminalIdentifier() -> u64`: delegates to `Terminals`.
//! - `GetNextSourceControlManagementProviderHandle() -> u32`: returns the
//!   current `SCMHandleCounter` value and increments it by one.
//! - `MUST` start `SCMHandleCounter` and `SearchIDCounter` at 1 in `Default`.
//!
//! ## Storage modes
//!
//! Each auxiliary field has a default-mode raw cell and a reactor-mode handle:
//!
//! - Default (`not(feature = "...")`): the fields are the shared `Arc` maps,
//!   `Arc<AtomicU32>`/`Arc<AtomicU64>` counters and `Arc<BBTreeMap<...>>`
//!   cancellation maps used before the auxiliary reactors existed.
//! - `ReactorSearch`: `ActiveSearches`, `SearchCancellationFlags` and
//!   `SearchIDCounter` are owned by `SearchReactor::Reactor::SearchReactor` and
//!   reached through `Search: SearchReactor::Handle::Handle`.
//! - `ReactorProviders`: `LanguageProviderCancellations` is owned by
//!   `LanguageProviderCancellations::Reactor::LanguageProviderCancellationsReactor`
//!   and reached through `LanguageProviderCancellations::Handle::Handle`.
//! - `ReactorDiagnostics`: `SCMHandleCounter` is owned by
//!   `SCMHandleCounter::Reactor::SCMHandleCounterReactor` and reached through
//!   `SCMHandleCounter::Handle::Handle`.
//! - `ReactorMainThread`: `ExternalURIOpeners` is owned by
//!   `ExternalURIOpenersReactor::Reactor::ExternalURIOpenersReactor` and
//!   reached through `ExternalURIOpeners:
//!   ExternalURIOpenersReactor::Handle::Handle`.
//!
//! Reactor-mode handles publish a new immutable snapshot after every write;
//! reads borrow the latest snapshot synchronously and writes are typed
//! commands awaited by the caller. `Default` never spawns a task, so it stays
//! valid outside a Tokio runtime; an actor starts lazily on the first async
//! write.
//!
//! ## Limits
//!
//! - Default-mode handle counters are `Relaxed`, so values are unique but carry
//!   no cross-thread ordering guarantee; reactor-mode counters are serialized
//!   through the owning actor and reply after publishing the incremented
//!   snapshot.
//! - Holds no persistence: everything here lives in memory only.

/// Feature state combining all feature-related components.
pub struct Struct {
	/// Debug provider state.
	pub Debug:DebugState,

	/// File/folder decoration state (git badges, error squiggles, custom
	/// badges).
	pub Decorations:DecorationsState,

	/// Diagnostic errors state.
	pub Diagnostics:DiagnosticsState,

	/// Open documents state.
	pub Documents:DocumentState,

	/// Dynamic keybinding registry.
	pub Keybindings:KeybindingState,

	/// Application lifecycle phase state.
	pub Lifecycle:LifecyclePhaseState,

	/// MainThread feature registries (testing, notebooks, chat, language
	/// models, editors and service providers).
	pub MainThread:MainThreadFeatures::Core::State::Struct,

	/// Editor navigation history (back/forward stack).
	pub NavigationHistory:NavigationHistoryState,

	/// Marker-related state.
	pub Markers:MarkerState,

	/// Output channel state.
	pub OutputChannels:OutputChannelState,

	/// Active task execution registry.
	pub Tasks:TaskExecutionState,

	/// Terminal instances state.
	pub Terminals:TerminalState,

	/// Tree view providers state.
	pub TreeViews:TreeViewState,

	/// Webview panels state.
	pub Webviews:WebviewState,

	/// Working-copy (dirty) state - drives the dirty dot in editor tabs.
	pub WorkingCopy:WorkingCopyState,

	/// Source-control provider handle counter, owned here
	/// (not delegated to MarkerState) so the domain boundary is explicit.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	pub SCMHandleCounter:Arc<AtomicU32>,

	/// `ReactorDiagnostics` mode: handle to the source-control provider handle
	/// counter reactor, which solely owns the counter after start.
	#[cfg(feature = "ReactorDiagnostics")]
	pub SCMHandleCounter:SCMHandleCounter::Handle::Handle,

	/// Legacy external URI opener mirror keyed by URI scheme (one opener per
	/// scheme; last registration wins). The unified multi-opener registry is
	/// `Feature.MainThread.Services.URIOpeners` keyed by opener id; both
	/// `url:registerExternalUriOpener` and `MainThreadServices`
	/// `registerUriOpener` keep this mirror in sync, and `OpenExternal`
	/// consults it as a deduplicated fallback before the OS default. Cleared
	/// with `URIOpeners` on Cocoon reconnect.
	#[cfg(not(feature = "ReactorMainThread"))]
	pub ExternalURIOpeners:
		Arc<BBTreeMap<String, ExternalURIOpenerRegistration::Struct>>,

	/// Active text-search task abort handles, keyed by search_id.
	/// Populated when a `search:findInFiles` task is spawned;
	/// `search:cancel` looks up by ID and calls `abort()`.
	#[cfg(not(feature = "ReactorSearch"))]
	pub ActiveSearches:Arc<BBTreeMap<u64, tokio::task::AbortHandle>>,

	/// Cooperative cancellation flags for in-flight text searches, keyed
	/// by search_id. The task-level `AbortHandle` in `ActiveSearches`
	/// only lands at an `.await` point, but the ripgrep walk inside
	/// `Search::Trait::TextSearch` is synchronous - the walker polls
	/// this flag per entry and quits early when `search:cancel` sets it.
	#[cfg(not(feature = "ReactorSearch"))]
	pub SearchCancellationFlags:
		Arc<BBTreeMap<u64, Arc<std::sync::atomic::AtomicBool>>>,

	/// Monotonically increasing counter for minting search IDs.
	#[cfg(not(feature = "ReactorSearch"))]
	pub SearchIDCounter:Arc<AtomicU64>,

	/// `ReactorSearch` mode: handle to the search auxiliary reactor, which
	/// solely owns the active search abort handles, the cooperative
	/// cancellation flags and the search-ID counter after start.
	#[cfg(feature = "ReactorSearch")]
	pub Search:SearchReactor::Handle::Handle,

	/// `ReactorMainThread` mode: handle to the legacy external URI opener
	/// mirror reactor. The handle mirrors `BBTreeMap`'s synchronous read
	/// surface (`read`, `scan`, `contains_key`, `len`, `is_empty`) over the
	/// latest immutable snapshot so read-only callers keep their code; writes
	/// are typed commands.
	#[cfg(feature = "ReactorMainThread")]
	pub ExternalURIOpeners:ExternalURIOpenersReactor::Handle::Handle,

	/// Pending language-provider cancellation signals, keyed by the
	/// renderer-supplied request identifier. `language:cancelRequest`
	/// looks up the sender and flips it; the provider forward's
	/// `ForwardCancellable` receives the signal via `FnCancellable`
	/// and delivers `CancelOperation` on the wire.
	#[cfg(not(feature = "ReactorProviders"))]
	pub LanguageProviderCancellations:
		Arc<BBTreeMap<String, watch::Sender<bool>>>,

	/// `ReactorProviders` mode: handle to the cancellation reactor, which
	/// solely owns the pending cancellation senders after start. The handle is
	/// cheaply cloneable and is passed to `ForwardCancellable` in place of the
	/// shared map.
	#[cfg(feature = "ReactorProviders")]
	pub LanguageProviderCancellations:
		LanguageProviderCancellations::Handle::Handle,
}

pub mod ExternalURIOpenerRegistration;

pub mod ImplDefault;

pub mod GetNextTerminalIdentifier;

pub mod GetNextSourceControlManagementProviderHandle;

/// Pending language-provider cancellations reactor (only compiled under
/// `ReactorProviders`).
#[cfg(feature = "ReactorProviders")]
pub mod LanguageProviderCancellations;

/// In-flight search auxiliary state reactor (only compiled under
/// `ReactorSearch`).
#[cfg(feature = "ReactorSearch")]
pub mod SearchReactor;

/// Source-control provider handle counter reactor (only compiled under
/// `ReactorDiagnostics`).
#[cfg(feature = "ReactorDiagnostics")]
pub mod SCMHandleCounter;

/// Legacy external URI opener mirror reactor (only compiled under
/// `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod ExternalURIOpenersReactor;

pub mod InsertExternalURIOpener;

pub mod RemoveExternalURIOpenersByOpenerID;

pub mod ClearExternalURIOpeners;

use std::sync::{
	Arc,
	atomic::{AtomicU32, AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use tokio::sync::watch;

use crate::{
	ApplicationState::State::FeatureState::{
		Diagnostics::{
			Diagnostics::Struct as DiagnosticsState,
			Markers::Struct as MarkerState,
		},
		Editor::{
			Decorations::DecorationsState::Struct as DecorationsState,
			Documents::Struct as DocumentState,
			Keybindings::KeybindingState::Struct as KeybindingState,
			NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState,
			WorkingCopy::Struct as WorkingCopyState,
		},
		Runtime::{
			Debug::DebugState::Struct as DebugState,
			LifecyclePhase::Struct as LifecyclePhaseState,
			MainThreadFeatures,
			Tasks::Struct as TaskExecutionState,
		},
		State::Struct as State,
		Surface::{
			OutputChannels::Struct as OutputChannelState,
			Terminals::TerminalState::Struct as TerminalState,
			TreeViews::Struct as TreeViewState,
			Webviews::WebviewState::Struct as WebviewState,
		},
	},
	dev_log,
};
