//! # Binary::Host::Extension::ScanPathConfigure::Test: bundled root probe order

/// The portable package's real built-in tree (`Static/extensions`) must be
/// probed before the canonical `Static/Application/extensions` copy.
#[test]
fn bundled_static_roots_are_probed_in_order() {

	let Roots = super::BundledStaticRoots();

	assert_eq!(Roots[0].1, "Static/extensions");

	assert_eq!(Roots[1].1, "Static/Application/extensions");
}
