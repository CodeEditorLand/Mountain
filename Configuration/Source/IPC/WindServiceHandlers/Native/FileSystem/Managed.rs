//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed: managed FS atoms
//!
//! ## Contract
//!
//! - `FileCopy`, `FileDelete`, `FileExists`, `FileMkdir`, `FileMove`,
//!   `FileRead`, `FileReadBinary`, `FileReaddir`, `FileStat`, `FileWrite` and
//!   `FileWriteBinary`: legacy `file:*` handlers routed through the run time's
//!   `FileSystem::Reader`/`FileSystem::Writer` trait objects.
//! - `MUST NOT` re-export children: call sites qualify `Managed::<Atom>`
//!   (mechanism: no `pub use`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//! - Only `FileReadBinary` and `FileWriteBinary` are routed by `DispatchMatch`
//!   today; the other nine modules are imported but unused.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Write;

pub mod Read;
