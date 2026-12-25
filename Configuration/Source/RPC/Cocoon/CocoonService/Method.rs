//! # LibraryMountain::RPC::Cocoon::CocoonService::Method: service methods
//!
//! ## Contract
//!
//! - Declares the service method modules: `New`, `RegisterOperation`,
//!   `UnregisterOperation`, `RegisterProviderWithOptions`, `URIToPath` and
//!   `ImplCocoonService` (the tonic trait implementation, gated on
//!   `RouteCocoon`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one method or
//!   trait implementation.

/// Service constructor.
pub mod New;

/// Operation registration.
pub mod RegisterOperation;

/// Operation unregistration.
pub mod UnregisterOperation;

/// Language-feature provider registration with options.
pub mod RegisterProviderWithOptions;

/// `file://` URI to filesystem path conversion.
pub mod URIToPath;

/// `CocoonService` trait implementation.
#[cfg(feature = "RouteCocoon")]
pub mod ImplCocoonService;
