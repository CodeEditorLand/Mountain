//! # LibraryMountain::ApplicationState::Internal::Persistence: memento storage modules
//!
//! ## Contract
//!
//! - `MUST` declare `MementoLoader` (loading with recovery) and `MementoSaver`
//!   (saving to disk).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own file I/O.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Memento loading with recovery and initial-load logic.
pub mod MementoLoader;

/// Memento saving to disk.
pub mod MementoSaver;
