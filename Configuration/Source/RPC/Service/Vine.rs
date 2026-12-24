//! # LibraryMountain::RPC::Service::Vine: Vine gRPC DTO declarations
//!
//! ## Contract
//!
//! - Schema index: declares `VineConnectionInfo` and `VineServiceStatus`; holds
//!   no definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the DTOs.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Vine connection info DTO: carries service name and endpoint for a gRPC
/// connection.
pub mod VineConnectionInfo;

/// Vine service status: indicates Connected, Disconnected, or Error health
/// state.
pub mod VineServiceStatus;
