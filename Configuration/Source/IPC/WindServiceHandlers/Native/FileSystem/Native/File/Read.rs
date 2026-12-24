//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::Read: read-only file handlers
//!
//! Router for the read-only file handlers; each child owns one handler.

#[path = "FileExistsNative.rs"]
pub mod FileExistsNative;

#[path = "FileReaddirNative.rs"]
pub mod FileReaddirNative;

#[path = "FileReadNative.rs"]
pub mod FileReadNative;

#[path = "FileRealpath.rs"]
pub mod FileRealpath;

#[path = "FileStatNative.rs"]
pub mod FileStatNative;

#[path = "FileUnwatch.rs"]
pub mod FileUnwatch;
