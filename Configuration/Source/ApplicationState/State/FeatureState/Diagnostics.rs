//! # Mountain::ApplicationState::State::FeatureState::Diagnostics
//!
//! ## What this is
//!
//! Diagnostics state tracking markers keyed by owner and resource URI; it
//! declares `DiagnosticsState` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DiagnosticsState` owns
//!   markers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Diagnostics state container.
pub mod DiagnosticsState;
