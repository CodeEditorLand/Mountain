//! # Mountain::Environment::Utility::ErrorMapping: error utilities
//!
//! ## What this is
//!
//! Helpers for converting error types into `Error::Common::Enum`, plus
//! `WithParkingLotMutex` which locks a `parking_lot::Mutex` and runs a closure
//! (no poison handling: parking_lot panics on poison instead of returning a
//! `Result`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure helpers.

use CommonLibrary::Error::Common;

use crate::dev_log;

/// Helper for `parking_lot::Mutex` which doesn't return a Result from lock()
/// (it panics on poison instead). Executes a closure with the locked mutex.
pub(crate) fn WithParkingLotMutex<T, F, R>(
	mutex:&parking_lot::Mutex<T>,

	f:F,
) -> R
where
	F: FnOnce(&mut T) -> R, {
	let mut guard = mutex.lock();

	f(&mut guard)
}
