//! # LibraryMountain::IPC::ReactorCommands::Runtime: lazy proactor runtime and dispatch
//!
//! ## Contract
//!
//! - `Handle::Fn()` lazily spawns one `FileProactor` on the current Tokio
//!   runtime with a bounded mailbox of `Capacity::Const` (256) and returns the
//!   process-wide `ProactorHandle`.
//! - `Execute::Fn(command, context)` calls the existing native handler for the
//!   command (readFile, stat, readdir, exists, realpath, writeFile, delete,
//!   rename, move, mkdir, copy, cloneFile), or the matching `Detached`
//!   filesystem operation for the mutating commands when `context` carries no
//!   runtime.
//! - `Dispatch::Fn(command, context)` spawns execution, sends the completion
//!   into the proactor mailbox and awaits the oneshot reply the proactor
//!   fulfils.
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
