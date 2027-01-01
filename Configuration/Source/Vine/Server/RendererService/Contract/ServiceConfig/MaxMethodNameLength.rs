//! # LibraryMountain::Vine::Server::RendererService::Contract::ServiceConfig::MaxMethodNameLength: method limit
//!
//! ## Contract
//!
//! - `Const`: maximum method name length, matching `MountainService`.
//!
//! ## Limits
//!
//! - Bytes, not characters.

/// Maximum method name length, matching `MountainService`.
pub const Const: usize = 128;
