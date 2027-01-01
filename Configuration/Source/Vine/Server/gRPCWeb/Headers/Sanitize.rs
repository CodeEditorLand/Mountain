//! # LibraryMountain::Vine::Server::gRPCWeb::Headers::Sanitize: header-safe message
//!
//! ## Contract
//!
//! - `Fn(Message) -> String`: strips CR/LF so a message cannot break the
//!   trailer header line.
//!
//! ## Limits
//!
//! - Replaces each CR/LF with a single space; performs no other escaping.

/// Strip CR/LF so a message cannot break the trailer header line.
pub(crate) fn Fn(Message:String) -> String {

	Message.replace(['\r', '\n'], " ")
}
