//! # Mountain::IPC::WindServiceHandlers::Cocoon: Cocoon bridge atoms
//!
//! ## What this is
//!
//! Renderer→Cocoon gRPC forwarding: `Request` (two-way RPC), `Notify`
//! (fire-and-forget) and `ExtensionHostMessage` (binary extension-host
//! protocol relay); it declares all three children and holds no definition of
//! its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   forwarding.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ExtensionHostMessage;

pub mod Notify;

pub mod Request;
