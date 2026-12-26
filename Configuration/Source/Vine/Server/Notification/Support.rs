//! # LibraryMountain::Vine::Server::Notification::Support: canonical support re-exports
//!
//! ## Contract
//!
//! - Re-exports the canonical Vine notification support helpers at the Mountain
//!   path: `RelayToSky` (emit to the renderer and conditionally dev log) and
//!   `UnregisterByHandle` (provider unregister by numeric handle).
//! - Each re-exported module keeps its canonical contract and signature from
//!   `Vine::Server::Notification::Support`.
//!
//! ## Limits
//!
//! - Holds no definitions of its own: this is a path-preserving facade, not a
//!   second implementation. Behaviour and limits are the canonical Vine
//!   crate's.

/// Emit to the renderer and conditionally dev log.
pub use Vine::Server::Notification::Support::RelayToSky;
/// Unregister a provider by numeric handle.
pub use Vine::Server::Notification::Support::UnregisterByHandle;
