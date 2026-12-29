//! # LibraryMountain::Boundary::Check: hard boundary gate

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
#[cfg(feature = "Surface_Generated")]
pub fn Fn(MountainRoot:&Path, WaterDir:&Path) -> Result<String, String> {
	let Summary = super::Report::Fn(MountainRoot, WaterDir)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("mountain_boundary refused: {}", Summary.Detail()))
	}
}

#[cfg(feature = "Surface_Generated")]
use std::path::Path;
