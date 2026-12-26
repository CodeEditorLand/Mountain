//! # LibraryMountain::Path::Extract::FromOverride: surface from override path

/// Surface id from an override file path; refuses the tree's index files.
pub fn Fn(File:&str) -> Option<&str> {

	Common::Surface::Path::Extract::FromOverride::Fn(File)
}
