//! # LibraryMountain::ProcessManagement::CocoonManagement::Contract::CocoonBundleProbe: bundled entry probe
//!
//! ## Contract
//!
//! - `Const: &str`: relative path from the resolved Cocoon package root to the
//!   bundled entry module; `ResolveBootstrapScript` uses it as a resource
//!   probe.
//!
//! ## Limits
//!
//! - Relative path only; the caller strips the leading `../` for the resource
//!   lookup.

/// Relative path from the resolved Cocoon package root to the bundled entry
/// module; `ResolveBootstrapScript` uses it as a resource probe.
pub(in super::super::super) const Const:&str =
	"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js";
