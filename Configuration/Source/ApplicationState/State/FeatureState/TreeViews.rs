//! # Mountain::ApplicationState::State::FeatureState::TreeViews
//!
//! ## What this is
//!
//! Tree view panel state tracking active providers keyed by view ID with
//! metadata and visibility; it declares `TreeViewState` and holds no definition
//! of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `TreeViewState` owns
//!   views.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Tree view state container.
pub mod TreeViewState;
