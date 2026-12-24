//! # LibraryMountain::ApplicationState::State::FeatureState: feature state slices
//!
//! ## Contract
//!
//! - `MUST` declare `Editor`, `Diagnostics`, `Runtime`, `Surface`,
//!   `ExtensionMetadata` and `State`, which group the feature-state slices:
//!   `Debug`, `Decorations`, `Diagnostics`, `Documents`, `ExtensionMetadata`,
//!   `Keybindings`, `LifecyclePhase`, `Markers`, `MainThreadFeatures`,
//!   `NavigationHistory`, `OutputChannels`, `State`, `Tasks`, `Terminals`,
//!   `TreeViews`, `Webviews` and `WorkingCopy`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers own each
//!   feature family.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Editor document, keybinding, decoration, history and working-copy state.
pub mod Editor;

/// Diagnostic and marker state.
pub mod Diagnostics;

/// Debug, lifecycle, task and main-thread feature state.
pub mod Runtime;

/// Output channel, terminal, tree-view and webview state.
pub mod Surface;

/// Process-local extension metadata overrides (`pinned`, `preRelease`, ...).
pub mod ExtensionMetadata;

/// Aggregate state container for FeatureState sub-states.
pub mod State;
