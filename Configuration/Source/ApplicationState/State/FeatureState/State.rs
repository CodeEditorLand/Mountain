//! # LibraryMountain::ApplicationState::State::FeatureState::State: composite feature state
//!
//! ## Contract
//!
//! - `FeatureStateStateRow`: aggregates the feature-state components (`Debug`,
//!   `Decorations`, `Diagnostics`, `Documents`, `Keybindings`, `Lifecycle`,
//!   `MainThread`, `NavigationHistory`, `Markers`, `OutputChannels`, `Tasks`,
//!   `Terminals`, `TreeViews`, `Webviews`, `WorkingCopy`) plus
//!   `ExternalURIOpeners`, `ActiveSearches`, `SearchCancellationFlags`,
//!   `SearchIDCounter` and `LanguageProviderCancellations`.
//! - `GetNextTerminalIdentifier() -> u64`: delegates to `Terminals`.
//! - `MUST` start `SearchIDCounter` at 1 in `Default`.
//! - Each auxiliary field has a default-mode raw cell and a reactor-mode handle:
//!   - Without the reactor feature (`not(feature = "...")`): the fields are the
//!     shared `Arc` maps, `Arc<AtomicU64>` counters and `Arc<BBTreeMap<...>>`
//!     cancellation maps used before the auxiliary reactors existed.
//!   - With `ReactorSearch`: `ActiveSearches`, `SearchCancellationFlags` and
//!     `SearchIDCounter` are owned by `SearchReactor::Reactor::SearchReactor`
//!     and reached through `Search: SearchReactor::Handle::Handle`.
//!   - With `ReactorProviders`: `LanguageProviderCancellations` is owned by
//!     `LanguageProviderCancellations::Reactor::LanguageProviderCancellationsReactor`
//!     and reached through `LanguageProviderCancellations::Handle::Handle`.
//!   - With `ReactorMainThread`: `ExternalURIOpeners` is owned by
//!     `ExternalURIOpenersReactor::Reactor::ExternalURIOpenersReactor` and
//!     reached through `ExternalURIOpeners:
//!     ExternalURIOpenersReactor::Handle::Handle`.
//! - Reactor-mode handles publish a new immutable snapshot after every write;
//!   reads borrow the latest snapshot synchronously and writes are typed
//!   commands awaited by the caller. `Default` never spawns a task, so it stays
//!   valid outside a Tokio runtime; an actor starts lazily on the first async
//!   write.
//!
//! ## Limits
//!
//! - Default-mode handle counters are `Relaxed`, so values are unique but carry
//!   no cross-thread ordering guarantee; reactor-mode counters are serialized
//!   through the owning actor and reply after publishing the incremented
//!   snapshot.
//! - Holds no persistence: everything here lives in memory only.

/// Feature state combining all feature-related components.
pub struct FeatureStateStateRow {
	/// Debug provider state.
	pub Debug: DebugState,

	/// File/folder decoration state (git badges, error squiggles, custom
	/// badges).
	pub Decorations: DecorationsState,

	/// Diagnostic errors state.
	pub Diagnostics: DiagnosticsState,

	/// Open documents state.
	pub Documents: DocumentState,

	/// Dynamic keybinding registry.
	pub Keybindings: KeybindingState,

	/// Application lifecycle phase state.
	pub Lifecycle: LifecyclePhaseState,

	/// MainThread feature registries (testing, notebooks, chat, language
	/// models, editors and service providers).
	pub MainThread: MainThreadFeatures::Core::State::CoreStateRow,

	/// Editor navigation history (back/forward stack).
	pub NavigationHistory: NavigationHistoryState,

	/// Marker-related state.
	pub Markers: MarkerState,

	/// Output channel state.
	pub OutputChannels: OutputChannelState,

	/// Active task execution registry.
	pub Tasks: TaskExecutionState,

	/// Terminal instances state.
	pub Terminals: TerminalState,

	/// Tree view providers state.
	pub TreeViews: TreeViewState,

	/// Webview panels state.
	pub Webviews: WebviewState,

	/// Working-copy (dirty) state - drives the dirty dot in editor tabs.
	pub WorkingCopy: WorkingCopyState,

	/// Legacy external URI opener mirror keyed by URI scheme (one opener per
	/// scheme; last registration wins). The unified multi-opener registry is
	/// `Feature.MainThread.Services.URIOpeners` keyed by opener id; both
	/// `url:registerExternalUriOpener` and `MainThreadServices`
	/// `registerUriOpener` keep this mirror in sync, and `OpenExternal`
	/// consults it as a deduplicated fallback before the OS default. Cleared
	/// with `URIOpeners` on Cocoon reconnect.
	#[cfg(not(feature = "ReactorMainThread"))]
	pub ExternalURIOpeners: Arc<
		BBTreeMap<
			String,
			ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration,
		>,
	>,

	/// Active text-search task abort handles, keyed by search_id.
	/// Populated when a `search:findInFiles` task is spawned;
	/// `search:cancel` looks up by ID and calls `abort()`.
	#[cfg(not(feature = "ReactorSearch"))]
	pub ActiveSearches: Arc<BBTreeMap<u64, tokio::task::AbortHandle>>,

	/// Cooperative cancellation scopes for in-flight text searches, keyed by
	/// search_id. The task-level `AbortHandle` in `ActiveSearches` only lands
	/// at an `.await` point, but the ripgrep walk inside
	/// `Search::WorkbenchSearch::TextSearch` is synchronous - the walker polls
	/// the shared `Hosted::Time::Scope::Scope` handle per entry and quits early when
	/// `search:cancel` cancels it.
	#[cfg(not(feature = "ReactorSearch"))]
	pub SearchCancellationFlags:
		Arc<BBTreeMap<u64, Hosted::Time::Scope::Scope>>,

	/// Monotonically increasing counter for minting search IDs.
	#[cfg(not(feature = "ReactorSearch"))]
	pub SearchIDCounter: Arc<AtomicU64>,

	/// `ReactorSearch` mode: handle to the search auxiliary reactor, which
	/// solely owns the active search abort handles, the cooperative
	/// cancellation flags and the search-ID counter after start.
	#[cfg(feature = "ReactorSearch")]
	pub Search: SearchReactor::Handle::Handle,

	/// `ReactorMainThread` mode: handle to the legacy external URI opener
	/// mirror reactor. The handle mirrors `BBTreeMap`'s synchronous read
	/// surface (`read`, `scan`, `contains_key`, `len`, `is_empty`) over the
	/// latest immutable snapshot so read-only callers keep their code; writes
	/// are typed commands.
	#[cfg(feature = "ReactorMainThread")]
	pub ExternalURIOpeners: ExternalURIOpenersReactor::Handle::Handle,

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

/// Pending language-provider cancellations reactor (only compiled under
/// `ReactorProviders`).
#[cfg(feature = "ReactorProviders")]
pub mod LanguageProviderCancellations;

/// In-flight search auxiliary state reactor (only compiled under
/// `ReactorSearch`).
#[cfg(feature = "ReactorSearch")]
pub mod SearchReactor;

/// Legacy external URI opener mirror reactor (only compiled under
/// `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod ExternalURIOpenersReactor;

pub mod InsertExternalURIOpener;

pub mod RemoveExternalURIOpenersByOpenerID;

pub mod ClearExternalURIOpeners;

use std::sync::{Arc, atomic::AtomicU64};

use bbtree::BBTreeMap;
use tokio::sync::watch;

use crate::{
	ApplicationState::State::FeatureState::{
		Diagnostics::{
			Diagnostics::DiagnosticsDiagnostics as DiagnosticsState,
			Markers::DiagnosticsMarkers as MarkerState,
		},
		Editor::{
			Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState,
			Documents::EditorDocuments as DocumentState,
			Keybindings::KeybindingState::KeybindingsKeybindingStateRow as KeybindingState,
			NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState,
			WorkingCopy::EditorWorkingCopy as WorkingCopyState,
		},
		Runtime::{
			Debug::DebugState::DebugDebugStateRow as DebugState,
			LifecyclePhase::RuntimeLifecyclePhaseRow as LifecyclePhaseState,
			MainThreadFeatures,
			Tasks::RuntimeTasksRow as TaskExecutionState,
		},
		State::FeatureStateStateRow as State,
		Surface::{
			OutputChannels::SurfaceOutputChannels as OutputChannelState,
			Terminals::TerminalState::TerminalsTerminalState as TerminalState,
			TreeViews::SurfaceTreeViews as TreeViewState,
			Webviews::WebviewState::WebviewsWebviewState as WebviewState,
		},
	},
	dev_log,
};
