//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed::Write: Write handlers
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

pub mod FileCopy;

pub mod FileDelete;

pub mod FileMkdir;

pub mod FileMove;

pub mod FileWrite;

pub mod FileWriteBinary;
