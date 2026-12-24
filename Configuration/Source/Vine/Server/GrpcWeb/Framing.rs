//! # LibraryMountain::Vine::Server::GrpcWeb::Framing: gRPC-Web trailer framing
//!
//! ## Contract
//!
//! - Declares the trailer framing children: `EncodeStatusTrailer`,
//!   `EncodeTrailerFrame` and `TrailerFlag`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one framing
//!   unit.

/// Encodes a flag-`0x80` status trailer frame.
pub mod EncodeStatusTrailer;

/// Encodes one gRPC-Web trailer frame from tonic trailers.
pub mod EncodeTrailerFrame;

/// gRPC-Web trailer frame flag (`0x80`).
pub mod TrailerFlag;
