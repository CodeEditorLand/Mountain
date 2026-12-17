//! # Mountain::ApplicationState::State::FeatureState::Terminals
//!
//! ## What this is
//!
//! Terminal instance state tracking instances by terminal ID with process
//! metadata and I/O state; it declares `TerminalState` and holds no definition
//! of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `TerminalState` owns
//!   instances.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Terminal state container.
pub mod TerminalState;
