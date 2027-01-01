//! # LibraryMountain::RunTime::Shutdown::ShutdownCocoonWithRetry::SideCarIdentifier: Cocoon sidecar id
//!
//! ## Contract
//!
//! - `Const`: `"cocoon-main"`, the sidecar identifier Cocoon is registered
//!   under in the Vine pool.
//!
//! ## Limits
//!
//! - Static identifier only.

/// Sidecar identifier Cocoon is registered under in the Vine pool.
pub(super) const Const: &str = "cocoon-main";
