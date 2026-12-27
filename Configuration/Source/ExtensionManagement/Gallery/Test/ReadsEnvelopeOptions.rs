//! # LibraryMountain::ExtensionManagement::Gallery::Test::ReadsEnvelopeOptions: ReadsEnvelopeOptions

/// Options nested under an extension envelope's `properties` are honoured,
/// including `compatible`, while a top-level value still wins.
#[test]
fn reads_envelope_options() {
	let Options = Query_Options::Struct::From_Args(&[json!({
		"properties": {
			"productVersion": "1.96.0",
			"compatible": true,
			"preRelease": false
		}
	})]);

	assert!(Options.Compatible);

	assert_eq!(Options.ProductVersion, "1.96.0");

	assert!(!Options.IncludePreRelease);

	let Overridden = Query_Options::Struct::From_Args(&[json!({
		"properties": { "compatible": true },
		"compatible": false
	})]);

	assert!(!Overridden.Compatible);
}

use serde_json::json;

use crate::ExtensionManagement::Gallery::Options::Query_Options;
