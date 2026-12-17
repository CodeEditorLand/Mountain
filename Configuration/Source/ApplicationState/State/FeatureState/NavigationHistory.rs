//! # Mountain::ApplicationState::State::FeatureState::NavigationHistory
//!
//! ## What this is
//!
//! Navigation history state tracking the user's movement through the editor
//! for back/forward gestures; it declares `NavigationHistoryState` and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns history.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Navigation history state container.
pub mod NavigationHistoryState;
