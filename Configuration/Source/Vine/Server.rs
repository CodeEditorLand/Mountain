//! # LibraryMountain::Vine::Server: gRPC server
//!
//! ## Contract
//!
//! - Declares the server children: `Initialize`, `gRPCWeb`,
//!   `MountainVinegRPCService`, `RendererService`, `VineHostImpl` and
//!   `Notification`.
//! - `MUST NOT` hold a definition of its own: this is a schema index.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own server startup,
//!   service dispatch, host bridging and Mountain-local notifications.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Server initialization and startup.
pub mod Initialize;

/// Server-side gRPC-Web framing and CORS adapter for `ConnectWeb`.
pub mod gRPCWeb;

/// MountainService implementation (handles Cocoon -> Mountain calls).
pub mod MountainVinegRPCService;

/// Generic RendererService implementation (renderer -> Mountain traffic).
#[cfg(feature = "RouteCocoon")]
pub mod RendererService;

/// Vine host implementation and renderer emitter.
pub mod VineHostImpl;

/// Mountain-local notification atoms and helpers; the dispatcher calls the
/// canonical Vine atoms directly for everything else.
pub mod Notification;
