//! # LibraryMountain::Vine::Server::RendererService::RendererService::Operations: in-flight tracking
//!
//! ## Contract
//!
//! - Declares the operation tracking children: `RegisterOperation` and
//!   `UnregisterOperation`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation
//!   transition.

/// Registers an in-flight request.
pub mod RegisterOperation;

/// Unregisters a completed request.
pub mod UnregisterOperation;
