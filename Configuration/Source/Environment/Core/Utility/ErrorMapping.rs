//! # LibraryMountain::Environment::Core::Utility::ErrorMapping: parking-lot mutex lock helper
//!
//! ## Contract
//!
//! - `WithParkingLotMutex(<Mutex>, <Fn>) -> R`: locks a `parking_lot::Mutex<T>`
//!   and runs the closure with the guard.
//! - `MUST NOT` require poison handling: `parking_lot::Mutex::lock` panics on
//!   poison instead of returning a `Result`.
//! - Refuses a poisoned mutex with a panic (mechanism:
//!   `parking_lot::Mutex::lock`).
//!
//! ## Limits
//!
//! - Does not recover from a poisoned mutex and does not convert errors into
//!   `Error::Common::ErrorCommon`; the module name does not describe a mapping
//!   function present in this file.

/// Helper for `parking_lot::Mutex` which doesn't return a Result from lock()
/// (it panics on poison instead). Executes a closure with the locked mutex.
///
/// # Panics
///
/// Panics when the mutex is poisoned.
pub(crate) fn WithParkingLotMutex<T, F, R>(
	mutex: &parking_lot::Mutex<T>,

	f: F,
) -> R
where
	F: FnOnce(&mut T) -> R, {
	let mut guard = mutex.lock();

	f(&mut guard)
}

use Common::Error::Common as Error_Common;

use crate::dev_log;
