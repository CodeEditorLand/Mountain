//! # Mountain::ApplicationState::State::ConfigurationState
//!
//! ## What this is
//!
//! Configuration and global-memento storage state; the single child owns the
//! struct, spelled `ConfigurationState::ConfigurationState::State`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns storage.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration state container.
pub mod ConfigurationState;
