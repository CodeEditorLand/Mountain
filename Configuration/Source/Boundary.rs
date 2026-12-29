//! # LibraryMountain::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - `Constants::Forbidden_Tokens::Const`: research/driver artifacts that must
//!   never be read by the product plane (`Keys.json`, `Keys.rs`, `Research/`,
//!   `Policy.json`, `Schema.json`, `Dictionary.json`, `Protocol.json`,
//!   `Shortcuts.json`).
//! - `Constants::Forbidden_Deps::Const`: research/driver crates the product
//!   build must never depend on (`Water`, `Schema`, `Policy`, `Extension`,
//!   `Harness`, `Oracle`, `Shock`, `Coverage`, `Parity`, `Reverse`, `Flow`,
//!   `Addon`, `Script`, `Compile`, `Keys`, `Research`, `Driver`).
//! - `Scan::Scan_Text::Fn(Text) -> Vec<(usize, &'static str)>`: line-numbered
//!   hits of a forbidden token in code lines; `//` comments are not facts.
//! - `Scan::Deps_Of::Fn(Manifest) -> Vec<String>`: forbidden dependency names
//!   declared under `[dependencies]`, `[build-dependencies]` or
//!   `[dev-dependencies]`.
//! - `Scan::Facades_Of::Fn(Text) -> Vec<(usize, String)>`: `pub use` facade
//!   lines found in product source (borrowed from `Maintain::Boundary`); a
//!   facade crossing a plane is refused.
//! - `Report::Fn(MountainRoot, WaterDir) -> Result<Summary::Struct, String>`:
//!   scans `Configuration/Source`, `Configuration/Override/Surface`,
//!   `Configuration/Generated/Surface`, `Configuration/Generated/Rest` and
//!   `Configuration/Build.rs` for forbidden references, `Keys`/`Research`
//!   files, forbidden dependencies, local classification ledgers
//!   (`Configuration/Classification.json`, `Configuration/RouteState.json`),
//!   `pub use` facades, the generated row counts, the passthrough rows the
//!   Water route partition does not classify, the `RouteState.json` switch
//!   (`schema`, `states.ProductTile`, `states.Corroborated`) and the
//!   silent-null scan, and checks that `README.md` declares the Product plane.
//! - `Summary::Struct::Passed` / `Summary::Struct::Detail`: the pass predicate
//!   and the deterministic detail line (see `Summary`).
//! - `Check::Fn(MountainRoot, WaterDir) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a source key to decide: the only external inputs are the
//!   Water route partition (`Coverage.json` `route`) and the switch ledger
//!   (`RouteState.json`).
//!
//! ## Limits
//!
//! - `Generated_Candidate_Rows` counts every `State: "Generated"` row in
//!   `Configuration/Generated/Surface/Surfaces.rs`; after product-only `Emit`
//!   every row is `State: "ProductTile"`, so the count is 0.
//!   `Unpromoted_Generated_Rows` counts every generated surface row whose
//!   surface is not in `states.ProductTile` of `RouteState.json` (missing
//!   ledger = zero product tiles). Both refuse until `Emit` emits only
//!   `ProductTile` rows.
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Only compiled with `Surface_Generated` (generated row table and route gate).
//!
//! ## Hierarchy
//!
//! - `Constants`: the forbidden token/dependency tables.
//! - `Summary`: the report struct and its `Passed`/`Detail` methods.
//! - `Scan`: `Scan_Text`, `Deps_Of`, `Facades_Of`, `Named_Files`, `Rust_Files`.
//! - `Report`: the tree scan.
//! - `Check`: the hard gate.

pub mod Check;

pub mod Constants;

pub mod Report;

pub mod Scan;

pub mod Summary;
