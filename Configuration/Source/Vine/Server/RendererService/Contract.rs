//! # LibraryMountain::Vine::Server::RendererService::Contract: renderer service shapes
//!
//! ## Contract
//!
//! - Declares the renderer service contract types: `ConnectionStream`,
//!   `RendererConnection` and `ServiceConfig`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one shape or
//!   config table.

/// Outbound stream for one renderer connection.
pub mod ConnectionStream;

/// One renderer connection's channel id, cancellation table and outbound sink.
pub mod RendererConnection;

/// Renderer service limits.
pub mod ServiceConfig;
