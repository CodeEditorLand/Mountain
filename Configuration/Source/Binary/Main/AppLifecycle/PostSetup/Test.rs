//! # LibraryMountain::Binary::Main::AppLifecycle::PostSetup::Test: startup ownership controls
//!
//! ## Contract
//!
//! - `Configuration_Merges_Once_Before_Vine_And_Cocoon_Start`: pins the single
//!   startup configuration merge after the extension scan, its ordering before
//!   Vine and Cocoon start, and the absence of the retired post-scan re-merge
//!   span.

/// The configuration merge must run exactly once, before Vine starts, and no
/// post-scan re-merge span may be emitted: `Loading::Load::Fn` folds the
/// scanned extensions' contributed defaults into the generated default layer
/// during the one merge after the extension scan.
#[test]
fn Configuration_Merges_Once_Before_Vine_And_Cocoon_Start() {

	let Source = include_str!("../PostSetup.rs");

	assert_eq!(
		Source.matches("ConfigurationInitializeFn(").count(),

		1,

		"PostSetup must initialize configuration exactly once"
	);

	assert!(
		!Source.contains("LifecycleConfigurationRemergeAfterExtensionScan"),

		"PostSetup must not emit the retired post-scan re-merge span"
	);

	let Configuration_At = Source
		.find("ConfigurationInitializeFn(")
		.expect("configuration initialize call");

	let Vine_At = Source.find("VineStartFn(").expect("Vine start call");

	let Cocoon_At = Source.find("CocoonStartFn(").expect("Cocoon start call");

	assert!(
		Configuration_At < Vine_At,

		"configuration must merge before Vine starts"
	);

	assert!(Vine_At < Cocoon_At, "Vine must start before Cocoon starts");
}
