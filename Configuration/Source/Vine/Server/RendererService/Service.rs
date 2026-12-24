//! # LibraryMountain::Vine::Server::RendererService::Service: renderer service core
//!
//! ## Contract
//!
//! - Declares the service core children: `BroadcastToStreams`, `RendererService`
//!   and `SpawnRendererReadPump`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one service
//!   surface.

/// Fans Mountain emits to attached renderer streams.
pub mod BroadcastToStreams;

/// Generic renderer gRPC service state and method impls.
pub mod RendererService;

/// Detached read pump for one renderer stream.
pub mod SpawnRendererReadPump;
