//! Memento loading and saving for state persistence and crash recovery.
//! Writes and reads JSON state files to disk with proper error handling.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Memento loading with recovery and initial-load logic.
pub mod MementoLoader;

/// Memento saving to disk.
pub mod MementoSaver;
