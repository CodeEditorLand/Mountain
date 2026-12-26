//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration: ExternalURIOpenerRegistration

/// Registration entry for a `vscode.window.registerExternalUriOpener` call.
#[derive(Clone, Debug)]
pub struct Struct {

	/// URI scheme this opener handles (e.g. `"http"`, `"https"`).
	pub Scheme:String,

	/// Extension identifier that registered the opener.
	pub ExtensionID:String,

	/// Opener identifier supplied by the extension.
	pub OpenerID:String,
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
		Surface::{
			OutputChannels::Struct as OutputChannelState,
			Terminals::TerminalState::Struct as TerminalState,
			TreeViews::Struct as TreeViewState,
			Webviews::WebviewState::Struct as WebviewState,
		},
	},
	dev_log,
};
