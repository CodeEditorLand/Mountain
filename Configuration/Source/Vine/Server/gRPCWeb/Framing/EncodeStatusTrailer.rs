//! # LibraryMountain::Vine::Server::gRPCWeb::Framing::EncodeStatusTrailer: status trailer
//!
//! ## Contract
//!
//! - `Fn(Status, Message) -> Bytes`: encodes a flag-`0x80` trailer frame
//!   carrying `grpc-status` and `grpc-message`.
//!
//! ## Limits
//!
//! - Omits `grpc-message` when empty; uses the big-endian frame length.

/// Encode a flag-`0x80` trailer frame carrying `grpc-status` and
/// `grpc-message`.
pub(crate) fn Fn(Status: u16, Message: &str) -> Bytes {
	let mut Body = format!("grpc-status: {Status}\r\n");

	if !Message.is_empty() {
		let _ = write!(Body, "grpc-message: {Message}\r\n");
	}

	let Body = Body.as_bytes();

	let mut Out = Vec::with_capacity(5 + Body.len());

	Out.push(TrailerFlag::Const);

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Bytes::from(Out)
}

use std::fmt::Write as _;

use bytes::Bytes;

use super::TrailerFlag;
