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
//!   Water route partition classifies all 374 `Passthrough` rows.
//! - `Current_Generated_Artifacts_Track_The_Route_Partition`: proves the
//!   checked-in artifacts report 565/565 dispatch rows resolved, 3/3 explicit
//!   gap shapes and `Silent == 0`, and that the gate's unclassified
//!   `Passthrough` set equals the rows the Water route partition does not
//!   classify (`Passed()` iff that set is empty).
//! - `MUST` fail when the route gate silently accepts unresolved dispatch,
//!   missing gap shapes, unclassified `Passthrough` or silent nulls (mechanism:
//!   `assert!`/`assert_eq!`).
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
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

	fn Resolves_Gap(&self, _Row:&Gap) -> bool { self.Resolve_Gap }
}

/// One synthetic dispatch row.
fn Dispatch_Fn(
	Surface:&'static str,
	Shape:&'static str,
	Method:&'static str,
) -> Dispatch_Row {
	Dispatch_Row { Surface, Shape, Method }
}

/// The 3 expected explicit gap rows.
fn Gap_Fn() -> Vec<Gap> {
	Gate::EXPECTED_GAPS
		.iter()
		.map(|&(Surface, Shape)| {
			Gap { Surface, Shape, Reason:"EmptyShapeMethods" }
		})
		.collect()
}

/// One synthetic surface row.
fn Surface_Fn(Surface:&'static str, Provider:&'static str) -> Surface_Row {
	Surface_Row { Surface, Tile:"", Match:"exact", Provider, State:"Generated" }
}

/// Fixture input with every condition green.
fn Fixture_Input<'a>(
	Dispatch:&'a [Dispatch_Row],
	Gaps:&'a [Gap],
	Surfaces:&'a [Surface_Row],
	Classified:&'a BBTreeSet<String>,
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
fn Route_Gate_Passes_When_Tables_Resolve_Gaps_Are_Explicit_And_Passthrough_Is_Classified()
 {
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

	let mut Classified = BBTreeSet::new();

	Classified.insert("VSCodeAPI/beta".to_string());

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,

		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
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

	let Classified = BBTreeSet::new();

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

	let Classified = BBTreeSet::new();

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,

		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Gap_Missing, vec!["ExtHostRPC/MainThreadThemingShape"]);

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

	let mut Classified = BBTreeSet::new();

	Classified.insert("VSCodeAPI/alpha".to_string());

	let Input = Fixture_Input(&Dispatch, &Gaps, &Surfaces, &Classified);

	let Summary = Gate::Evaluate(
		&Input,

		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Passthrough_Total, 2);

	assert_eq!(Summary.Passthrough_Classified, 1);

	assert_eq!(Summary.Passthrough_Unclassified, vec!["VSCodeAPI/beta"]);

	assert!(
		Summary.Detail().contains("unclassified 1"),

		"{}",

		Summary.Detail()
	);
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

	let Classified = BBTreeSet::new();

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

		&Fixture_Lookup {
			Resolve_Dispatch:true,
			Resolve_Gap:true,
			Fail_Surface:None,
		},
	);

	assert!(!Summary.Passed());

	assert_eq!(Summary.Silent, 1);

	assert!(Summary.Detail().contains("silent 1"), "{}", Summary.Detail());
}

/// Writes a minimal Water `Coverage.json` route partition.
fn Write_Route(WaterDir:&Path, Classified:&[&str], Gap:&[&str]) {

	std::fs::create_dir_all(WaterDir).expect("create water dir");

	let Value = json!({
		"route": {
			"control": [],
			"gap": Gap,
			"observed": Classified,
			"policySkipped": [],
			"unobservable": [],
		}
	});

	std::fs::write(
		WaterDir.join("Coverage.json"),

		serde_json::to_string(&Value).expect("route JSON"),
	)
	.expect("write route partition");
}

/// Proves the production gate passes over the real generated tables once the
/// Water route partition classifies every `Passthrough` row.
#[test]
fn Route_Gate_Passes_When_All_Passthrough_Rows_Are_Classified() {

	let Root = Temp_Root("pass");

	let Water = Temp_Root("pass-water");

	let Configuration = Root.join("Configuration");

	let Dispatch_Dir =
		Configuration.join("Source").join("IPC").join("WindServiceHandlers");

	std::fs::create_dir_all(&Dispatch_Dir).expect("create temp dispatch dir");

	let Actual = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source")
		.join("IPC")
		.join("WindServiceHandlers")
		.join("DispatchMatch.rs");

	std::fs::copy(&Actual, Dispatch_Dir.join("DispatchMatch.rs"))
		.expect("copy DispatchMatch.rs");

	let Classified:Vec<&str> = SURFACES
		.iter()
		.filter(|Row| Row.Provider == "Passthrough")
		.map(|Row| Row.Surface)
		.collect();

	let Count = Classified.len();

	Write_Route(&Water, &Classified, &[]);

	let Summary = Gate::Report(&Root, &Water).expect("report");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	assert_eq!(Summary.Dispatch_Total, 565);

	assert_eq!(Summary.Dispatch_Resolved, 565);

	assert_eq!(Summary.Gap_Total, 3);

	assert_eq!(Summary.Passthrough_Total, Count);

	assert_eq!(Summary.Passthrough_Classified, Count);

	assert_eq!(Summary.Silent, 0);

	let Detail = Gate::Check(&Root, &Water).expect("gate passes");

	assert!(Detail.contains("dispatch 565/565 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Water);
}

/// Proves the checked-in artifacts track the Water route partition: the
/// `Passthrough` rows the gate reports unclassified are exactly the rows the
/// route partition does not classify, and the gate passes iff that set is
/// empty.
#[test]
fn Current_Generated_Artifacts_Track_The_Route_Partition() {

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

	let Summary:Summary = Gate::Report(Root, &Water).expect("report");

	assert_eq!(Summary.Dispatch_Total, 565, "dispatch rows");

	assert_eq!(Summary.Dispatch_Resolved, 565, "resolved dispatch rows");

	assert!(Summary.Dispatch_Unresolved.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Gap_Total, 3, "gap rows");

	assert_eq!(Summary.Gap_Expected, 3, "expected gap shapes");

	assert!(Summary.Gap_Missing.is_empty(), "{Summary:?}");

	assert_eq!(Summary.Passthrough_Total, 374, "Passthrough rows");

	assert_eq!(
		Summary.Passthrough_Unclassified, Expected,

		"unclassified Passthrough rows"
	);

	assert_eq!(
		Summary.Passthrough_Classified,

		374 - Expected.len(),

		"classified Passthrough rows"
	);

	assert_eq!(Summary.Silent, 0, "silent nulls in Configuration/Source");

	let Detail = Summary.Detail();

	assert!(Detail.contains("dispatch 565/565 resolved"), "{Detail}");

	assert!(Detail.contains("gaps 3/3 explicit"), "{Detail}");

	assert!(
		Detail.contains(&format!("unclassified {}", Expected.len())),

		"{Detail}"
	);

	assert!(Detail.contains("silent 0"), "{Detail}");

	if Expected.is_empty() {
		assert!(Summary.Passed(), "{Detail}");

		let Check_Detail = Gate::Check(Root, &Water).expect("gate passes");

		assert_eq!(Check_Detail, Detail, "Check detail equals Report detail");
	} else {
		assert!(!Summary.Passed(), "{Detail}");

		let Refusal = Gate::Check(Root, &Water).expect_err("gate refuses");

		assert!(Refusal.contains("mountain_route refused"), "{Refusal}");

		assert!(
			Refusal.contains(&format!("unclassified {}", Expected.len())),

			"{Refusal}"
		);
	}
}
