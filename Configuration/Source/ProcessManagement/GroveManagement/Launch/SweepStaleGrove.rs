//! # LibraryMountain::ProcessManagement::GroveManagement::Launch::SweepStaleGrove: sweep stale Grove processes

/// Sweeps stale Grove processes holding the gRPC port through the shared Sidecar helper.
pub fn Fn(Port: u16, BinaryPath: &Path, _ScriptPath: &Path) {
	let Fragments = [BinaryPath.to_string_lossy().into_owned()];

	crate::ProcessManagement::Sidecar::Sweep_Stale::Fn(
		crate::ProcessManagement::Sidecar::Kind::Kind::Grove,
		Port,
		BinaryPath,
		&Fragments,
	);
}

use std::path::Path;
