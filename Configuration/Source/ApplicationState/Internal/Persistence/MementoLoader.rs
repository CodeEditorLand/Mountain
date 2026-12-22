//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoLoader: memento loading modules
//!
//! ## Contract
//!
//! - `MUST` declare the loader modules: `LoadInitialMementoFromDisk`
//!   (best-effort boot load), `LoadMementoWithRecovery` (result-typed load),
//!   `AttemptMementoRecovery` (`.json.backup` sibling) and
//!   `CreateCorruptedBackup` (timestamped `.json.corrupted.YYYYMMDD_HHMMSS`
//!   sibling).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own each loader
//!   and backup step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Writes the corrupted payload to a `.json.backup` sibling, logging write
/// failures.
pub mod AttemptMementoRecovery;

/// Writes failed-to-parse content to a timestamped corruption backup, logging
/// write failures.
pub mod CreateCorruptedBackup;

/// Loads the initial memento on a best-effort basis, returning an empty map on
/// failure.
pub mod LoadInitialMementoFromDisk;

/// Loads a memento with recovery, returning errors for read and parse
/// failures.
pub mod LoadMementoWithRecovery;
