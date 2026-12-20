//! # Mountain::Test::RouteGenerated: generated Route table parity gate
//!
//! ## Contract
//!
//! - `Generated_Route_Rows_Have_A_Matching_Preset`: every Water-emitted `Kind:
//!   "Route"` row (`R1`, `R2`, `R3`, `R42`) matches a Mountain preset's
//!   dimensions (`Shell`/`Workbench`/`ExtensionHost`/`Transport`/`Compile`) and
//!   validates.
//! - `Generated_Profile_Rows_Match_Mountain_PROFILES`: every Water-emitted
//!   `Kind: "Profile"` row maps through `Profile_Route` to the same preset name
//!   and dimensions and validates; every generated profile name exists in
//!   `Route::PROFILES`.
//! - `Generated_Overlay_Rows_Match_Mountain_OVERLAYS`: every Water-emitted
//!   `Kind: "Overlay"` row exists in `Route::OVERLAYS`; `Route: "Unchanged"`
//!   rows imply `None` (tier-only), mapped rows imply the same preset and
//!   dimensions.
//! - `Generated_Valid_Combinations_Pass_Mountain_Validate`: every Water-emitted
//!   valid combination row is accepted by `Route::Validate`.
//! - `Generated_Invariants_Name_A_Field`: every Water-emitted invariant starts
//!   with `Invalid_Route: ` and names one of the five dimension fields; the
//!   table counts stay consistent (`ROUTES.len() == COUNT`).
//! - `MUST` fail on any drift between the generated table and Mountain's
//!   `Route` tables (mechanism: direct equality assertions).
//!
//! ## Limits
//!
//! - The worker host spelling `ExtensionHostWorker` in generated rows maps to
//!   `ExtensionHost::Enum::WebWorker` (the matrix lists `ExtensionHostWorker`
//!   as a Rest compile flavour and `WebWorker` is the Mountain enum name); the
//!   gate asserts the compile flavour still contains `ExtensionHostWorker`.
//! - Requires `Water_Generated` (default features); with
//!   `--no-default-features` this target compiles to an empty test binary.
//! - Does not re-run Water's invariant generator; it checks the emitted
//!   invariants and rows.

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

use Mountain::{
	Generated::Index::Route::{COUNT, INVARIANTS, ROUTES, Row},
	Route::{
		self,
		ExtensionHost,
		Overlay_Route,
		Preset,
		Profile_Route,
		Shell,
		Struct,
		Transport,
		Validate,
		Workbench,
	},
};

/// Parses one generated row into a Mountain `Route::Struct`.
///
/// Returns `Err` naming the field for an unknown dimension spelling.
fn Struct_Of(Row:&Row, Name:&str) -> Result<Struct, String> {
	let Shell_Value = Shell::From_Str(Row.Shell)
		.ok_or_else(|| format!("{}: unknown Shell {}", Row.ID, Row.Shell))?;

	let Workbench_Value =
		Workbench::From_Str(Row.Workbench).ok_or_else(|| {
			format!("{}: unknown Workbench {}", Row.ID, Row.Workbench)
		})?;

	let ExtensionHost_Value = match Row.ExtensionHost {
		"ExtensionHostWorker" => ExtensionHost::Enum::WebWorker,

		Other => {
			ExtensionHost::From_Str(Other).ok_or_else(|| {
				format!("{}: unknown ExtensionHost {}", Row.ID, Other)
			})?
		},
	};

	let Transport_Value =
		Transport::From_Str(Row.Transport).ok_or_else(|| {
			format!("{}: unknown Transport {}", Row.ID, Row.Transport)
		})?;

	let Compile:Vec<String> = Row
		.Compile
		.split(',')
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect();

	Ok(Struct {
		Route:Name.to_string(),

		Shell:Shell_Value,

		Workbench:Workbench_Value,

		ExtensionHost:ExtensionHost_Value,

		Transport:Transport_Value,

		Compile,
	})
}

/// Whether two records carry the same dimensions.
fn Same_Dims(Left:&Struct, Right:&Struct) -> bool {
	Left.Shell == Right.Shell
		&& Left.Workbench == Right.Workbench
		&& Left.ExtensionHost == Right.ExtensionHost
		&& Left.Transport == Right.Transport
		&& Left.Compile == Right.Compile
}

#[test]
fn Generated_Route_Rows_Have_A_Matching_Preset() {
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Route") {
		Seen += 1;

		let Generated =
			Struct_Of(Row, Row.Route).unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Validate(&Generated),
			Ok(()),
			"generated route {} must validate",
			Row.ID
		);

		let Matching = Route::PRESETS.iter().any(|Preset_Row| {
			Preset(Preset_Row.0)
				.is_some_and(|Mountain| Same_Dims(&Mountain, &Generated))
		});

		assert!(
			Matching,
			"generated route {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a Mountain preset",
			Row.ID,
			Generated.Shell,
			Generated.Workbench,
			Generated.ExtensionHost,
			Generated.Transport,
			Generated.Compile
		);
	}

	assert!(Seen > 0, "generated table must contain Route rows");
}

#[test]
fn Generated_Profile_Rows_Match_Mountain_PROFILES() {
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Profile") {
		Seen += 1;

		let Profile = Row.ID.strip_prefix("Profile/").unwrap_or(Row.ID);

		let Generated = Struct_Of(Row, &Row.Route)
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Validate(&Generated),
			Ok(()),
			"generated profile {} must validate",
			Row.ID
		);

		let Mountain = Profile_Route(Profile).unwrap_or_else(|| {
			panic!("profile {} must be preserved in Mountain PROFILES", Profile)
		});

		assert_eq!(
			Mountain.Route, Row.Route,
			"profile {} must map to preset {}",
			Profile, Row.Route
		);

		assert!(
			Same_Dims(&Mountain, &Generated),
			"profile {} dims drifted: Mountain={:?} generated={:?}",
			Profile,
			Mountain,
			Generated
		);
	}

	assert_eq!(
		Seen,
		ROUTES.iter().filter(|Row| Row.Kind == "Profile").count(),
		"profile count"
	);

	assert!(Seen >= 35, "generated table must contain the profile rows");
}

#[test]
fn Generated_Overlay_Rows_Match_Mountain_OVERLAYS() {
	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Overlay") {
		let Overlay = Row.ID.strip_prefix("Overlay/").unwrap_or(Row.ID);

		assert!(
			Route::OVERLAYS.iter().any(|Known| Known.0 == Overlay),
			"overlay {} must be preserved in Mountain OVERLAYS",
			Overlay
		);

		if Row.Route == "Unchanged" {
			assert!(
				Overlay_Route(Overlay).is_none(),
				"tier-only overlay {} must leave the route unchanged",
				Overlay
			);

			continue;
		}

		let Mountain = Overlay_Route(Overlay).unwrap_or_else(|| {
			panic!("overlay {} must map to a preset", Overlay)
		});

		assert_eq!(
			Mountain.Route, Row.Route,
			"overlay {} must map to preset {}",
			Overlay, Row.Route
		);

		let Generated = Struct_Of(Row, &Row.Route)
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert!(
			Same_Dims(&Mountain, &Generated),
			"overlay {} dims drifted: Mountain={:?} generated={:?}",
			Overlay,
			Mountain,
			Generated
		);
	}
}

#[test]
fn Generated_Valid_Combinations_Pass_Mountain_Validate() {
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Combination") {
		assert_eq!(Row.Status, "Valid", "combination {} status", Row.ID);

		Seen += 1;

		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		if Row.ExtensionHost == "ExtensionHostWorker" {
			assert!(
				Generated
					.Compile
					.iter()
					.any(|Item| Item == "ExtensionHostWorker"),
				"{}: ExtensionHostWorker requires the ExtensionHostWorker compile flavour",
				Row.ID
			);
		}

		assert_eq!(
			Validate(&Generated),
			Ok(()),
			"valid generated combination {} must be accepted by Mountain::Route::Validate",
			Row.ID
		);
	}

	assert!(Seen > 0, "generated table must contain combination rows");
}

#[test]
fn Generated_Invariants_Name_A_Field() {
	let Fields =
		["Shell=", "Workbench=", "ExtensionHost=", "Transport=", "Compile="];

	assert!(INVARIANTS.len() > 0, "generated invariants must not be empty");

	for Invariant in INVARIANTS {
		let Rest =
			Invariant.strip_prefix("Invalid_Route: ").unwrap_or_else(|| {
				panic!("invariant must start with Invalid_Route: {Invariant}")
			});

		assert!(
			Fields.iter().any(|Field| Rest.starts_with(Field)),
			"invariant must name a dimension field: {Invariant}"
		);
	}

	assert_eq!(ROUTES.len(), COUNT, "ROUTES.len() must equal generated COUNT");
}
