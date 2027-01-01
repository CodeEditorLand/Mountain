//! # LibraryMountain::Vine::Server::RendererService::Contract::ServiceConfig::MaxParameterBytes: payload limit
//!
//! ## Contract
//!
//! - `Const`: maximum parameter payload size (4 MB), matching
//!   `MountainService`.
//!
//! ## Limits
//!
//! - Bytes, not characters.

/// Maximum parameter payload size (4 MB), matching `MountainService`.
pub const Const: usize = 4 * 1024 * 1024;
