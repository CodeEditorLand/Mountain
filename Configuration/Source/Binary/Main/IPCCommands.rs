//! # LibraryMountain::Binary::Main::IPCCommands: IPC command index shim
//!
//! ## Contract
//!
//! - Declares no children and holds no definitions.
//! - `MUST NOT` own command handlers: every IPC command lives in its own module
//!   under `Binary/IPC/`.
//!
//! ## Limits
//!
//! - Nothing at this level: organizational shim; `Binary::IPC` owns the command
//!   surface.
