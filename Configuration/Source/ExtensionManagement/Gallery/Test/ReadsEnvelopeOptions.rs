//! # LibraryMountain::ExtensionManagement::Gallery::Test::ReadsEnvelopeOptions: ReadsEnvelopeOptions

/// Options nested under an extension envelope's `properties` are honoured,
/// including `compatible`, while a top-level value still wins.
#[test]
fn reads_envelope_options() {

	let Options = Query_Options::Struct::From_Args(&[json!({
		"properties": {
			"compatible": true,
			"preRelease": false,
			"productVersion": "1.96.0"
		}
	})]);

	assert!(Options.Compatible);

	assert_eq!(Options.ProductVersion, "1.96.0");

	assert!(!Options.IncludePreRelease);

	let Overridden = Query_Options::Struct::From_Args(&[json!({
		"compatible": false,
		"properties": { "compatible": true }
	})]);

	assert!(!Overridden.Compatible);
}

use serde_json::json;

use crate::ExtensionManagement::Gallery::Options::Query_Options;
