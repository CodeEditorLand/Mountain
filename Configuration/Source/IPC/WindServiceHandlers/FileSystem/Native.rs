//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native: native FS atoms
//!
//! ## What this is
//!
//! URI-aware, direct `tokio::fs` atoms that Wind/Sky's `file:*` channels route
//! to: `FileCloneNative`, `FileCloseFd`, `FileOpenFd`, `FileDeleteNative`,
//! `FileExistsNative`, `FileMkdirNative`, `FileReaddirNative`, `FileReadFd`,
//! `FileReadNative`, `FileRealpath`, `FileRenameNative`, `FileStatNative`,
//! `FileUnwatch`, `FileWatch`, `FileWriteFd` and `FileWriteNative`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   operation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

/// Overwrite-aware atomic rename (`file:renameFileAtomic`).
pub mod FileRenameAtomic;

pub mod FileStatNative;

pub mod FileUnwatch;

pub mod FileWatch;

pub mod FileWriteFd;

pub mod FileWriteNative;
