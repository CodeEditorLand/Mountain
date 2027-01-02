//! # LibraryMountain::Test::ReplSmoke::Contract::Repl_Stays_Opt_In: the REPL is an opt-in feature
//!
//! ## Contract
//!
//! - Reads the generated typed Cargo table (`FeatureGates/Support/CargoTable.rs`,
//!   emitted by `Maintain::Derivation::CargoTable`) and asserts the Mountain
//!   `DebugREPL` feature is declared and is not a member of the `default`
//!   feature list.
//! - Static: always runs, with or without a live REPL.
//! - `MUST` fail when the REPL is compiled into default builds (mechanism:
//!   `assert!`).
//!
//! ## Limits
//!
//! - Reads only the generated table rows; never parses `Cargo.toml` or source.

mod CargoTable {
	include!("../../FeatureGates/Support/CargoTable.rs");
}

#[test]
fn Fn() {
	let Mountain = CargoTable::Crates
		.iter()
		.find(|Each| Each.Name == "Mountain")
		.expect("Mountain crate in the generated Cargo table");

	let Declared: Vec<String> = Mountain
		.Features
		.iter()
		.filter(|Each| Each.Name != "default")
		.map(|Each| Each.Name.to_string())
		.collect();

	let Default: Vec<String> = Mountain
		.Features
		.iter()
		.find(|Each| Each.Name == "default")
		.map(|Each| Each.Enables.iter().map(|Row| (*Row).to_string()).collect())
		.unwrap_or_default();

	assert!(
		Declared.iter().any(|Name| Name == "DebugREPL"),
		"generated Cargo table must declare `DebugREPL`; declared: {Declared:?}"
	);

	assert!(
		!Default.iter().any(|Name| Name == "DebugREPL"),
		"`DebugREPL` must not be in the default feature set; default: {Default:?}"
	);
}
