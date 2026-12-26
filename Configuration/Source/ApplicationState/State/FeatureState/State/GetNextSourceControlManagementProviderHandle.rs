//! # LibraryMountain::ApplicationState::State::FeatureState::State::GetNextSourceControlManagementProviderHandle: GetNextSourceControlManagementProviderHandle

#[cfg(not(feature = "ReactorDiagnostics"))]
impl Struct {
	/// Gets the next available unique identifier for an SCM provider.
	pub fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.SCMHandleCounter.fetch_add(1, AtomicOrdering::Relaxed)
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl Struct {
	/// Gets the next available unique identifier for an SCM provider.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: the counter is owned
	/// by the source-control handle counter reactor and incremented through a
	/// typed command whose reply carries the value before incrementing.
	pub async fn GetNextSourceControlManagementProviderHandle(&self) -> u32 {
		self.SCMHandleCounter.NextHandle().await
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
