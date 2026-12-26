//! # LibraryMountain::Binary::Host::SingleInstance::Lock::ProcessAlive: recorded-PID liveness probe
//!
//! ## Contract
//!
//! - `Fn(Pid: u32) -> bool`: returns `false` for `0`, `true` for the current
//!   process, and otherwise refreshes one `sysinfo` process snapshot for `Pid`
//!   and reports whether that process exists.
//! - `MUST` return `true` when the snapshot cannot be built, so an unknown
//!   liveness result never authorizes replacing a possibly-live primary's
//!   lockfile.
//!
//! ## Limits
//!
//! - PID reuse can make a dead primary's recorded PID look alive; callers still
//!   require the loopback token handshake before treating the record as a live
//!   primary.
//! - Snapshot cost is paid only while an existing lockfile is being contended.

/// Whether `Pid` names a live process.
pub fn Fn(Pid:u32) -> bool {

	if Pid == 0 {
		return false;
	}

	if Pid == std::process::id() {
		return true;
	}

	let Target = sysinfo::Pid::from_u32(Pid);

	let Ok(mut System) = sysinfo::System::new() else {
		// Unknown liveness: assume alive so a live primary's lock is kept.
		return true;
	};

	System.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[Target]), true);

	System.process(Target).is_some()
}

#[cfg(test)]
mod Tests {
	use super::Fn;

	#[test]
	fn Current_Process_Is_Alive() {
		assert!(Fn(std::process::id()));
	}

	#[test]
	fn Zero_And_Out_Of_Range_Pids_Are_Not_Alive() {
		assert!(!Fn(0));

		assert!(!Fn(u32::MAX));
	}
}
