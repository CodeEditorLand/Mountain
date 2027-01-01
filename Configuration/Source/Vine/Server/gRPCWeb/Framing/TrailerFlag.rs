//! # LibraryMountain::Vine::Server::gRPCWeb::Framing::TrailerFlag: trailer frame flag
//!
//! ## Contract
//!
//! - `Const`: gRPC-Web trailer frame flag (`0x80`).
//!
//! ## Limits
//!
//! - Private to `gRPCWeb`; only the trailer encoder reads it.

/// gRPC-Web trailer frame flag (`0x80`).
pub(super) const Const: u8 = 0x80;
