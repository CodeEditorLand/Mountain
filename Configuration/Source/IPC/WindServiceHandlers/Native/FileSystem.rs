//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem: FS handler tiers
//!
//! ## Contract
//!
//! - `Managed`: legacy handlers routed through the run time's
//!   `FileSystem::Reader`/`FileSystem::Writer` trait objects; only
//!   `FileReadBinary` and `FileWriteBinary` are dispatched today.
//!   The other nine legacy modules are deleted: every `file:*` wire is routed
//!   to the `Native`/descriptor handlers below, so no parallel managed
//!   implementation remains.
//! - `Native`: URI-aware direct `tokio::fs` handlers behind Wind/Sky's `file:*`
//!   channels.
//! - `MUST NOT` re-export child handlers: call sites qualify `Managed::<Atom>`
//!   or `Native::<Atom>` (mechanism: no `pub use`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Managed` and `Native` own every
//!   handler and its guarantees.
//!
//! Schema index: this file declares `Managed` and `Native` and holds no
//! definition of its own.

pub mod Managed;

pub mod Native;
