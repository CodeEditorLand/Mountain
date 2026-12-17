//! # Mountain::RPC::CocoonService::FileSystem: file-system handlers
//!
//! ## What this is
//!
//! File-system-domain handlers for `CocoonService`: `CopyFile`,
//! `CreateDirectory`, `DeleteFile`, `FindFiles`, `FindTextInFiles`, `ReadFile`,
//! `Readdir`, `RenameFile`, `Stat`, `WatchFile` and `WriteFile` covering
//! read/write/stat, directory ops, watch, glob/text search and
//! delete/rename/copy/create-directory.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   operation.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CopyFile handler: copies a file from source to destination.
pub mod CopyFile;

/// CreateDirectory handler: creates a new directory.
pub mod CreateDirectory;

/// DeleteFile handler: deletes a file.
pub mod DeleteFile;

/// FindFiles handler: searches for files matching a glob pattern.
pub mod FindFiles;

/// FindTextInFiles handler: searches for text content across files.
pub mod FindTextInFiles;

/// ReadFile handler: reads the contents of a file.
pub mod ReadFile;

/// Readdir handler: lists entries in a directory.
pub mod Readdir;

/// RenameFile handler: renames a file or directory.
pub mod RenameFile;

/// Stat handler: retrieves file metadata.
pub mod Stat;

/// WatchFile handler: watches a file for changes.
pub mod WatchFile;

/// WriteFile handler: writes data to a file.
pub mod WriteFile;
