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
//! ## Limits
//!
//! - The handle counters are `Relaxed`, so values are unique but carry no
//!   cross-thread ordering guarantee.
//! - Holds no persistence: everything here lives in memory only.

use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use tokio::sync::watch;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct as DebugState;
use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct as DecorationsState;
use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Struct as DiagnosticsState;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct as DocumentState;
use crate::ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::Struct as KeybindingState;
use crate::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct as LifecyclePhaseState;
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures;
use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct as MarkerState;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct as NavigationHistoryState;
use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::Struct as OutputChannelState;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct as TaskExecutionState;
use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct as TerminalState;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct as TreeViewState;
use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Struct as WebviewState;
use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::Struct as WorkingCopyState;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::State::Struct as State;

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
	pub SCMHandleCounter:Arc<AtomicU32>,

	/// Legacy external URI opener mirror keyed by URI scheme (one opener per
	/// scheme; last registration wins). The unified multi-opener registry is
	/// `Feature.MainThread.Services.UriOpeners` keyed by opener id; both
	/// `url:registerExternalUriOpener` and `MainThreadServices`
	/// `registerUriOpener` keep this mirror in sync, and `OpenExternal`
	/// consults it as a deduplicated fallback before the OS default. Cleared
	/// with `UriOpeners` on Cocoon reconnect.
	pub ExternalURIOpeners:
		Arc<BBTreeMap<String, ExternalURIOpenerRegistration::Struct>>,

	/// Active text-search task abort handles, keyed by search_id.
	/// Populated when a `search:findInFiles` task is spawned;
	/// `search:cancel` looks up by ID and calls `abort()`.
	pub ActiveSearches:Arc<BBTreeMap<u64, tokio::task::AbortHandle>>,

	/// Cooperative cancellation flags for in-flight text searches, keyed
	/// by search_id. The task-level `AbortHandle` in `ActiveSearches`
	/// only lands at an `.await` point, but the ripgrep walk inside
	/// `Search::Trait::TextSearch` is synchronous - the walker polls
	/// this flag per entry and quits early when `search:cancel` sets it.
	pub SearchCancellationFlags:
		Arc<BBTreeMap<u64, Arc<std::sync::atomic::AtomicBool>>>,

	/// Monotonically increasing counter for minting search IDs.
	pub SearchIDCounter:Arc<AtomicU64>,

	/// Pending language-provider cancellation signals, keyed by the
	/// renderer-supplied request identifier. `language:cancelRequest`
	/// looks up the sender and flips it; the provider forward's
	/// `ForwardCancellable` receives the signal via `FnCancellable`
	/// and delivers `CancelOperation` on the wire.
	pub LanguageProviderCancellations:
		Arc<BBTreeMap<String, watch::Sender<bool>>>,
}

pub mod ExternalURIOpenerRegistration;
pub mod ImplDefault;
pub mod GetNextTerminalIdentifier;
pub mod GetNextSourceControlManagementProviderHandle;
