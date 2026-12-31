//! # LibraryMountain::IPC::CommandRuntime::Runtime: lazy proactor runtime and dispatch
//!
//! ## Contract
//!
//! - `Handle::Fn()` lazily spawns one `Proactor` on the current Tokio runtime
//!   with a bounded mailbox of `Capacity::Const` (256) and returns the
//!   process-wide `ProactorHandle`.
//! - `Execute::Fn(command, context)` routes a typed command to the private
//!   slice function `Execute::File` (12 file commands) or `Execute::Domain`
//!   (158 domain commands) through `Command::Trait::Execute`; the per-command
//!   arms stay split only by slice inside this one owner.
//! - `Dispatch::Fn(command, context)` spawns execution, sends the completion
//!   into the proactor mailbox and awaits the oneshot reply the proactor
//!   fulfils.
//! - `Detached` holds the file slice's context-free filesystem operations.
//!
//! ## Limits
//!
//! - The handle is a process-wide `OnceLock`; it lives for the process
//!   lifetime.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capacity;

pub mod Detached;

pub mod Dispatch;

pub mod Execute;

pub mod Handle;
