//! # LibraryMountain::Test::Boundary::State::Current_Tree_Reports_Boundary_State: Current_Tree_Reports_Boundary_State
//!
//! ## Contract
//!
//! - The boundary report over this tree is clean: no forbidden refs, research
//!   files/deps, local ledgers, facades or silent nulls; the Product plane is
//!   declared and the gate report equals the check detail.
//! - `Generated_Rows` equals the live `Surface::Projection::Surfaces::Rows()`
//!   table length, and the canonical Container rows declare a provider
//!   (`Native`, `Relay`, `Discard` or `Passthrough`, all represented,
//!   partitioning the table), a row state (`Override` for a classified
//!   `VSCodeAPI` row, `ProductTile` otherwise) and a non-empty tile.
//! - The report detail carries the generated row count and zero candidates.

#[test]
fn Fn() {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Rows = LibraryMountain::Surface::Projection::Surfaces::Rows();

	let Summary = Boundary::Report::Fn(Root).expect("report");

	assert!(Summary.Files_Scanned > 0, "{}", Summary.Detail());

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert_eq!(Summary.Silent, 0, "silent nulls");

	assert!(!Rows.is_empty(), "generated surface rows must not be empty");

	assert_eq!(
		Summary.Generated_Rows,

		Rows.len(),

		"generated rows match the canonical Surface table"
	);

	assert_eq!(Summary.Generated_Candidate_Rows, 0, "candidate rows");

	let Native = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Native")
		.count();

	let Relay = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Relay")
		.count();

	let Discard = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Discard")
		.count();

	let Passthrough = Rows
		.iter()
		.filter(|Row| Row.Body.Provider.as_str() == "Passthrough")
		.count();

	assert!(Native > 0, "Native rows");

	assert!(Relay > 0, "Relay rows");

	assert!(Discard > 0, "Discard rows");

	assert!(Passthrough > 0, "Passthrough rows");

	assert_eq!(
		Native + Relay + Discard + Passthrough,

		Rows.len(),

		"every Maintain surface row declares a provider"
	);

	assert!(
		Rows.iter().all(|Row| {
			matches!(Row.Body.RowState.as_str(), "ProductTile" | "Override")
		}),

		"every Maintain surface row is a ProductTile or a classified Override"
	);

	assert!(
		Rows.iter().all(|Row| !Row.Body.Tile.is_empty()),

		"every Maintain surface row names its tile"
	);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(
		Detail.contains(&format!(
			"generated rows {} candidate 0",

			Summary.Generated_Rows
		)),

		"{Detail}"
	);

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(Boundary::Check::Fn(Root).expect("boundary gate"), Detail);
}

use std::path::Path;

use LibraryMountain::Boundary::{self};
