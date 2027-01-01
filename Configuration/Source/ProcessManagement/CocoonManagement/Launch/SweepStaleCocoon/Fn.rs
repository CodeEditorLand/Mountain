//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon::Fn: sweep entry
//!
//! ## Contract
//!
//! - `Fn(<Port>, <NodeBinary>, <ScriptPath>)`: runs the verified stale-owner
//!   sweep under `block_in_place` on a multi-thread Tokio runtime, and inline
//!   otherwise.
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot.

/// Sweeps a verified stale Cocoon listener on `Port` before Cocoon boots.
pub(crate) fn Fn(Port: u16, NodeBinary: &Path, ScriptPath: &Path) {
	match Hosted::Execution::Runtime::Current() {
		Some(Handle)
			if Handle.runtime_flavor()
				== tokio::runtime::RuntimeFlavor::MultiThread =>
		{
			tokio::task::block_in_place(|| {
				super::SweepBlocking::Fn(Port, NodeBinary, ScriptPath)
			});
		},

		_ => super::SweepBlocking::Fn(Port, NodeBinary, ScriptPath),
	}
}

use std::path::Path;
