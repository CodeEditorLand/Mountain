//! # LibraryMountain::ApplicationState::State::FeatureState::State::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl FeatureStateStateRow {

	/// Gets the next available unique identifier for a terminal instance.
	#[cfg(not(feature = "ReactorTerminalState"))]
	pub fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Terminals.GetNextTerminalIdentifier()
	}

	/// Allocates the next available unique identifier for a terminal instance
	/// through the terminal registry reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTerminalState` this is an `async fn` awaiting the registry
	/// actor's allocation reply. The default mode signature is synchronous.
	#[cfg(feature = "ReactorTerminalState")]
	pub async fn GetNextTerminalIdentifier(&self) -> u64 {
		self.Terminals.GetNextTerminalIdentifier().await
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU32, AtomicU64, Ordering as AtomicOrdering},
};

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
