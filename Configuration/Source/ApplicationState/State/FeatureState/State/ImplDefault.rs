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
use crate::ApplicationState::State::FeatureState::State::Struct;
