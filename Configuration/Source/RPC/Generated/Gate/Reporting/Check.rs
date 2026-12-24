//! # LibraryMountain::RPC::Generated::Gate::Reporting::Check: hard route gate
//!
//! ## Contract
//!
//! - `Fn(MountainRoot, WaterDir) -> Result<String, String>`: returns the exact
//!   counts when green, refuses with `mountain_route refused: <detail>`
//!   otherwise.
//!
//! ## Limits
//!
//! - Delegates to `Reporting::Report::Fn`; performs no scan itself.

use std::path::Path;

/// Hard route gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
pub fn Fn(MountainRoot:&Path, WaterDir:&Path) -> Result<String, String> {
	let Summary = super::Report::Fn(MountainRoot, WaterDir)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("mountain_route refused: {}", Summary.Detail()))
	}
}
