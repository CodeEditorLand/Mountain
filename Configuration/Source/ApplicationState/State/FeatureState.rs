//! # LibraryMountain::ApplicationState::State::FeatureState: feature state slices
//!
//! ## Contract
//!
//! - `MUST` declare `Debug`, `Decorations`, `Diagnostics`, `Documents`,
//!   `ExtensionMetadata`, `Keybindings`, `LifecyclePhase`, `Markers`,
//!   `NavigationHistory`, `OutputChannels`, `State`, `Tasks`, `Terminals`,
//!   `TreeViews`, `Webviews` and `WorkingCopy`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each feature
//!   slice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Debug session state.
pub mod Debug;

/// Text editor decoration state.
pub mod Decorations;

/// Diagnostic markers state.
pub mod Diagnostics;

/// Document state.
pub mod Documents;

/// Process-local extension metadata overrides (`pinned`, `preRelease`, ...).
pub mod ExtensionMetadata;

/// Keybinding state.
pub mod Keybindings;

/// Lifecycle phase tracking.
pub mod LifecyclePhase;

/// General marker state.
pub mod Markers;

/// MainThread feature registries: testing, notebooks, chat, language models,
/// editors and service providers.
pub mod MainThreadFeatures;

/// Navigation history state.
pub mod NavigationHistory;

/// Output channel state.
pub mod OutputChannels;

/// Aggregate state container for FeatureState sub-states.
pub mod State;

/// Terminal instance state.
pub mod Terminals;

/// Task execution state.
pub mod Tasks;

/// Tree view panel state.
pub mod TreeViews;

/// Webview panel state.
pub mod Webviews;

/// Working copy (unsaved/backup) state.
pub mod WorkingCopy;
