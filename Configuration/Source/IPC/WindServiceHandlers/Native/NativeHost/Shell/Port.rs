//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Port: port probe handlers
//!
//! ## Contract
//!
//! - `MUST` declare the port probe handlers: `FindFreePort` and `IsPortFree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod FindFreePort;

pub mod IsPortFree;
