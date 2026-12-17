//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader: memento loading
//!
//! ## What this is
//!
//! Loads `ApplicationState` memento JSON from disk during boot in two flavours:
//! best-effort (`LoadInitialMementoFromDisk`, returns empty on failure, backs
//! up corrupted files, creates the parent directory on read errors) and
//! result-typed (`LoadMementoWithRecovery`, surfaces FS/parse failures); the
//! internal helpers `AttemptMementoRecovery` (`.backup` sibling) and
//! `CreateCorruptedBackup` (timestamped `.json.corrupted.<ts>` sibling)
//! preserve bad payloads. Zero callers as of 2026-05-02; pending wire-up from
//! `Environment::StorageProvider` boot path.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   loader.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Attemptmementorecovery module.
pub mod AttemptMementoRecovery;

/// Createcorruptedbackup module.
pub mod CreateCorruptedBackup;

/// Loadinitialmementofromdisk module.
pub mod LoadInitialMementoFromDisk;

/// Loadmementowithrecovery module.
pub mod LoadMementoWithRecovery;
