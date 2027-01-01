//! # LibraryMountain::Path::Files::SourceFile: manual source file path

/// Manual source file for `Surface`: `Configuration/Source/<Surface>.rs`.
pub fn Fn(Surface: &str) -> String {
	Common::Surface::Path::Build::SourceFile::Fn(Surface)
}
