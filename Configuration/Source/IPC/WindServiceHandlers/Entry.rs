//! # LibraryMountain::IPC::WindServiceHandlers::Entry: public IPC entry wrappers
//!
//! ## Contract
//!
//! - `MUST` declare `MountainIPCInvoke`, `MountainIPCInvokeCorrelated` and
//!   `RegisterWindIPCHandlers`, the forwarding entry points that delegate to
//!   `DispatchMatch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the wrappers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod MountainIPCInvoke;

pub mod MountainIPCInvokeCorrelated;

pub mod RegisterWindIPCHandlers;
