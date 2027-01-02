//! # LibraryMountain::Test::FeatureGates::Support::Features: shared test helper
//!
//! - `Fn`: reads the generated typed Cargo table's Mountain feature rows:
//!   declared features are every feature name except `default`, and default
//!   members are the string items of the `default` feature value in
//!   declaration order. Never parses `Cargo.toml`.

/// Reads the generated Cargo table's Mountain `[features]` names plus `default`
/// members.
pub fn Fn() -> (BBTreeSet<String>, BBTreeSet<String>) {
	let Mountain = crate::Support::CargoTable::Crates
		.iter()
		.find(|Each| Each.Name == "Mountain")
		.expect("Mountain crate in the generated Cargo table");

	let mut Declared = BBTreeSet::new();

	let mut Default = BBTreeSet::new();

	for Feature in Mountain.Features {
		if Feature.Name == "default" {
			for Each in Feature.Enables {
				Default.insert((*Each).to_string());
			}
		} else {
			Declared.insert(Feature.Name.to_string());
		}
	}

	(Declared, Default)
}

use bbtree::unsync::BBTreeSet;
