//! # LibraryMountain::Vine::Server::RendererService::RendererService::Dispatch: dispatch helpers
//!
//! ## Contract
//!
//! - Declares the dispatch children: `DispatchNotification` and
//!   `DispatchRequest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one dispatch
//!   helper.

/// Dispatches one notification through the shared renderer seam.
pub mod DispatchNotification;

/// Dispatches one request through the shared renderer seam.
pub mod DispatchRequest;
