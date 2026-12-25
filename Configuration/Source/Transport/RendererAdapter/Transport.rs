//! # LibraryMountain::Transport::RendererAdapter::Transport: renderer transports
//!
//! ## Contract
//!
//! - Declares the concrete transports: `gRPCRendererTransport` (route cocoon)
//!   and `TauriRendererTransport`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one transport.

/// gRPC renderer transport for `Vine.RendererService`.
#[cfg(feature = "RouteCocoon")]
pub mod gRPCRendererTransport;

/// Tauri transport forwarding through an `AppHandle`.
pub mod TauriRendererTransport;
