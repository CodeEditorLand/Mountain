//! # LibraryMountain::Test::FeatureGates::Support::Reactor_Table: the Mountain `[features]` table from the generated Cargo table

/// One generated `[features]` table: keys in declaration order and the quoted
/// value tokens of each key's first occurrence.
pub struct Table {
	pub Keys: Vec<String>,

	pub Values: BBTreeMap<String, Vec<String>>,
}

/// Reads the generated Cargo table's Mountain feature rows; never parses
/// `Cargo.toml`.
pub fn Fn() -> Table {
	let Mountain = crate::Support::CargoTable::Crates
		.iter()
		.find(|Each| Each.Name == "Mountain")
		.expect("Mountain crate in the generated Cargo table");

	let mut Keys: Vec<String> = Vec::new();

	let mut Values: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for Feature in Mountain.Features {
		Keys.push(Feature.Name.to_string());

		Values
			.entry(Feature.Name.to_string())
			.or_insert_with(|| {
				Feature.Enables.iter().map(|Each| (*Each).to_string()).collect()
			});
	}

	Table { Keys, Values }
}

use bbtree::unsync::BBTreeMap;
