//! # LibraryMountain::Binary::Host::SingleInstance::Listen::Token: handshake token
//!
//! ## Contract
//!
//! - `Static`: `OnceLock<String>` holding the primary's handshake token.
//!
//! ## Limits
//!
//! - Set at most once; later `Set::Fn` calls ignore the new token.

use std::sync::OnceLock;

pub(super) static Static:OnceLock<String> = OnceLock::new();
