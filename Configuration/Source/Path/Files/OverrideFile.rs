//! # LibraryMountain::Path::Files::OverrideFile: override file path

/// Override file for `Surface`: `Configuration/Override/Surface/<Surface>.rs`.
pub fn Fn(Surface:&str) -> String {
	Common::Surface::Path::Build::OverrideFile::Fn(Surface)
}
