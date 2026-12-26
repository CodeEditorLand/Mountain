//! # LibraryMountain::IPC::ReactorDomainCommands::Runtime: lazy proactor runtime and dispatch
//!
//! ## Contract
//!
//! - `Handle::Fn()` lazily spawns one `DomainProactor` on the current Tokio
//!   runtime with a bounded mailbox of `Capacity::Const` (256) and returns the
//!   process-wide `ProactorHandle`.
//! - `Execute::Fn(command, context)` acknowledges, clears the find-files cache,
//!   reads the process environment or reads `RecentlyOpened.json` according to
//!   the decoded command; `environment:get` calls the existing
//!   `Configuration::EnvironmentGet::Fn` handler when `context` carries a
//!   runtime, the storage event wires emit `sky://storage/changed` when
//!   `context` carries an application handle, and every runtime-dependent
//!   configuration, storage, workspace, search, `localPty` and `terminal`
//!   command calls its existing handler or router with the carried runtime (and
//!   handle where the router signature needs one); the runtime-free
//!   `process:*`, `window:*` and detached `localPty:*` rows replicate the
//!   inline arms or call the runtime-free `LocalPTY*` handlers.
//! - `Dispatch::Fn(command, context)` spawns execution, sends the completion
//!   into the proactor mailbox and awaits the oneshot reply the proactor
//!   fulfils.
//!
//! ## Limits
//!
//! - The handle is a process-wide `OnceLock`; it lives for the process
//!   lifetime.
//! - The proactor holds no state; ordering comes from the bounded FIFO
//!   completion mailbox and the batched runner.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Capacity;

pub mod Dispatch;

pub mod Execute;

pub mod Handle;
