//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Managed: managed FS atoms
//!
//! ## Contract
//!
//! - `FileCopy`, `FileDelete`, `FileExists`, `FileMkdir`, `FileMove`,
//!   `FileRead`, `FileReadBinary`, `FileReaddir`, `FileStat`, `FileWrite` and
//!   `FileWriteBinary`: legacy `file:*` handlers routed through the run time's
//!   `FileSystem::Reader`/`FileSystem::Writer` trait objects.
//! - Only `FileReadBinary` and `FileWriteBinary` remain: they are the two
//!   managed handlers routed by `DispatchMatch`; the other nine legacy
//!   `Managed` modules are deleted because every `file:*` wire is served by the
//!   `Native`/descriptor handlers.
//! - `MUST NOT` re-export children: call sites qualify `Managed::<Atom>`
//!   (mechanism: no `pub use`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its handler.
//! - Only `FileReadBinary` and `FileWriteBinary` are routed by `DispatchMatch`
//!   today; no unrouted managed handler remains.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Write;

pub mod Read;
