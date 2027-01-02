//! # LibraryMountain::Vine::Server::RendererService::Contract::ServiceConfig::StreamBuffer: outbound frames buffered per `open_stream` connection
//!
//! ## Contract
//!
//! - `Const`: outbound frames buffered per `open_stream` connection.
//!
//! ## Limits
//!
//! - Frames, not bytes.

/// Outbound frames buffered per `open_stream` connection.
pub const Const: usize = 1024;
