//! # LibraryMountain::Test::Boundary::State::Current_Tree_Reports_Boundary_State: Current_Tree_Reports_Boundary_State

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary = Boundary::Report::Fn(Root).expect("report");

	assert!(Summary.Files_Scanned > 1000, "{}", Summary.Detail());

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert_eq!(Summary.Silent, 0, "silent nulls");

	assert_eq!(Summary.Generated_Rows, 403, "generated rows");

	assert_eq!(
		Summary.Generated_Rows,
		SURFACES.len(),
		"generated rows match the Maintain Codegen Surface table"
	);

	assert_eq!(Summary.Generated_Candidate_Rows, 0, "candidate rows");

	let Native = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Native")
		.count();

	let Passthrough = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.count();

	assert_eq!(Native, 28, "Native rows");

	assert_eq!(Passthrough, 375, "Passthrough rows");

	assert_eq!(
		Native + Passthrough,
		SURFACES.len(),
		"every Maintain surface row declares a provider"
	);

	assert!(
		SURFACES.iter().all(|Row| Row.State == "ProductTile"),
		"every Maintain surface row is a ProductTile"
	);

	assert!(
		SURFACES.iter().all(|Row| !Row.Tile.is_empty()),
		"every Maintain surface row names its tile"
	);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	let Detail = Summary.Detail();

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(
		Detail.contains("generated rows 403 candidate 0"),
		"{Detail}"
	);

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");

	assert!(Summary.Passed(), "{Detail}");

	assert_eq!(Boundary::Check::Fn(Root).expect("boundary gate"), Detail);
}

use std::path::Path;

use LibraryMountain::{
	Boundary::{self},
	Generated::Index::Surfaces::SURFACES,
};
