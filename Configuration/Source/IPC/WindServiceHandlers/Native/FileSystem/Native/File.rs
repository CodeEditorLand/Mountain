//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File: File handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! ## Categories
//!
//! - `Read` groups read-only file handlers: `FileExistsNative`,
//!   `FileReaddirNative`, `FileReadNative`, `FileRealpath`, `FileStatNative`
//!   and `FileUnwatch`.
//! - `Write` groups state-changing and watch handlers: `FileCloneNative`,
//!   `FileDeleteNative`, `FileMkdirNative`, `FileRenameNative`, `FileWatch` and
//!   `FileWriteNative`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`File::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Read;

pub mod Write;

pub use Read::*;

pub use Write::*;
