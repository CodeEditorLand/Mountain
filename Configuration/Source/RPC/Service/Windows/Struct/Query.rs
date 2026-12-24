//! # LibraryMountain::RPC::Service::Windows::Struct::Query: window registry queries
//!
//! ## Contract
//!
//! - Declares the three window-registry query modules: `List`, `Focused` and
//!   `Count`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each query.

/// Lists registered windows.
pub mod List;

/// Returns the first focused window.
pub mod Focused;

/// Returns the registered window count.
pub mod Count;
