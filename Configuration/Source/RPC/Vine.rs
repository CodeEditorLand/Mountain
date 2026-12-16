//! Vine gRPC type re-exports for the RPC layer (placeholder for future
//! cross-service Vine wiring). Two DTOs for now.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Vine connection info DTO: carries service name and endpoint for a gRPC
/// connection.
pub mod VineConnectionInfo;

/// Vine service status: indicates Connected, Disconnected, or Error health
/// state.
pub mod VineServiceStatus;
