//! # LibraryMountain::ProcessManagement::CocoonManagement::State::GetCocoonPID: read the mirrored PID
//!
//! ## Contract
//!
//! - `Fn() -> Option<u32>`: returns the Cocoon child process's OS PID, or
//!   `None` if Cocoon has not been spawned (or has exited).
//!
//! ## Limits
//!
//! - Does not prove the process is alive; it only reads the last stored PID.

/// Return the Cocoon child process's OS PID, or `None` if Cocoon has not
/// been spawned (or has exited).
pub fn Fn() -> Option<u32> {

	match super::CocoonPID::Const.load(std::sync::atomic::Ordering::Relaxed) {
		0 => None,

		PID => Some(PID),
	}
}
