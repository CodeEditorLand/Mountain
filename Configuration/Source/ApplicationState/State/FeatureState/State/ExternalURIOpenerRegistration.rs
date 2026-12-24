//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration: ExternalURIOpenerRegistration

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
