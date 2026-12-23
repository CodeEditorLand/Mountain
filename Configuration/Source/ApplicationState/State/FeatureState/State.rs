//! # LibraryMountain::ApplicationState::State::FeatureState::State: composite feature state
//!
//! ## Contract
//!
//! - `State`: aggregates the feature-state components (`Debug`, `Decorations`,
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

use std::sync::{
	Arc,
	atomic::{AtomicU32, AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use tokio::sync::watch;

use super::{
	Debug::DebugState,
	Decorations::DecorationsState,
	Diagnostics::DiagnosticsState,
	Documents::DocumentState,
	Keybindings::KeybindingState,
	LifecyclePhase::LifecyclePhaseState,
	MainThreadFeatures,
	Markers::MarkerState,
	NavigationHistory::NavigationHistoryState,
	OutputChannels::OutputChannelState,
	Tasks::TaskExecutionState,
	Terminals::TerminalState,
	TreeViews::TreeViewState,
	Webviews::WebviewState,
	WorkingCopy::WorkingCopyState,
};
use crate::dev_log;

/// Feature state combining all feature-related components.
pub struct State {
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
	pub MainThread:MainThreadFeatures::State,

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
		Arc<BBTreeMap<String, ExternalURIOpenerRegistration>>,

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

/// Registration entry for a `vscode.window.registerExternalUriOpener` call.
#[derive(Clone, Debug)]
pub struct ExternalURIOpenerRegistration {
	/// URI scheme this opener handles (e.g. `"http"`, `"https"`).
	pub Scheme:String,

	/// Extension identifier that registered the opener.
	pub ExtensionID:String,

	/// Opener identifier supplied by the extension.
	pub OpenerID:String,
}

impl Default for State {
	fn default() -> Self {
		dev_log!(
			"lifecycle",
			"[FeatureState::State] Initializing default feature state..."
		);

		Self {
			ActiveSearches:Arc::new(BBTreeMap::new()),

			Debug:Default::default(),

			Decorations:Default::default(),

			Diagnostics:Default::default(),

			Documents:Default::default(),

			ExternalURIOpeners:Arc::new(BBTreeMap::new()),

			Keybindings:Default::default(),

			LanguageProviderCancellations:Arc::new(BBTreeMap::new()),

			Lifecycle:Default::default(),

			MainThread:Default::default(),

			Markers:Default::default(),

			NavigationHistory:Default::default(),

			OutputChannels:Default::default(),

			SCMHandleCounter:Arc::new(AtomicU32::new(1)),

			SearchCancellationFlags:Arc::new(BBTreeMap::new()),

			SearchIDCounter:Arc::new(AtomicU64::new(1)),

			Tasks:Default::default(),

			Terminals:Default::default(),

			TreeViews:Default::default(),

			Webviews:Default::default(),

			WorkingCopy:Default::default(),
		}
	}
}

impl State {
	/// Gets the next available unique identifier for a terminal instance.
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Terminals.GetNextTerminalIdentifier()
	}

	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.SCMHandleCounter.fetch_add(1, AtomicOrdering::Relaxed)
	}
}
