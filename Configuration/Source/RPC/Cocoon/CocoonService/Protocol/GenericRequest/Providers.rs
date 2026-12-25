//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::Providers: provider-boundary handlers
//!
//! ## Contract
//!
//! - Declares `Acknowledge`, `AsExternalURI`, `DecorationsChanged` and
//!   `TaskProvider`, one module per provider or MainThread boundary request
//!   that has no dedicated Mountain provider registry yet.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Acknowledges a MainThread provider registration or unregistration.
pub mod Acknowledge;

/// Resolves an external URI to a `URIComponents`-shaped object.
pub mod AsExternalURI;

/// Forwards a MainThread decoration change notification to Sky and acknowledges
/// it.
pub mod DecorationsChanged;

/// Stores and removes extHost task provider handles.
pub mod TaskProvider;
