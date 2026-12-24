//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(Arguments) -> Result<Value, String>`: opens
//!   `Arguments[0]` and returns a numeric fd from the process-global `FDTable`.
//! - `MUST` allocate monotonically increasing fds starting at 1 (mechanism:
//!   `State::NextFD` `AtomicU32`).
//! - `MUST` open with `write` + `create` when `Arguments[1].create` is true,
//!   honouring `truncate` only in that branch (mechanism: `OpenOptions`).
//! - Refuses a missing resource or open failures with formatted `Err(String)`
//!   (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - `create: false` opens read-only and ignores `truncate`.
//! - Fds are never reused and the table is not capped or reaped except by
//!   `file:close`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod State;

pub mod Query;

pub mod Dispatch;
