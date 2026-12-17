//! # Mountain::RPC::Vine: Vine gRPC type re-exports
//!
//! ## What this is
//!
//! Placeholder for future cross-service Vine wiring in the RPC layer; it
//! declares two DTOs for now (`VineConnectionInfo` and `VineServiceStatus`)
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own the
//!   DTOs.
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Vine connection info DTO: carries service name and endpoint for a gRPC
/// connection.
pub mod VineConnectionInfo;

/// Vine service status: indicates Connected, Disconnected, or Error health
/// state.
pub mod VineServiceStatus;
