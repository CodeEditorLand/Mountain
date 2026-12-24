//! # TrackTest::Protocol::Source::ReportsNoUndeclaredFeatureInTheTree: Asserts every feature the source tests is declared, while a fixture with an undeclared feature is reported.

use crate::TrackTest::Support::Model::Root::Fn as Root;
use crate::TrackTest::Support::Fixture::Scratch::Fn as Scratch;
use crate::TrackTest::Support::Fixture::Write::Fn as Write;

/// Asserts every feature the source tests is declared, while a fixture with an
/// undeclared feature is still reported.
#[test]
fn Fn() {
	let Undeclared = M!(Take_Ok(
		crate::Protocol::Source::Feature::Report::Undeclared::Fn(&Root()),
		Each,
		Each,
		{ panic!("the feature sets must be readable:\n{}", Each.join("\n")) }
	));

	println!("undeclared={Undeclared:?}");

	// Every feature the source tests is declared in Mountain's manifest.
	assert!(Undeclared.is_empty(), "{Undeclared:?}");

	// The detector still reports one: a fixture manifest without `Missing`
	// must yield that undeclared name.
	let Fixture = Scratch("feature-undeclared");

	Write(&Fixture.join("Cargo.toml"), "[features]\nTest = []\n");

	Write(
		&Fixture.join("Configuration/Source/Probe.rs"),
		"#[cfg(feature = \"Missing\")]\nfn Probe() {}\n",
	);

	let Found = M!(Take_Ok(
		crate::Protocol::Source::Feature::Report::Undeclared::Fn(&Fixture),
		Each,
		Each,
		{
			panic!(
				"the fixture feature sets must be readable:\n{}",
				Each.join("\n")
			)
		}
	));

	assert_eq!(Found, vec!["Missing".to_string()]);
}
