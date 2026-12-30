//! # LibraryMountain::Vine: gRPC server implementations for Mountain services
//!
//! ## Contract
//!
//! - Declares the `Server` children: Mountain's embedder-side gRPC service
//!   implementations (`MountainVinegRPCService`, `RendererService`,
//!   `VineHostImpl`, `Notification`) and startup (`Initialize`).
//! - The Vine client lives in the canonical `LibraryVine` crate
//!   (`Vine::Client::Connection`/`Dispatch`/`Lifecycle`/`State`); Mountain
//!   consumes it directly and keeps no delegation facade.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Server` owns the gRPC server.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// gRPC server implementations for Mountain services.
#[cfg(feature = "RouteCocoon")]
pub mod Server;
