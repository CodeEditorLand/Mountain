//! # LibraryMountain::Environment::Core::Utility::ProcessMetrics::ResidentMegabytes: resident memory of the current process in megabytes (`0.0` when the probe fails)

/// Resident memory of the current process in megabytes (`0.0` when the probe
/// fails).
pub fn Fn() -> f64 {
	match Memory::Fn() {
		Some((_, _, Resident)) => Resident as f64 / (1024.0 * 1024.0),

		None => 0.0,
	}
}

use super::Memory;
