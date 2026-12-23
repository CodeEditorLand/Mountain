//! # LibraryMountain::RPC::CocoonService::FileSystem: file-system handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - Declares the eleven file-system `CocoonService` handler modules:
//!   `CopyFile`, `CreateDirectory`, `DeleteFile`, `FindFiles`,
//!   `FindTextInFiles`, `ReadFile`, `Readdir`, `RenameFile`, `Stat`,
//!   `WatchFile` and `WriteFile`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each operation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Copies a file to a target URI, creating missing parents.
pub mod CopyFile;

/// Creates a directory and its missing parents.
pub mod CreateDirectory;

/// Deletes a file or directory recursively.
pub mod DeleteFile;

/// Searches workspace roots for files matching a glob pattern.
pub mod FindFiles;

/// Searches workspace text through the search provider.
pub mod FindTextInFiles;

/// Reads a file's bytes with a `utf-8` tag.
pub mod ReadFile;

/// Lists a directory's UTF-8 entry names.
pub mod Readdir;

/// Renames a file or directory, creating missing target parents.
pub mod RenameFile;

/// Reports path metadata (`is_file`, `is_directory`, `size`, `mtime`).
pub mod Stat;

/// Registers a recursive watcher for a URI path.
pub mod WatchFile;

/// Writes bytes to a file, creating missing parents.
pub mod WriteFile;
