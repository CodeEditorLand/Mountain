//! # LibraryMountain::Test::FeatureGates::Support::Read_Tree: read a source file or module tree

/// Reads `Relative.rs` when present plus every `.rs` file under the `Relative`
/// module directory through the shared `TestSupport::SourceTree` reader.
pub fn Fn(Relative: &str) -> String {
	TestSupport::SourceTree::Read::Fn(
		&std::path::Path::new(env!("CARGO_MANIFEST_DIR")),

		Relative,
	)
}
