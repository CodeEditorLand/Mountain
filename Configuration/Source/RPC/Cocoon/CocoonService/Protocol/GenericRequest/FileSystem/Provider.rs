//! # GenericRequest::FileSystem::Provider: provider registration and forwarding
//!
//! ## Contract
//!
//! - Declares the three provider-boundary file-system modules:
//!   `RegisterProvider`, `UnregisterProvider` and `ProviderForward`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own registration and
//!   forwarding.

/// Records an extension file-system provider.
pub mod RegisterProvider;

/// Removes an extension file-system provider.
pub mod UnregisterProvider;

/// Shapes non-`file` scheme replies for provider-backed operations.
pub mod ProviderForward;
