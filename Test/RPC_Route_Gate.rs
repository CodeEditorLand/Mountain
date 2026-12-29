//! # LibraryMountain::Test::RPC_Route_Gate: generated RPC route gate tests
//!
//! ## Contract
//!
//! - `Route_Gate_Passes_When_Tables_Resolve_Gaps_Are_Explicit`: proves
//!   `Gate::Verification::Evaluate::Fn` passes when every dispatch row resolves,
//!   all 3 expected gap shapes are explicit and `Silent == 0`.
//! - `Route_Gate_Fails_On_Unresolved_Dispatch`: proves an unresolved dispatch
//!   row fails with its `Shape/Method` recorded.
//! - `Route_Gate_Fails_On_Missing_Gap_Shape`: proves a missing expected gap
//!   shape fails with the shape surface recorded.
//! - `Route_Gate_Fails_On_Silent_Null`: proves `Silent != 0` fails.
//! - `Current_Generated_Artifacts_Pass_The_Route_Gate`: proves the production
//!   gate passes over the checked-in Maintain Codegen Protocol and Surface
//!   tables (565/565 dispatch rows resolved, 3/3 explicit gap shapes, 375
//!   `Passthrough` rows, `Silent == 0`) and `Check` returns the `Report`
//!   detail.
//! - `MUST` fail when the route gate silently accepts unresolved dispatch,
//!   missing gap shapes or silent nulls (mechanism: `assert!`/`assert_eq!`).
//!
//! ## Limits
//!
//! - Fixture tests use synthetic rows; the production tests read the compiled
//!   `Configuration/Generated/Surface/RPC.rs` and `Surfaces.rs` tables written
//!   by Maintain Codegen Protocol and Maintain Codegen Surface.
//! - Requires `Surface_Generated`; compiled out of the default feature set.

#![cfg(feature = "Surface_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "RPC_Route_Gate/Gate.rs"]
pub mod Gate;

#[path = "RPC_Route_Gate/Support.rs"]
mod Support;
