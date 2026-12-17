//! # Mountain::ApplicationState::Internal::Persistence: memento storage
//!
//! ## What this is
//!
//! Memento loading and saving for state persistence and crash recovery: JSON
//! state files written and read with error handling; it declares
//! `MementoLoader` and `MementoSaver` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own file
//!   I/O.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Memento loading with recovery and initial-load logic.
pub mod MementoLoader;

/// Memento saving to disk.
pub mod MementoSaver;
