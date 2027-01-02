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
//!   `CopyImpl` (self-copy refused; directory copy delegated to the shared
//!   local port) and `CreateFileImpl` perform their named operations.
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
//! - `WriteFileImpl` delegates the replacement to
//!   `Hosted::File::Port::Local::Atomic_Replace`, which uses the shared
//!   `Hosted::File::Writes::WriteAtomicBytes` sibling-temporary-and-rename writer.
//! - `CopyImpl` dereferences symlinks during directory copies through the
//!   shared local port.
//! - These functions only serve local disk paths: a non-`file` URI scheme is
//!   intercepted by the `Writer` trait impl (or `CreateFileImpl`) in the parent
//!   module and forwarded through the bridge, so `PathSecurity` is not applied
//!   to provider paths.
//!
//! Cohesive mechanism: the write operations share path security and the
//! typed `Hosted::File::Port` local adapter; the per-Element recursive copy
//! wrapper is deleted because no consumer remained after `CopyImpl` moved to
//! the port.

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
