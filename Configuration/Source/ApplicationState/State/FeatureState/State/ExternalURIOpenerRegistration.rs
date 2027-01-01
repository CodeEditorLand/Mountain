//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration: ExternalURIOpenerRegistration

/// Registration entry for a `vscode.window.registerExternalUriOpener` call.
#[derive(Clone, Debug)]
pub struct StateExternalURIOpenerRegistration {
	/// URI scheme this opener handles (e.g. `"http"`, `"https"`).
	pub Scheme: String,

	/// Extension identifier that registered the opener.
	pub ExtensionID: String,

	/// Opener identifier supplied by the extension.
	pub OpenerID: String,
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
		Surface::{
			OutputChannels::SurfaceOutputChannels as OutputChannelState,
			Terminals::TerminalState::TerminalsTerminalState as TerminalState,
			TreeViews::SurfaceTreeViews as TreeViewState,
			Webviews::WebviewState::WebviewsWebviewState as WebviewState,
		},
	},
	dev_log,
};
