//! # Mountain::ApplicationState::State::FeatureState: feature state slices
//!
//! ## What this is
//!
//! Feature-specific state management, each child owning a slice accessed via
//! `Arc<Mutex<...>>` with short-held locks: `Debug`, `Decorations`,
//! `Diagnostics`, `Documents`, `Keybindings`, `LifecyclePhase`, `Markers`,
//! `NavigationHistory`, `OutputChannels`, `State` (aggregate container),
//! `Tasks`, `Terminals`, `TreeViews`, `Webviews` and `WorkingCopy`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   state.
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

/// Keybinding state.
pub mod Keybindings;

/// Lifecycle phase tracking.
pub mod LifecyclePhase;

/// General marker state.
pub mod Markers;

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
