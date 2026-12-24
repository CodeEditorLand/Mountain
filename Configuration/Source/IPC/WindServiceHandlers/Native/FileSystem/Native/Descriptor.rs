//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor: Descriptor handlers
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one handler.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FileCloseFd;

pub mod FileOpenFd;

pub mod FileReadFd;

/// Overwrite-aware rename handler (`file:renameFileAtomic`).
pub mod FileRenameAtomic;

pub mod FileWriteFd;
