//! # LibraryMountain::Vine: gRPC communication
//!
//! ## Contract
//!
//! - Declares the `Vine` children: `Client` and `Server`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Client` owns the connection
//!   operations and `Server` owns the gRPC server.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// gRPC client for connecting to Cocoon services.
pub mod Client;

/// gRPC server implementations for Mountain services.
#[cfg(feature = "RouteCocoon")]
pub mod Server;
