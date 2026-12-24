//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Cocoon: Cocoon bridge atoms
//!
//! ## Contract
//!
//! - `MUST` expose renderer -> Cocoon gRPC forwarding through the three child
//!   atoms: `Request` (two-way RPC), `Notify` (fire-and-forget) and
//!   `ExtensionHostMessage` (binary extension-host protocol relay).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own forwarding.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod ExtensionHostMessage;

pub mod Notify;

pub mod Request;
