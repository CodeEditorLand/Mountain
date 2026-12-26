//! # LibraryMountain::ApplicationState::State::FeatureState::State::ImplDefault: ImplDefault

impl Default for Struct {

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
		State::Struct,
		Surface::{
			OutputChannels::Struct as OutputChannelState,
			Terminals::TerminalState::Struct as TerminalState,
			TreeViews::Struct as TreeViewState,
			Webviews::WebviewState::Struct as WebviewState,
		},
	},
	dev_log,
};
