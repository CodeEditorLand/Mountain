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
//!   `Common::Domain::Route::Profiles::Const`.
//! - `Generated_Overlay_Rows_Match_Mountain_OVERLAYS`: every Water-emitted
//!   `Kind: "Overlay"` row exists in `Common::Domain::Route::Overlays::Const`;
//!   `Route: "Unchanged"` rows imply `None` (tier-only), mapped rows imply the
//!   same preset and dimensions.
//! - `Derived_Profile_Table_Equals_Generated_Route_Rows`: the profile -> preset
//!   table derived from the generated `Kind: "Profile"` rows equals
//!   `Common::Domain::Route::Profiles::Const` exactly (39 rows).
//! - `Derived_Overlay_Table_Equals_Generated_Route_Rows`: the overlay ->
//!   implied preset table derived from the generated `Kind: "Overlay"` rows
//!   equals `Common::Domain::Route::Overlays::Const` exactly (13 rows).
//! - `Preset_Dimensions_Match_Generated_Route_Rows_Or_Finer_Workbench`: every
//!   preset's dimensions match a generated `ROUTES` row; the 20 presets whose
//!   workbench is a core value match a `Kind: "Combination"` row, while the 3
//!   finer-workbench presets (`Embedded`, `Minimal`, `Remote`) stay outside the
//!   Combination grid and match generated `Profile` rows.
//! - `Route_Table_Pins_Are_23_39_13`: the public route-table pins stay `23`
//!   presets, `39` profiles and `13` overlays.
//! - `Generated_Valid_Combinations_Pass_Mountain_Validate`: every Water-emitted
//!   valid combination row is accepted by `Route::Resolution::Validate::Fn`.
//! - `Generated_VinegRPC_Combinations_Are_Present`: the generated table carries
//!   the `12` Tauri `VinegRPC` combinations (`Static`/`Bundled`/`Sky` x four
//!   extension hosts), and no `VinegRPC` row uses another shell or workbench.
//! - `Generated_VinegRPCWeb_Combinations_Are_Present`: the generated table
//!   carries the `24` `VinegRPCWeb` combinations (`Tauri` and `Browser` x
//!   `Static`/`Bundled`/`Sky` x four extension hosts).
//! - `Four_Way_Validation_Parity_On_Generated_Combinations`: every generated
//!   valid combination is accepted by Mountain `Validate` and the Vine, Wind
//!   and Cocoon records carry the matching `VinegRPCWeb` vocabulary/validation.
//! - `Generated_Invariants_Name_A_Field`: every Water-emitted invariant starts
//!   with `Invalid_Route: ` and names one of the five dimension fields; the
//!   table counts stay consistent (`ROUTES.len() == COUNT`).
//! - `Mountain_Validate_Accepts_Exactly_The_120_Valid_Grid_Combinations`:
//!   enumerates the full 4x6x5x9 grid with Water's compile rule and asserts
//!   Mountain accepts the 120 generated valid combinations and refuses the 960
//!   invalid ones.
//! - `Invalid_Grid_Combinations_Report_A_Field_Diagnostic`: every refused grid
//!   combination returns `Invalid_Route: <Field>=<value>: <reason>` naming one
//!   of `Shell`, `Workbench`, `ExtensionHost`, `Transport` or `Compile`.
//! - `Generated_gRPC_Combinations_Require_RouteCocoon`: every generated
//!   `VinegRPC`/`VinegRPCWeb` combination (12 + 24) requires the `RouteCocoon`
//!   feature.
//! - `MUST` fail on any drift between the generated table and Mountain's
//!   `Route` tables (mechanism: direct equality assertions).
//!
//! ## Limits
//!
//! - The worker host spelling `ExtensionHostWorker` in generated rows maps to
//!   `ExtensionHost::Enum::Enum::WebWorker` (the matrix lists
//!   `ExtensionHostWorker` as a Rest compile flavour and `WebWorker` is the
//!   Mountain enum name); the gate asserts the compile flavour still contains
//!   `ExtensionHostWorker`.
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

#[path = "RouteGenerated/Derived.rs"]
pub mod Derived;

#[path = "RouteGenerated/Generated.rs"]
pub mod Generated;

#[path = "RouteGenerated/Grid.rs"]
pub mod Grid;

#[path = "RouteGenerated/Table.rs"]
pub mod Table;

#[path = "RouteGenerated/Support.rs"]
mod Support;
