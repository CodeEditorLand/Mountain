//! # TrackTest::Protocol::Source::LocatesEveryUndeclaredFeature: Asserts no undeclared feature occurs in this tree, while a fixture occurrence is located.

/// Asserts no undeclared feature occurs in this tree, while a fixture
/// occurrence is located with its source and a positive line.
#[test]
fn Fn() {
	let Rows = M!(Take_Ok(
		crate::Protocol::Source::Feature::Report::UndeclaredAt::Fn(&Root()),
		Each,
		Each,
		{ panic!("the feature sites must be readable:\n{}", Each.join("\n")) }
	));

	// A name without a location is a rumour; the audit asks for the occurrence.
	assert!(Rows.is_empty(), "{Rows:?}");

	// The detector still locates one: a fixture source file naming an
	// undeclared feature yields one row with its source and line.
	let Fixture = Scratch("feature-located");

	Write(&Fixture.join("Cargo.toml"), "[features]\nTest = []\n");

	Write(
		&Fixture.join("Configuration/Source/Probe.rs"),
		"#[cfg(feature = \"Missing\")]\nfn Probe() {}\n",
	);

	let Found = M!(Take_Ok(
		crate::Protocol::Source::Feature::Report::UndeclaredAt::Fn(&Fixture),
		Each,
		Each,
		{
			panic!(
				"the fixture feature sites must be readable:\n{}",
				Each.join("\n")
			)
		}
	));

	assert_eq!(Found.len(), 1);

	assert_eq!(Found[0].Name, "Missing");

	assert!(
		Found[0].Source.ends_with("Configuration/Source/Probe.rs"),
		"{}",
		Found[0].Source
	);

	assert!(Found[0].Line > 0);
}

use crate::TrackTest::Support::Model::Root::Fn as Root;
use crate::TrackTest::Support::Fixture::Scratch::Fn as Scratch;
use crate::TrackTest::Support::Fixture::Write::Fn as Write;
