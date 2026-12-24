//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native: native FS atoms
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

pub mod Descriptor;

pub mod File;
