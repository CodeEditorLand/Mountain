//! # Mountain::ApplicationState::State::FeatureState::Markers
//!
//! ## What this is
//!
//! Marker state tracking custom document state, status bar items and SCM
//! provider marker state; it declares `MarkerState` and holds no definition of
//! its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `MarkerState` owns
//!   markers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Marker state container.
pub mod MarkerState;
