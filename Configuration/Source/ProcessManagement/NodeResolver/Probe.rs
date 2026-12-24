//! # LibraryMountain::ProcessManagement::NodeResolver::Probe: Node install probes
//!
//! ## Contract
//!
//! - Declares the first-hit-wins probes: `TryAsdf`, `TryFnm`, `TryHomebrew`,
//!   `TryNvm`, `TryOverride`, `TryShipped` and `TryVolta`.
//! - `MUST` keep each probe at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one probe.

/// asdf Node probe.
pub mod TryAsdf;

/// fnm Node probe.
pub mod TryFnm;

/// Homebrew Node probe.
pub mod TryHomebrew;

/// nvm Node probe.
pub mod TryNvm;

/// `Pick` override probe.
pub mod TryOverride;

/// Bundled/sidecar Node probe.
pub mod TryShipped;

/// Volta Node probe.
pub mod TryVolta;
