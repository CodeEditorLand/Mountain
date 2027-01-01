//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::StarterCreate: `extensionHostStarter:createExtensionHost` handler
//!
//! ## Contract
//!
//! - `Fn::Fn(_Arguments) -> Result<Value, String>`: allocates the next
//!   extension-host id from a process-wide counter and answers `{ "id": "<id>"
//!   }` as a string.
//! - `MUST` return a fresh monotonically increasing id on every call.
//!
//! ## Limits
//!
//! - Does not spawn an extension host; spawning happens in `InitializeCocoon`
//!   (startup, or `extensionHostStarter:start` when no Cocoon PID exists).
//! - Never returns `Err` and ignores `_Arguments`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "StarterCreate/NextHostID.rs"]
pub mod NextHostID;

#[path = "StarterCreate/Fn.rs"]
pub mod Fn;
