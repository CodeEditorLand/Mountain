//! # Mountain::Test::RPC_Route_Gate: generated RPC route gate tests
//!
//! ## Contract
//!
//! - `Route_Gate_Passes_When_Tables_Resolve_Gaps_Are_Explicit_And_Passthrough_Is_Classified`:
//!   proves `Gate::Evaluate` passes when every dispatch row resolves, all 3
//!   expected gap shapes are explicit, every `Passthrough` row is classified
//!   and `Silent == 0`.
//! - `Route_Gate_Fails_On_Unresolved_Dispatch`: proves an unresolved dispatch
//!   row fails with its `Shape/Method` recorded.
//! - `Route_Gate_Fails_On_Missing_Gap_Shape`: proves a missing expected gap
//!   shape fails with the shape surface recorded.
//! - `Route_Gate_Fails_On_Unclassified_Passthrough`: proves unclassified
//!   `Passthrough` rows fail and the summary reports the exact count.
//! - `Route_Gate_Fails_On_Silent_Null`: proves `Silent != 0` fails.
//! - `Route_Gate_Passes_When_All_Passthrough_Rows_Are_Classified`: proves the
//!   production gate passes over the real generated tables when a temporary
//!   ledger classifies all 373 `Passthrough` rows.
//! - `Current_Generated_Artifacts_Pass_Route_Gate`: proves the current
//!   checked-in artifacts report 545/545 dispatch rows resolved, 3/3 explicit
//!   gap shapes, 373/373 classified `Passthrough` rows, `Silent == 0`, and
//!   that `Gate::Check` returns that exact detail.
//! - `MUST` fail when the route gate silently accepts unresolved dispatch,
//!   missing gap shapes, unclassified `Passthrough` or silent nulls
//!   (mechanism: `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Fixture tests use synthetic rows; the production tests read the compiled
//!   `Configuration/Generated/RPC.rs` and `Surfaces.rs` tables and copy
//!   `DispatchMatch.rs` only into a temporary classification directory.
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

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use serde_json::{Value, json};

use Mountain::{
	Generated::{
		Index::Surfaces::{Row as Surface_Row, SURFACES},
		RPC::{Dispatch as Dispatch_Row, Gap},
	},
	RPC::Gate::{self, Input, Lookup, Summary},
};

/// Fixture lookup with switchable failure modes.
struct Fixture_Lookup {
	Resolve_Dispatch:bool,

	Resolve_Gap:bool,

	Fail_Surface:Option<&'static str>,
}

impl Lookup for Fixture_Lookup {
	fn Resolves_Dispatch(&self, Row:&Dispatch_Row) -> bool {
		self.Resolve_Dispatch && self.Fail_Surface != Some(Row.Surface)
	}

	fn Resolves_Gap(&self, _Row:&Gap) -> bool {
		self.Resolve_Gap
	}
}

/// One synthetic dispatch row.
fn Dispatch_Fn(Surface:&'static str, Shape:&'static str, Method:&'static str) -> Dispatch_Row {
	Dispatch_Row { Surface, Shape, Method }
}

/// The 3 expected explicit gap rows.
fn Gap_Fn() -> Vec<Gap> {
	Gate::EXPECTED_GAPS
		.iter()
		.map(|&(Surface, Shape)| Gap {
			Surface,

			Shape,

			Reason:"EmptyShapeMethods",
		})
		.collect()
}

/// One synthetic surface row.
fn Surface_Fn(Surface:&'static str, Provider:&'static str) -> Surface_Row {
	Surface_Row {
		Surface,

		Tile:"",

		Match:"exact",

		Provider,

		State:"Generated",
	}
}

/// Fixture input with every condition green.
fn Fixture_Input<'a>(
	Dispatch:&'a [Dispatch_Row],
	Gaps:&'a [Gap],
	Surfaces:&'a [Surface_Row],
	Classified:&'a BTreeSet<String>,
) -> Input<'a> {
	Input {
		Dispatch,

		Dispatch_Expected:Dispatch.len(),

		Gaps,

		Surfaces,

		Classified,

		Silent:0,
	}
}

/// Builds a temporary root unique to `Name`.
fn Temp_Root(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir()
		.join(format!("MountainRouteGate-{}-{Name}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	Root
}

/// Proves the gate passes when all four route conditions hold.
#[test]
fn Route_Gate_Passes_When_Tables_Resolve_Gaps_Are_Explicit_And_Passthrough_Is_Classified() {
	let Dispatch = [
		Dispatch_Fn(
			"ExtHostRPC/MainThreadAlphaShape/$a",
			"MainThreadAlphaShape",
			"$a",
		),
		Dispatch_Fn(
			"ExtHostRPC/MainThreadBetaShape/$b",
			"MainThreadBetaShape",
			"$b",
		),
	];

	let Gaps = Gap_Fn();

	let Surfaces = [
		Surface_Fn("VSCodeAPI/alpha", "Native"),
		Surface_Fn("VSCodeAPI/beta", "Passthrough"),
	];

	let mut Classified = BTreeSet::new();

	Classified.insert("VSCodeAPI/beta".to_string());

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,
		&Fixture_Lookup { Resolve_Dispatch:true, Resolve_Gap:true, Fail_Surface:None },
	);

	assert!(Summary.Passed(), "{}", Summary.Detail());

	assert_eq!(Summary.Dispatch_Total, 2);

	assert_eq!(Summary.Dispatch_Resolved, 2);

	assert_eq!(Summary.Gap_Total, 3);

	assert_eq!(Summary.Gap_Expected, 3);

	assert_eq!(Summary.Passthrough_Total, 1);

	assert_eq!(Summary.Passthrough_Classified, 1);

	assert_eq!(Summary.Silent, 0);
}

/// Proves an unresolved dispatch row fails and is named.
#[test]
fn Route_Gate_Fails_On_Unresolved_Dispatch() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Surfaces = [Surface_Fn("VSCodeAPI/alpha", "Native")];

	let Classified = BTreeSet::new();

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,
		&Fixture_Lookup {
			Resolve_Dispatch:false,

			Resolve_Gap:true,

			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Dispatch_Unresolved, vec!["MainThreadAlphaShape/$a"]);

	assert!(Summary.Detail().contains("unresolved 1"), "{}", Summary.Detail());
}

/// Proves a missing expected gap shape fails and is named.
#[test]
fn Route_Gate_Fails_On_Missing_Gap_Shape() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Gaps:Vec<Gap> = Gaps
		.into_iter()
		.filter(|Row| Row.Shape != "MainThreadThemingShape")
		.collect();

	let Surfaces = [Surface_Fn("VSCodeAPI/alpha", "Native")];

	let Classified = BTreeSet::new();

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,
		&Fixture_Lookup { Resolve_Dispatch:true, Resolve_Gap:true, Fail_Surface:None },
	);

	assert!(!Summary.Passed());

	assert_eq!(
		Summary.Gap_Missing,
		vec!["ExtHostRPC/MainThreadThemingShape"]
	);

	assert!(Summary.Detail().contains("missing 1"), "{}", Summary.Detail());
}

/// Proves unclassified `Passthrough` rows fail with the exact count.
#[test]
fn Route_Gate_Fails_On_Unclassified_Passthrough() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Surfaces = [
		Surface_Fn("VSCodeAPI/alpha", "Passthrough"),
		Surface_Fn("VSCodeAPI/beta", "Passthrough"),
	];

	let mut Classified = BTreeSet::new();

	Classified.insert("VSCodeAPI/alpha".to_string());

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,
		&Fixture_Lookup { Resolve_Dispatch:true, Resolve_Gap:true, Fail_Surface:None },
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Passthrough_Total, 2);

	assert_eq!(Summary.Passthrough_Classified, 1);

	assert_eq!(Summary.Passthrough_Unclassified, vec!["VSCodeAPI/beta"]);

	assert!(Summary.Detail().contains("unclassified 1"), "{}", Summary.Detail());
}

/// Proves a silent null count fails the gate.
#[test]
fn Route_Gate_Fails_On_Silent_Null() {
	let Dispatch = [Dispatch_Fn(
		"ExtHostRPC/MainThreadAlphaShape/$a",
		"MainThreadAlphaShape",
		"$a",
	)];

	let Gaps = Gap_Fn();

	let Surfaces = [Surface_Fn("VSCodeAPI/alpha", "Native")];

	let Classified = BTreeSet::new();

	let Input = Input {
		Dispatch:&Dispatch,

		Dispatch_Expected:1,

		Gaps:&Gaps,

		Surfaces:&Surfaces,

		Classified:&Classified,

		Silent:1,
	};

	let Summary = Gate::Evaluate(
		&Input,
		&Fixture_Lookup { Resolve_Dispatch:true, Resolve_Gap:true, Fail_Surface:None },
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Silent, 1);

	assert!(Summary.Detail().contains("silent 1"), "{}", Summary.Detail());
}

/// Proves the production gate passes over the real generated tables once
/// every `Passthrough` row is classified.
#[test]
fn Route_Gate_Passes_When_All_Passthrough_Rows_Are_Classified() {
	let Root = Temp_Root("pass");

	let Configuration = Root.join("Configuration");

	let Dispatch_Dir = Configuration
		.join("Source")
		.join("IPC")
		.join("WindServiceHandlers");

	std::fs::create_dir_all(&Dispatch_Dir).expect("create temp dispatch dir");

	let Actual = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source")
		.join("IPC")
		.join("WindServiceHandlers")
		.join("DispatchMatch.rs");

	std::fs::copy(&Actual, Dispatch_Dir.join("DispatchMatch.rs"))
		.expect("copy DispatchMatch.rs");

	let mut Classified = serde_json::Map::new();

	for Row in SURFACES.iter().filter(|Row| Row.Provider == "Passthrough") {
		Classified.insert(
			Row.Surface.to_string(),

			Value::String("classified for route gate test".to_string()),
		);
	}

	let Count = Classified.len();

	std::fs::write(
		Configuration.join("Classification.json"),
		serde_json::to_string(&json!({ "classified": Classified })).expect("ledger JSON"),
	)
	.expect("write ledger");

	let Summary = Gate::Report(&Root).expect("report");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	assert_eq!(Summary.Dispatch_Total, 545);

	assert_eq!(Summary.Dispatch_Resolved, 545);

	assert_eq!(Summary.Gap_Total, 3);

	assert_eq!(Summary.Passthrough_Total, Count);

	assert_eq!(Summary.Passthrough_Classified, Count);

	assert_eq!(Summary.Silent, 0);

	let Detail = Gate::Check(&Root).expect("gate passes");

	assert!(Detail.contains("dispatch 545/545 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	let _ = std::fs::remove_dir_all(&Root);
}

/// Proves the checked-in artifacts classify every `Passthrough` row and pass
/// the route gate.
#[test]
fn Current_Generated_Artifacts_Pass_Route_Gate() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary:Summary = Gate::Report(Root).expect("report");

	assert_eq!(Summary.Dispatch_Total, 545, "dispatch rows");

	assert_eq!(Summary.Dispatch_Resolved, 545, "resolved dispatch rows");

	assert!(Summary.Dispatch_Unresolved.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Gap_Total, 3, "gap rows");

	assert_eq!(Summary.Gap_Expected, 3, "expected gap shapes");

	assert!(Summary.Gap_Missing.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Passthrough_Total, 373, "Passthrough rows");

	assert_eq!(Summary.Passthrough_Classified, 373, "classified Passthrough rows");

	assert!(Summary.Passthrough_Unclassified.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Silent, 0, "silent nulls in DispatchMatch.rs");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	let Detail = Summary.Detail();

	assert!(Detail.contains("dispatch 545/545 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	assert!(Detail.contains("passthrough 373/373 classified"), "{Detail}");

	assert!(Detail.contains("silent 0"), "{Detail}");

	let Check_Detail = Gate::Check(Root).expect("current gate must pass");

	assert_eq!(Check_Detail, Detail, "Check detail equals Report detail");
}
