//! # Mountain::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Scan_Text_Ignores_Comments_And_Names_Code_Hits`: proves `//` comments are
//!   not facts and code hits are line-numbered.
//! - `Deps_Of_Reports_Only_Forbidden_Product_Dependencies`: proves the manifest
//!   scan reports forbidden crates in the three dependency sections and ignores
//!   product crates.
//! - `Current_Tree_Reports_Boundary_State`: proves the live Mountain tree has
//!   no forbidden references, research files, forbidden dependencies or local
//!   classification ledgers, `Silent == 0`, 402 generated rows (0 candidate
//!   rows today; all rows `ProductTile`), the unclassified set equals the
//!   passthrough rows the Water route partition does not classify, and
//!   `Passed()` is true iff no candidate row and no unclassified row remain.
//!
//! ## Limits
//!
//! - The live test asserts the documented current state (402 generated rows, 0
//!   candidate rows) and keeps `Passed()` tied to the route partition and
//!   `RouteState.json` corroboration evidence.
//! - Requires `Water_Generated`; compiled out of the default feature set.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde_json::Value;
use Mountain::{
	Boundary::{self, Deps_Of, Facades_Of, Scan_Text},
	Generated::Index::Surfaces::SURFACES,
};

#[test]
fn Facades_Of_Reports_Pub_Use_Lines() {
	let Text = "pub use crate::X;\n	pub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

	let Hits = Facades_Of(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0].0, 1);

	assert_eq!(Hits[1].0, 2);
}

#[test]
fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
	let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.json\";\n";

	assert_eq!(
		Scan_Text(Text),
		vec![(2, "Schema.json"), (3, "Keys.json"), (4, "Protocol.json"),]
	);
}

#[test]
fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
	let Manifest = "[package]\nname = \"Mountain\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nMaintain = { workspace = true }\n\n[dev-dependencies]\nSchema = { workspace = true }\n";

	assert_eq!(
		Deps_Of(Manifest),
		vec![
			"[dependencies]:Water".to_string(),
			"[dev-dependencies]:Schema".to_string(),
		]
	);
}

#[test]
fn Current_Tree_Reports_Boundary_State() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Water = Root.join("..").join("Water").join("Target");

	let Coverage:Value = serde_json::from_str(
		&std::fs::read_to_string(Water.join("Coverage.json"))
			.expect("read Coverage.json"),
	)
	.expect("parse Coverage.json");

	let Route = Coverage.get("route").expect("route partition");

	let mut Classified:BBTreeSet<String> = BBTreeSet::new();

	for Key in ["observed", "policySkipped", "unobservable", "control"] {
		for Item in
			Route.get(Key).and_then(Value::as_array).expect("route array")

		{
			if let Some(Name) = Item.as_str() {
				Classified.insert(Name.to_string());
			}
		}
	}

	let Expected:Vec<String> = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface.to_string())
		.filter(|Surface| !Classified.contains(Surface))
		.collect();

	let Summary = Boundary::Report(Root, &Water).expect("report");

	assert!(Summary.Files_Scanned > 1000, "{}", Summary.Detail());

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert_eq!(Summary.Silent, 0, "silent nulls");

	assert_eq!(Summary.Generated_Rows, 402, "generated rows");

	assert_eq!(Summary.Generated_Candidate_Rows, 0, "candidate rows");

	assert_eq!(Summary.Unclassified, Expected, "unclassified passthrough rows");

	let RouteState:Value = serde_json::from_str(
		&std::fs::read_to_string(Water.join("RouteState.json"))
			.expect("read RouteState.json"),
	)
	.expect("parse RouteState.json");

	let Product_Tiles:BBTreeSet<String> = RouteState
		.pointer("/states/ProductTile")
		.and_then(Value::as_array)
		.expect("states.ProductTile")
		.iter()
		.filter_map(Value::as_str)
		.map(str::to_string)
		.collect();

	let Classified_States:BBTreeSet<String> = RouteState
		.pointer("/states/Classified")
		.and_then(Value::as_array)
		.expect("states.Classified")
		.iter()
		.filter_map(Value::as_str)
		.map(str::to_string)
		.collect();

	let Expected_Unpromoted = SURFACES
		.iter()
		.filter(|Row| {
			!Product_Tiles.contains(Row.Surface)

				&& !Classified_States.contains(Row.Surface)
		})
		.count();

	let Corroborated:BBTreeSet<String> = RouteState
		.pointer("/states/Corroborated")
		.and_then(Value::as_array)
		.expect("states.Corroborated")
		.iter()
		.filter_map(Value::as_str)
		.map(str::to_string)
		.collect();

	let Promoted:BBTreeSet<String> = RouteState
		.get("promotions")
		.and_then(Value::as_array)
		.expect("promotions")
		.iter()
		.filter(|Item| {
			Item.get("Corroborated").and_then(Value::as_bool) == Some(true)

				&& Item.get("Gate").and_then(Value::as_bool) == Some(true)

				&& Item.get("To").and_then(Value::as_str) == Some("ProductTile")
		})
		.filter_map(|Item| Item.get("Surface").and_then(Value::as_str))
		.map(str::to_string)
		.collect();

	let Expected_Uncorroborated:Vec<String> = Product_Tiles
		.iter()
		.filter(|Surface| {
			!Corroborated.contains(*Surface) && !Promoted.contains(*Surface)
		})
		.cloned()
		.collect();

	assert_eq!(
		Summary.Switch_ProductTiles,

		Product_Tiles.len(),

		"product tiles"
	);

	assert_eq!(
		Summary.Switch_Corroborated,

		Corroborated.len(),

		"corroborated rows"
	);

	assert_eq!(
		Summary.Switch_Classified,

		Classified_States.len(),

		"classified rows"
	);

	assert_eq!(Summary.Switch_Promoted, Promoted.len(), "promoted rows");

	assert_eq!(
		Summary.Unpromoted_Generated_Rows, Expected_Unpromoted,

		"unpromoted generated rows"
	);

	assert_eq!(
		Summary.Uncorroborated_ProductTiles, Expected_Uncorroborated,

		"uncorroborated product tiles"
	);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(Detail.contains("candidate 0"), "{Detail}");

	assert!(
		Detail.contains(&format!(
			"productTiles {} classified {} unpromoted {} corroborated {} promoted {} uncorroborated {}",

			Product_Tiles.len(),

			Classified_States.len(),

			Expected_Unpromoted,

			Corroborated.len(),

			Promoted.len(),

			Expected_Uncorroborated.len()
		)),

		"{Detail}"
	);

	assert!(Detail.contains("plane true"), "{Detail}");

	assert!(
		Detail.contains(&format!("unclassified {}", Expected.len())),

		"{Detail}"
	);

	let Passed = Summary.Generated_Candidate_Rows == 0
		&& Expected.is_empty()

		&& Expected_Unpromoted == 0
		&& Expected_Uncorroborated.is_empty()

		&& Summary.Facades.is_empty()

		&& Summary.Plane_Declared;

	assert_eq!(Summary.Passed(), Passed, "{Detail}");

	if Passed {
		assert!(Boundary::Check(Root, &Water).is_ok(), "{Detail}");
	} else {
		let Refusal =
			Boundary::Check(Root, &Water).expect_err("boundary refuses");

		assert!(Refusal.contains("mountain_boundary refused"), "{Refusal}");
	}
}
