//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon::Fn: sweep entry
//!
//! ## Contract
//!
//! - `Fn(Port, NodeBinary, ScriptPath)`: delegates to `Sidecar::Sweep_Stale::Fn(Cocoon, ...)` with the
//!   resolved Node image and bootstrap script fragment.
//!
//! ## Limits
//!
//! - Best-effort only; a failure does not abort Mountain boot.

/// Sweeps a verified stale Cocoon listener on `Port` before Cocoon boots.
pub(crate) fn Fn(Port: u16, NodeBinary: &Path, ScriptPath: &Path) {
	let Fragments = [ScriptPath.to_string_lossy().into_owned()];

	crate::ProcessManagement::Sidecar::Sweep_Stale::Fn(
		crate::ProcessManagement::Sidecar::Kind::Kind::Cocoon,
		Port,
		NodeBinary,
		&Fragments,
	);
}

use std::path::Path;
