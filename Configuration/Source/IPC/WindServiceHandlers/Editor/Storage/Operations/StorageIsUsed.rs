//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Storage::Operations::StorageIsUsed: storage:isUsed
//!
//! ## Contract
//!
//! - `Fn::Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire
//!   method `storage:isUsed`; answers `true` when the path in argument 0's
//!   `payload` field (or argument 0 itself when it is a string) is the
//!   directory holding the active global or workspace memento file, or lies
//!   inside it, and `false` otherwise.
//! - `MUST` compare normalized paths (lowercased and `/`-separated on Windows)
//!   so VS Code's URI identity rules match the filesystem comparison.
//! - `MUST` answer `false` for a missing or empty path, and never return `Err`
//!   (mechanism: `unwrap_or` and constant `Ok`).
//!
//! ## Limits
//!
//! - Only the directories of the two active memento files count as storage;
//!   other files under the user-data tree are not inspected.
//! - Does not open the storage file or check that it is non-empty; the
//!   configured storage directory path is the criterion, matching VS Code's
//!   `storageMainService.isUsed` path-identity check.
//!
//! Implementation detail: `Normalize::Fn` and `Contains::Fn` are private
//! helpers used only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "StorageIsUsed/Normalize.rs"]
pub mod Normalize;

#[path = "StorageIsUsed/Contains.rs"]
pub mod Contains;

#[path = "StorageIsUsed/Fn.rs"]
pub mod Fn;

#[cfg(test)]
#[path = "StorageIsUsed/Test.rs"]
mod Test;
