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
//!   lines found in product source (borrowed from `Boundary`); a facade
//!   crossing a plane is refused.
//! - `Report::Fn(MountainRoot) -> Result<Summary::BoundarySummaryRow, String>`:
//!   scans `Configuration/Source`, `Configuration/Override`,
//!   `Configuration/Generated` and `Configuration/Build.rs` for forbidden
//!   references, `Keys`/`Research` files, forbidden dependencies, local
//!   classification ledgers (`Configuration/Classification.json`,
//!   `Configuration/RouteState.json`), `pub use` facades, the generated row
//!   counts, the silent-null scan, and checks that `README.md` declares the
//!   Product plane.
//! - `Summary::BoundarySummaryRow::Passed` /
//!   `Summary::BoundarySummaryRow::Detail`: the pass predicate and the
//!   deterministic detail line (see `Summary`).
//! - `Check::Fn(MountainRoot) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a source key to decide: the only external inputs are the
//!   Maintain-owned generated tables
//!   (`Configuration/Generated/Transport/SurfaceDescriptor.rs`,
//!   `Configuration/Generated/Surface/`), `Cargo.toml`, `README.md` and
//!   `Configuration/Source`.
//!
//! ## Limits
//!
//! - `Generated_Rows` counts every generated surface row from the canonical
//!   `SurfaceDescriptor` transport projection for family `Surface`
//!   (`Configuration/Generated/Transport/SurfaceDescriptor.rs`, written by
//!   `Maintain Codegen Transport`; every declared row is `RowState:
//!   "ProductTile"`); `Generated_Candidate_Rows` counts legacy `RowState:
//!   "Generated"` rows and must be 0. No Water route partition or switch
//!   ledger is read.
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Only compiled with `Surface_Generated` (generated row table and silent
//!   scan).
//!
//! ## Hierarchy
//!
//! - `Constants`: the forbidden token/dependency tables.
//! - `Summary`: the report struct and its `Passed`/`Detail` methods.
//! - `Scan`: `Scan_Text`, `Deps_Of`, `Facades_Of`, `Rust_Files`.
//! - `Report`: the tree scan.
//! - `Check`: the hard gate.

pub mod Check;

pub mod Constants;

pub mod Report;

pub mod Scan;

pub mod Summary;
