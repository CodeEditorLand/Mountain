//! # LibraryMountain::ExtensionManagement::Gallery::Test::ReadsEnvelopeOptions: ReadsEnvelopeOptions

/// Options nested under an extension envelope's `properties` are honoured,
/// including `compatible`, while a top-level value still wins.
#[test]
fn reads_envelope_options() {

	let Options = Query_Options::OptionsQuery_Options::From_Args(&[json!({
		"properties": {
			"compatible": true,
			"preRelease": false,
			"productVersion": "1.96.0"
		}
	})]);

	assert!(Options.Compatible);

	assert_eq!(Options.ProductVersion, "1.96.0");

	assert!(!Options.IncludePreRelease);

	assert!(
		!Query_Options::OptionsQuery_Options::From_Args(&[json!({
			"compatible": false,
			"properties": { "compatible": true }
		})])
		.Compatible
	);

	// `exclude`, `source` and the download signature switch are read from the
	// same options object; defaults keep verification on and no exclusions.
	let Filtering = Query_Options::OptionsQuery_Options::From_Args(&[json!({
		"donotVerifySignature": true,
		"exclude": ["pub.skip", { "id": "pub.also-skip" }],
		"source": "recommendations"
	})]);

	assert_eq!(
		Filtering.Exclude,

		vec!["pub.skip".to_string(), "pub.also-skip".to_string()]
	);

	assert_eq!(Filtering.Source, "recommendations");

	assert!(!Filtering.VerifySignature);

	assert!(Query_Options::OptionsQuery_Options::default().VerifySignature);
}

use serde_json::json;

use crate::ExtensionManagement::Gallery::Options::Query_Options;
