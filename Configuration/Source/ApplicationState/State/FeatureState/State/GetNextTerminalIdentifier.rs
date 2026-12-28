//! # LibraryMountain::ApplicationState::State::FeatureState::State::GetNextTerminalIdentifier: GetNextTerminalIdentifier

impl Struct {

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
