//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileWatch: `Fn::Fn(RunTime, Arguments) -> Result<Value, String>`: registers a watcher
//!
//! ## Contract
//!
//! - `Fn::Fn(RunTime, Arguments) -> Result<Value, String>`: registers a watcher
//!   for `Arguments[0]` with `Arguments[1].recursive` (default `false`) and
//!   `Arguments[1].excludes` (string globs joined by `|`), returning the
//!   numeric handle as a JSON string.
//! - `MUST` also accept VS Code's `DiskFileSystemProviderClient` shape
//!   `[sessionId, requestId, resource, options]`: when four arguments are
//!   present with string `sessionId` and `requestId`, the watcher uses
//!   `resource`/`options` (a string or URI object) and returns the
//!   session-scoped handle `<sessionId>:<requestId>` so `sky://vfs/fileChange`
//!   payloads can be filtered per renderer session.
//! - `MUST` allocate non-session handles monotonically from 1 (mechanism:
//!   `WatchHandleSequence::Const` `AtomicU64`).
//! - Refuses a missing resource (`"file:watch: missing resource"`) and
//!   registration failures as `"file:watch: <error>"` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - An empty or non-array `excludes` becomes `None`.
//! - Handle uniqueness is per process only; the environment owns watcher
//!   lifetime. The session-scoped handle shape relies on `requestId` being
//!   unique per session (VS Code generates a UUID per watch request).
//!
//! Implementation detail: `WatchHandleSequence::Const` is used only by
//! `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "FileWatch/WatchHandleSequence.rs"]
pub mod WatchHandleSequence;

#[path = "FileWatch/Fn.rs"]
pub mod Fn;
