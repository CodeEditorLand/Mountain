//! # LibraryMountain::Vine::Server::RendererService::Contract::ServiceConfig::WatchBuffer: outbound frames buffered per `watch` subscription
//!
//! ## Contract
//!
//! - `Const`: outbound frames buffered per `watch` subscription.
//!
//! ## Limits
//!
//! - Frames, not bytes.

/// Outbound frames buffered per `watch` subscription.
pub const Const: usize = 256;
