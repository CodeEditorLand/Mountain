//! # Providers::AsExternalURI::Resolution: URI resolution and reply shaping
//!
//! ## Contract
//!
//! - Declares the resolution children: `Resolve`, `ResolveWithTunnel`,
//!   `Components`, `URITextOf` and `Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own resolution,
//!   reply shaping and the request handler.

/// Resolves a parsed URI against existing tunnel/remote state.
pub mod Resolve;

/// Resolves a URI, opening a tunnel on demand when needed.
pub mod ResolveWithTunnel;

/// Renders a resolved URI as the shared `URIComponents`-shaped reply.
pub mod Components;

/// Renders a URI-shaped request value as a full URL string.
pub(super) mod URITextOf;

/// Resolves the request URI and returns its components.
pub mod Fn;
