//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon: Cocoon bridge atoms
//!
//! ## Contract
//!
//! - `MUST` expose renderer -> Cocoon gRPC forwarding through the three child
//!   atoms: `Request` (two-way RPC), `Notify` (fire-and-forget) and
//!   `ExtensionHostMessage` (binary extension-host protocol relay).
//! - `NativeExtensionHostRPC` is the process-wide ownership signal set by
//!   `ExtensionHostMessage` when the renderer relays a native extension-host
//!   RPC frame; readers use it to yield stock-renderer-owned flows to the stock
//!   `MainThread*` implementations.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own forwarding.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod ExtensionHostMessage;

pub mod NativeExtensionHostRPC;

pub mod Notify;

pub mod Request;
