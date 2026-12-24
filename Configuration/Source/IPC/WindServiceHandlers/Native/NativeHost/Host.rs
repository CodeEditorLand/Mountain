//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host: host handler index
//!
//! ## Contract
//!
//! - `MUST` declare the host information handlers (`Info`) and the host process
//!   handlers (`Process`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Host probes and environment information.
pub mod Info;

/// Host process lifecycle and remaining atoms.
pub mod Process;
