//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon::Fn: sweep entry
//!
//! ## Contract
//!
//! - `Fn(<Port>)`: runs the blocking probe/kill sequence under `block_in_place`
//!   on a multi-thread Tokio runtime, and inline otherwise.
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot.

/// Sweeps a stale listener on `Port` before Cocoon boots.
pub(crate) fn Fn(Port:u16) {

	match tokio::runtime::Handle::try_current() {
		Ok(Handle)

			if Handle.runtime_flavor()

				== tokio::runtime::RuntimeFlavor::MultiThread =>
		{
			tokio::task::block_in_place(|| super::SweepBlocking::Fn(Port));
		},

		_ => super::SweepBlocking::Fn(Port),
	}
}
