//! # LibraryMountain::RPC::Legacy: legacy typed RPC placeholders
//!
//! ## Contract
//!
//! - Declares the three legacy placeholder services: `Debug`
//!   (`debug-protocol`), `Processes` (`child-processes`) and `SCM`
//!   (`scm-support`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one placeholder
//!   handle.

/// Debug-Adapter-Protocol handle (gated behind `debug-protocol`).
pub mod Debug;

/// Child-process handle (gated behind `child-processes`).
pub mod Processes;

/// Source-control-management handle (gated behind `scm-support`).
pub mod SCM;
