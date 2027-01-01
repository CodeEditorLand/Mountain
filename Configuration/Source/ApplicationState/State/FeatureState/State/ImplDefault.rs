//! # LibraryMountain::ApplicationState::State::FeatureState::State::ImplDefault: ImplDefault

impl Default for FeatureStateStateRow {
	fn default() -> Self {
		dev_log!(
			"lifecycle",
			"[FeatureState::State] Initializing default feature state..."
		);

		Self {
			#[cfg(not(feature = "ReactorSearch"))]
			ActiveSearches: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorSearch")]
			Search: super::SearchReactor::Handle::Handle::new(),

			Debug: Default::default(),

			Decorations: Default::default(),

			Diagnostics: Default::default(),

			Documents: Default::default(),

			#[cfg(not(feature = "ReactorMainThread"))]
			ExternalURIOpeners: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorMainThread")]
			ExternalURIOpeners:
				super::ExternalURIOpenersReactor::Handle::Handle::new(),

			Keybindings: Default::default(),

			#[cfg(not(feature = "ReactorProviders"))]
			LanguageProviderCancellations: Arc::new(BBTreeMap::new()),

			#[cfg(feature = "ReactorProviders")]
			LanguageProviderCancellations:
				super::LanguageProviderCancellations::Handle::Handle::new(),

			Lifecycle: Default::default(),

			MainThread: Default::default(),

			Markers: Default::default(),

			NavigationHistory: Default::default(),

			OutputChannels: Default::default(),

			#[cfg(not(feature = "ReactorSearch"))]
			SearchCancellationFlags: Arc::new(BBTreeMap::new()),

			#[cfg(not(feature = "ReactorSearch"))]
			SearchIDCounter: Arc::new(AtomicU64::new(1)),

			Tasks: Default::default(),

			Terminals: Default::default(),

			TreeViews: Default::default(),

			Webviews: Default::default(),

			WorkingCopy: Default::default(),
		}
	}
}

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
		State::FeatureStateStateRow,
		Surface::{
			OutputChannels::SurfaceOutputChannels as OutputChannelState,
			Terminals::TerminalState::TerminalsTerminalState as TerminalState,
			TreeViews::SurfaceTreeViews as TreeViewState,
			Webviews::WebviewState::WebviewsWebviewState as WebviewState,
		},
	},
	dev_log,
};
