//! # LibraryMountain::Vine::Server::RendererService::RendererService::Lifecycle: construction and transport lifecycle
//!
//! ## Contract
//!
//! - Declares the lifecycle children: `AttachTransport`, `CloseConnection`,
//!   `Connection`, `Create` and `DetachTransport`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one lifecycle
//!   step.

/// Installs the renderer transport when the first stream attaches.
pub mod AttachTransport;

/// Closes one stream connection.
pub mod CloseConnection;

/// Looks up one connection by channel id.
pub mod Connection;

/// Builds the service around a fresh gRPC transport.
pub mod Create;

/// Restores the Tauri transport when the last stream closes.
pub mod DetachTransport;
