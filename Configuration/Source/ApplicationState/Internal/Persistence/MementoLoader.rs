//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoLoader: memento loading modules
//!
//! ## Contract
//!
//! - `MUST` declare the loader modules: `LoadInitialMementoFromDisk`
//!   (best-effort boot load), `LoadMementoWithRecovery` (result-typed load),
//!   `AttemptMementoRecovery` (`.json.backup` sibling) and
//!   `CreateCorruptedBackup` (timestamped `.json.corrupted.YYYYMMDD_HHMMSS`
//!   sibling).
//! - Under `ReactorMementos` the loaders keep returning plain maps; boot
//!   hydration seeds the global memento handle's initial snapshot with the
//!   loaded map before its actor starts (or a caller installs it through the
//!   typed `ReplaceAll` command when the actor is already running).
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
