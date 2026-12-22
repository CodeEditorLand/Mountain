//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native: native FS atoms
//!
//! ## Contract
//!
//! - URI-aware, direct `tokio::fs` atoms behind Wind/Sky's `file:*` channels:
//!   `FileCloneNative`, `FileCloseFd`, `FileOpenFd`, `FileDeleteNative`,
//!   `FileExistsNative`, `FileMkdirNative`, `FileReaddirNative`, `FileReadFd`,
//!   `FileReadNative`, `FileRealpath`, `FileRenameAtomic`, `FileRenameNative`,
//!   `FileStatNative`, `FileUnwatch`, `FileWatch`, `FileWriteFd` and
//!   `FileWriteNative`.
//! - `MUST NOT` re-export children: call sites qualify `Native::<Atom>`
//!   (mechanism: no `pub use`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its operation.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod FileCloneNative;

pub mod FileCloseFd;

pub mod FileOpenFd;

pub mod FileDeleteNative;

pub mod FileExistsNative;

pub mod FileMkdirNative;

pub mod FileReaddirNative;

pub mod FileReadFd;

pub mod FileReadNative;

pub mod FileRealpath;

pub mod FileRenameNative;

/// Overwrite-aware rename handler (`file:renameFileAtomic`).
pub mod FileRenameAtomic;

pub mod FileStatNative;

pub mod FileUnwatch;

pub mod FileWatch;

pub mod FileWriteFd;

pub mod FileWriteNative;
