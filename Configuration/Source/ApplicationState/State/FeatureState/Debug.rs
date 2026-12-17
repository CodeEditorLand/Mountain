//! # Mountain::ApplicationState::State::FeatureState::Debug
//!
//! ## What this is
//!
//! Debug state tracking provider registrations and session state for the
//! integrated debugger; it declares `DebugState` and holds no definition of its
//! own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DebugState` owns
//!   sessions.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Debug state container.
pub mod DebugState;
