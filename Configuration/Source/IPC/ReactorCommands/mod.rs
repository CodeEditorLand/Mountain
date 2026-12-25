//! # LibraryMountain::IPC::ReactorCommands: typed file-command descriptors and completion proactor
//!
//! ## Contract
//!
//! - Opt-in slice behind the `ReactorCommands` feature: runtime descriptors for
//!   `file:readFile`, `file:stat` and `file:readdir`, a typed `Command`,
//!   descriptor-driven `Decode`, and a completion-driven `FileProactor`.
//! - `Dispatch::Try::Fn(wire, arguments) -> Option<Result<Value, String>>`: a
//!   supported wire decodes and dispatches through `Runtime::Dispatch::Fn`; an
//!   unsupported wire returns `None` so the caller keeps the existing Echo
//!   dispatcher; a decode/validation error returns `Some(Err(error))` without
//!   dispatching.
//! - `MUST` execute the existing `FileReadNative`, `FileStatNative` and
//!   `FileReaddirNative` handlers so result shapes and error strings stay
//!   identical to the default path.
//! - `MUST` decode positional argument 0 once through `PathExtraction::Fn::Fn`;
//!   handlers receive a reconstructed one-element `Value::String(path)`
//!   argument.
//! - `MUST` initialize the bounded proactor lazily on the current Tokio runtime
//!   on first dispatch and keep its mailbox bounded
//!   (`Runtime::Capacity::Const`, 256).
//!
//! ## Limits
//!
//! - Only the three read-only file commands are covered; every other wire is
//!   `Ok(None)` from `Decode` and stays on the existing dispatcher.
//! - `CancelPolicy::None`: these one-shot reads are not registered with
//!   `IPC::Cancellation` on the opt-in fast path.
//! - `FileProactor::Event::Enum` has no observers yet; the runner's sink is a
//!   no-op and completions fulfil their oneshot replies.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command;

pub mod Decode;

pub mod Descriptor;

pub mod Dispatch;

pub mod FileProactor;

pub mod Runtime;

#[cfg(all(test, feature = "ReactorCommands"))]
mod Test;
