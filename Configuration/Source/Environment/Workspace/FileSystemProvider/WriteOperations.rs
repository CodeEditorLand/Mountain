//! # LibraryMountain::Environment::Workspace::FileSystemProvider::WriteOperations: write ops
//!
//! ## Contract
//!
//! - `WriteFileImpl(<Environment>, <Path>, <Content>, <Create>, <Overwrite>) ->
//!   Result<(), Error_Common::Enum>`: validates size (1 GB cap), enforces
//!   create/overwrite semantics, creates missing parent directories and writes
//!   bytes through a sibling temporary file renamed over the target.
//! - `CreateDirectoryImpl`, `DeleteImpl` (recursive or not; `use_trash` moves
//!   the path to the OS trash via `NativeHost::MoveItemToTrash`, falling back
//!   to direct deletion when the trash command is unavailable), `RenameImpl`,
//!   `CopyImpl` (iterative directory copy, self-copy refused) and
//!   `CreateFileImpl` perform their named operations.
//! - `CreateFileImpl` forwards a path whose text carries a non-`file` URI
//!   scheme to the extension-host provider through `Bridge::WriteFile` with
//!   `{create: true, overwrite: false}` (mechanism: `Registry::SchemeOf`); the
//!   Reader/Writer trait impls perform the same check for the other operations
//!   before calling the local implementations.
//! - `MUST` run `Utility::PathSecurity::Fn` on every path before disk access.
//! - Refuses disallowed paths (mechanism: `Result` from path security), content
//!   over 1 GB and a file parent for a directory (mechanism: `Result` returning
//!   `InvalidArgument`), an existing target without `overwrite` (mechanism:
//!   `Result` returning `FileSystemFileExists`) and a missing source
//!   (mechanism: `Result` returning `FileSystemNotFound`); deleting a missing
//!   path returns `Ok(())`.
//!
//! ## Limits
//!
//! - `DeleteImpl` moves to the OS trash only when `use_trash` is true and the
//!   host trash command succeeds (macOS Finder, Linux `gio trash`/`trash`,
//!   Windows PowerShell shell namespace); otherwise it deletes directly and
//!   logs the fallback. The trash path does not distinguish recursive from
//!   non-recursive deletes.
//! - `WriteFileImpl` stages in a sibling `.<name>.tmp-<pid>-<n>` file and
//!   renames it over the target, so a failed write leaves the previous target
//!   intact. The temporary file is removed on a failed write or rename; a crash
//!   between write and rename can still leave it behind.
//! - `CopyImpl` dereferences symlinks during directory copies.
//! - These functions only serve local disk paths: a non-`file` URI scheme is
//!   intercepted by the `Writer` trait impl (or `CreateFileImpl`) in the parent
//!   module and forwarded through the bridge, so `PathSecurity` is not applied
//!   to provider paths.
//!
//! Cohesive mechanism: the write operations share path security and the
//! filesystem writer surface; CopyDirectoryRecursive is used only by CopyImpl.

/// WriteFileImpl.
pub mod WriteFileImpl;

/// CreateDirectoryImpl.
pub mod CreateDirectoryImpl;

/// DeleteImpl.
pub mod DeleteImpl;

/// RenameImpl.
pub mod RenameImpl;

/// CopyImpl.
pub mod CopyImpl;

/// CopyDirectoryRecursive.
pub mod CopyDirectoryRecursive;

/// CreateFileImpl.
pub mod CreateFileImpl;

use std::{
	path::PathBuf,
	sync::atomic::{AtomicU64, Ordering},
};

use Common::{Error::Common as Error_Common, FileSystem::DTO::Type};

use serde_json::Value;

use tokio::fs;

use super::super::super::{MountainEnvironment::MountainEnvironment, Utility};

use crate::dev_log;
