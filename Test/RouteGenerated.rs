//! # LibraryMountain::Test::RouteGenerated: generated Route table parity gate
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
//! - `Derived_Profile_Table_Equals_Generated_Route_Rows`: the profile -> preset
//!   table derived from the generated `Kind: "Profile"` rows equals
//!   `Route::PROFILES` exactly (39 rows).
//! - `Derived_Overlay_Table_Equals_Generated_Route_Rows`: the overlay ->
//!   implied preset table derived from the generated `Kind: "Overlay"` rows
//!   equals `Route::OVERLAYS` exactly (13 rows).
//! - `Preset_Dimensions_Match_Generated_Route_Rows_Or_Finer_Workbench`: every
//!   preset's dimensions match a generated `ROUTES` row; the 20 presets whose
//!   workbench is a core value match a `Kind: "Combination"` row, while the 3
//!   finer-workbench presets (`Embedded`, `Minimal`, `Remote`) stay outside the
//!   Combination grid and match generated `Profile` rows.
//! - `Route_Table_Pins_Are_23_39_13`: the public route-table pins stay `23`
//!   presets, `39` profiles and `13` overlays.
//! - `Generated_Valid_Combinations_Pass_Mountain_Validate`: every Water-emitted
//!   valid combination row is accepted by `Route::Validate`.
//! - `Generated_VineGRPC_Combinations_Are_Present`: the generated table carries
//!   the `12` Tauri `VineGRPC` combinations (`Static`/`Bundled`/`Sky` x four
//!   extension hosts), and no `VineGRPC` row uses another shell or workbench.
//! - `Generated_VineGRPCWeb_Combinations_Are_Present`: the generated table
//!   carries the `24` `VineGRPCWeb` combinations (`Tauri` and `Browser` x
//!   `Static`/`Bundled`/`Sky` x four extension hosts).
//! - `Four_Way_Validation_Parity_On_Generated_Combinations`: every generated
//!   valid combination is accepted by Mountain `Validate` and the Vine, Wind
//!   and Cocoon records carry the matching `VineGRPCWeb` vocabulary/validation.
//! - `Generated_Invariants_Name_A_Field`: every Water-emitted invariant starts
//!   with `Invalid_Route: ` and names one of the five dimension fields; the
//!   table counts stay consistent (`ROUTES.len() == COUNT`).
//! - `Mountain_Validate_Accepts_Exactly_The_120_Valid_Grid_Combinations`:
//!   enumerates the full 4x6x5x9 grid with Water's compile rule and asserts
//!   Mountain accepts the 120 generated valid combinations and refuses the 960
//!   invalid ones.
//! - `Generated_Grpc_Combinations_Require_RouteCocoon`: every generated
//!   `VineGRPC`/`VineGRPCWeb` combination (12 + 24) requires the `RouteCocoon`
//!   feature.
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
//! - `PRESETS` stays Mountain-authored: the generated table emits named rows
//!   only for `R1`/`R2`/`R3`/`R42` and its Combination grid omits `Embedded`
//!   and `RemoteWeb`; this gate still pins each generated route/profile/overlay
//!   dimension against the Mountain tables.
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

use LibraryMountain::{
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

		Transport:Transport::From_Str(Row.Transport).ok_or_else(|| {
			format!("{}: unknown Transport {}", Row.ID, Row.Transport)
		})?,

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

		assert!(
			Route::PRESETS.iter().any(|Preset_Row| {
				Preset(Preset_Row.0)
					.is_some_and(|Mountain| Same_Dims(&Mountain, &Generated))
			}),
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

	assert_eq!(Seen, 39, "generated table must contain the 39 profile rows");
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

/// Derives the profile -> preset table from the generated `Kind: "Profile"`
/// rows (the same source `Route::Profile_Route` consumes).
fn Derived_Profiles() -> Vec<(&'static str, &'static str)> {
	ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Profile")
		.map(|Row| {
			(Row.ID.strip_prefix("Profile/").unwrap_or(Row.ID), Row.Route)
		})
		.collect()
}

/// Derives the overlay -> implied preset table from the generated
/// `Kind: "Overlay"` rows (the same source `Route::Overlay_Route` consumes).
fn Derived_Overlays() -> Vec<(&'static str, Option<&'static str>)> {
	ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Overlay")
		.map(|Row| {
			(
				Row.ID.strip_prefix("Overlay/").unwrap_or(Row.ID),
				if Row.Route == "Unchanged" { None } else { Some(Row.Route) },
			)
		})
		.collect()
}

#[test]
fn Derived_Profile_Table_Equals_Generated_Route_Rows() {
	let mut Derived = Derived_Profiles();

	let mut Declared = Route::PROFILES.to_vec();

	assert_eq!(Derived.len(), 39, "39 generated profile rows");

	Derived.sort();

	Declared.sort();

	assert_eq!(
		Derived, Declared,
		"Route::PROFILES must equal the generated Kind: \"Profile\" rows"
	);
}

#[test]
fn Derived_Overlay_Table_Equals_Generated_Route_Rows() {
	let mut Derived = Derived_Overlays();

	let mut Declared = Route::OVERLAYS.to_vec();

	assert_eq!(Derived.len(), 13, "13 generated overlay rows");

	Derived.sort();

	Declared.sort();

	assert_eq!(
		Derived, Declared,
		"Route::OVERLAYS must equal the generated Kind: \"Overlay\" rows"
	);
}

#[test]
fn Preset_Dimensions_Match_Generated_Route_Rows_Or_Finer_Workbench() {
	let mut Matched = 0usize;

	let mut Finer = 0usize;

	for Preset_Row in Route::PRESETS {
		let Mountain = Preset(Preset_Row.0).expect("preset exists");

		let Present = ROUTES.iter().any(|Row| {
			Row.Shell == Shell::As_Str(Mountain.Shell)
				&& Row.Workbench == Workbench::As_Str(Mountain.Workbench)
				&& Row.ExtensionHost
					== ExtensionHost::As_Str(Mountain.ExtensionHost)
				&& Row.Transport == Transport::As_Str(Mountain.Transport)
				&& Row.Compile == Mountain.Compile.join(",")
		});

		assert!(
			Present,
			"preset {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a generated ROUTES row",
			Preset_Row.0,
			Mountain.Shell,
			Mountain.Workbench,
			Mountain.ExtensionHost,
			Mountain.Transport,
			Mountain.Compile
		);

		let Combination =
			ROUTES.iter().filter(|Row| Row.Kind == "Combination").any(|Row| {
				Row.Shell == Shell::As_Str(Mountain.Shell)
					&& Row.Workbench == Workbench::As_Str(Mountain.Workbench)
					&& Row.ExtensionHost
						== ExtensionHost::As_Str(Mountain.ExtensionHost)
					&& Row.Transport == Transport::As_Str(Mountain.Transport)
					&& Row.Compile == Mountain.Compile.join(",")
			});

		if matches!(
			Mountain.Workbench,
			Workbench::Enum::Embedded | Workbench::Enum::RemoteWeb
		) {
			// Water's Combination grid covers the core Workbench values only;
			// Embedded and RemoteWeb appear in generated Profile rows instead.
			Finer += 1;

			continue;
		}

		assert!(
			Combination,
			"preset {} ({:?}/{:?}/{:?}/{:?}/{:?}) must match a generated Combination row",
			Preset_Row.0,
			Mountain.Shell,
			Mountain.Workbench,
			Mountain.ExtensionHost,
			Mountain.Transport,
			Mountain.Compile
		);

		Matched += 1;
	}

	assert_eq!(
		Finer, 3,
		"Embedded/Minimal/Remote are the finer-workbench presets"
	);

	assert_eq!(Matched, 20, "20 presets match generated ROUTES rows");
}

#[test]
fn Route_Table_Pins_Are_23_39_13() {
	assert_eq!(Route::PRESETS.len(), 23, "23 presets");

	assert_eq!(Route::PROFILES.len(), 39, "39 profiles");

	assert_eq!(Route::OVERLAYS.len(), 13, "13 overlays");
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
	assert!(INVARIANTS.len() > 0, "generated invariants must not be empty");

	for Invariant in INVARIANTS {
		assert!(
			[
				"Shell=",
				"Workbench=",
				"ExtensionHost=",
				"Transport=",
				"Compile="
			]
			.iter()
			.any(|Field| {
				Invariant
					.strip_prefix("Invalid_Route: ")
					.unwrap_or_else(|| {
						panic!(
							"invariant must start with Invalid_Route: {Invariant}"
						)
					})
					.starts_with(Field)
			}),
			"invariant must name a dimension field: {Invariant}"
		);
	}

	assert_eq!(ROUTES.len(), COUNT, "ROUTES.len() must equal generated COUNT");
}

#[test]
fn Generated_VineGRPC_Combinations_Are_Present() {
	let mut Seen = 0usize;

	for Row in ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Combination" && Row.Transport == "VineGRPC")
	{
		Seen += 1;

		assert_eq!(Row.Shell, "Tauri", "VineGRPC combination {} shell", Row.ID);

		assert!(
			matches!(Row.Workbench, "Static" | "Bundled" | "Sky"),
			"VineGRPC combination {} workbench {}",
			Row.ID,
			Row.Workbench
		);

		assert!(
			matches!(
				Row.ExtensionHost,
				"CocoonNode" | "GroveWASM" | "WebWorker" | "None"
			),
			"VineGRPC combination {} extension host {}",
			Row.ID,
			Row.ExtensionHost
		);
	}

	assert_eq!(
		Seen, 12,
		"generated table must carry the 12 Tauri VineGRPC combinations"
	);
}

#[test]
fn Generated_VineGRPCWeb_Combinations_Are_Present() {
	let mut Seen = 0usize;

	let mut Tauri = 0usize;

	let mut Browser = 0usize;

	for Row in ROUTES.iter().filter(|Row| {
		Row.Kind == "Combination" && Row.Transport == "VineGRPCWeb"
	}) {
		Seen += 1;

		match Row.Shell {
			"Tauri" => Tauri += 1,

			"Browser" => Browser += 1,

			Other => panic!("VineGRPCWeb combination {} shell {Other}", Row.ID),
		}

		assert!(
			matches!(Row.Workbench, "Static" | "Bundled" | "Sky"),
			"VineGRPCWeb combination {} workbench {}",
			Row.ID,
			Row.Workbench
		);

		assert!(
			matches!(
				Row.ExtensionHost,
				"CocoonNode" | "GroveWASM" | "WebWorker" | "None"
			),
			"VineGRPCWeb combination {} extension host {}",
			Row.ID,
			Row.ExtensionHost
		);
	}

	assert_eq!(
		Seen, 24,
		"generated table must carry 24 VineGRPCWeb combinations"
	);

	assert_eq!(Tauri, 12, "12 Tauri VineGRPCWeb combinations");

	assert_eq!(Browser, 12, "12 Browser VineGRPCWeb combinations");
}

#[test]
fn Four_Way_Validation_Parity_On_Generated_Combinations() {
	let mut Combinations = 0usize;

	for Row in ROUTES.iter().filter(|Row| Row.Kind == "Combination") {
		Combinations += 1;

		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert_eq!(
			Validate(&Generated),
			Ok(()),
			"Mountain must accept generated combination {}",
			Row.ID
		);
	}

	assert_eq!(Combinations, 120, "120 generated valid combinations");

	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	let Vine = std::fs::read_to_string(
		Root.join("../Vine/Configuration/Source/Route.rs"),
	)
	.expect("read Vine Route.rs");

	// Vine has no transport allow-list: `Policy_Of` maps the generated
	// dimensions and only special-cases the `Bridge` transport, and the Vine
	// policy enum keeps its four variants.
	assert!(
		Vine.contains("Record.Transport == \"Bridge\""),
		"Vine Policy_Of must stay transport-neutral for VineGRPCWeb"
	);

	let Policy_Enum = Vine
		.split("pub enum Transport")
		.nth(1)
		.and_then(|Rest| Rest.split('}').next())
		.unwrap_or("");

	assert!(
		!Policy_Enum.contains("VineGRPCWeb"),
		"Vine policy enum must not add a VineGRPCWeb transport variant"
	);

	let Wind = std::fs::read_to_string(
		Root.join("../Wind/Source/Configuration/Route.ts"),
	)
	.expect("read Wind Route.ts");

	assert!(
		Wind.contains("\"VineGRPC\"") && Wind.contains("\"VineGRPCWeb\""),
		"Wind TransportValue must carry VineGRPC and VineGRPCWeb"
	);

	assert!(
		Wind.split("export function ValidateRoute")
			.nth(1)
			.is_some_and(|Rest| Rest.contains("VineGRPCWeb")),
		"Wind ValidateRoute must validate VineGRPCWeb"
	);

	let Cocoon = std::fs::read_to_string(
		Root.join("../Cocoon/Source/Configuration/Route.ts"),
	)
	.expect("read Cocoon Route.ts");

	assert!(
		Cocoon.contains("LandTransport") && Cocoon.contains("RouteFromEnv"),
		"Cocoon RouteFromEnv must parse the LandTransport record value"
	);

	assert!(
		Cocoon.contains("export function PolicyOf")
			&& Cocoon.contains("Record.Transport === \"Bridge\""),
		"Cocoon PolicyOf must stay transport-neutral for VineGRPCWeb"
	);
}

/// The Water combination grid's compile flavours (same rule as
/// `Water/Policy/Source/RouteRecord.rs` `Compile_For`).
fn Compile_For(
	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,
) -> Vec<String> {
	let Text = match Workbench {
		"Server" => "Server",

		"Desktop" => "Desktop",

		"None" => {
			if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker"
			} else {
				"ExtensionHost"
			}
		},

		"Static" | "Bundled" | "Sky" => {
			if ExtensionHost == "None" {
				"Static"
			} else if ExtensionHost == "WebWorker" {
				"Static,ExtensionHostWorker"
			} else if ExtensionHost == "ServerNode" {
				"Server"
			} else if Transport == "TauriChannel" {
				"IPC"
			} else {
				"Static,ExtensionHost"
			}
		},

		_ => "Static",
	};

	Text.split(',')
		.filter(|Item| !Item.is_empty())
		.map(str::to_string)
		.collect()
}

#[test]
fn Mountain_Validate_Accepts_Exactly_The_120_Valid_Grid_Combinations() {
	use std::collections::BTreeSet;

	let Valid:BTreeSet<&str> = ROUTES
		.iter()
		.filter(|Row| Row.Kind == "Combination")
		.map(|Row| Row.ID)
		.collect();

	assert_eq!(Valid.len(), 120, "generated valid combinations");

	let mut Accepted = 0usize;

	let mut Rejected = 0usize;

	for Shell_Text in ["Tauri", "Browser", "Node", "Electron"] {
		for Workbench_Text in
			["Server", "Static", "Bundled", "Sky", "Desktop", "None"]
		{
			for ExtensionHost_Text in
				["ServerNode", "CocoonNode", "GroveWASM", "WebWorker", "None"]
			{
				for Transport_Text in [
					"ServerWS",
					"TauriIPC",
					"TauriChannel",
					"TauriEvents",
					"WebSocketDirect",
					"VineGRPC",
					"VineGRPCWeb",
					"ElectronIPC",
					"None",
				] {
					let ID = format!(
						"Combination/{Shell_Text}/{Workbench_Text}/{ExtensionHost_Text}/{Transport_Text}"
					);

					let Generated = Struct {
						Route:"Combination".to_string(),

						Shell:Shell::From_Str(Shell_Text).expect("shell"),

						Workbench:Workbench::From_Str(Workbench_Text)
							.expect("workbench"),

						ExtensionHost:ExtensionHost::From_Str(
							ExtensionHost_Text,
						)
						.expect("extension host"),

						Transport:Transport::From_Str(Transport_Text)
							.expect("transport"),

						Compile:Compile_For(
							Workbench_Text,
							ExtensionHost_Text,
							Transport_Text,
						),
					};

					if Valid.contains(ID.as_str()) {
						assert_eq!(
							Validate(&Generated),
							Ok(()),
							"valid grid combination {ID} must be accepted"
						);

						Accepted += 1;
					} else {
						assert!(
							Validate(&Generated).is_err(),
							"invalid grid combination {ID} must be refused"
						);

						Rejected += 1;
					}
				}
			}
		}
	}

	assert_eq!(Accepted, 120, "accepted grid combinations");

	assert_eq!(Rejected, 960, "rejected grid combinations");
}

#[test]
fn Generated_Grpc_Combinations_Require_RouteCocoon() {
	let mut Seen = 0usize;

	for Row in ROUTES.iter().filter(|Row| {
		Row.Kind == "Combination"
			&& matches!(Row.Transport, "VineGRPC" | "VineGRPCWeb")
	}) {
		let Generated = Struct_Of(Row, "Combination")
			.unwrap_or_else(|Error| panic!("{Error}"));

		assert!(
			Route::Required_Features(&Generated).contains(&"RouteCocoon"),
			"gRPC combination {} must compile RouteCocoon",
			Row.ID
		);

		Seen += 1;
	}

	assert_eq!(Seen, 36, "12 VineGRPC + 24 VineGRPCWeb combinations");
}
