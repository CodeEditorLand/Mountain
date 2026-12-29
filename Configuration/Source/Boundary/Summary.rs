//! # LibraryMountain::Boundary::Summary: product-plane boundary report
//!
//! ## Contract
//!
//! - `Struct`: the boundary report fields (files scanned, forbidden refs, the
//!   switch-ledger counts, silent-null count, plane declaration).
//! - `Struct::Passed()`: no forbidden references, files, dependencies, local
//!   ledgers or facades, `Silent == 0`, `Unclassified` empty,
//!   `Generated_Candidate_Rows == 0`, `Unpromoted_Generated_Rows == 0` (every
//!   generated surface row is a `ProductTile` or `Classified`),
//!   `Uncorroborated_ProductTiles` empty (every `ProductTile` is in
//!   `states.Corroborated` or carries a `promotions` entry with `Corroborated
//!   && Gate && To == "ProductTile"`, the switch no-jump rule) and
//!   `Plane_Declared`.
//! - `Struct::Detail()`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - Only compiled with `Surface_Generated`.
//! - The struct file holds the declaration only; the methods live in the child
//!   files.

/// Product-plane boundary report.
#[cfg(feature = "Surface_Generated")]
#[derive(Clone, Debug, Default)]
pub struct Struct {
	/// Product source files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps:Vec<String>,

	/// Local classification ledgers that must live in Water instead.
	pub Local_Ledgers:Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades:Vec<String>,

	/// Generated surface rows in `Configuration/Generated/Surface/Surfaces.rs`.
	pub Generated_Rows:usize,

	/// Generated rows whose `State` is `Generated` (legacy candidate-derived;
	/// 0 when every row is `ProductTile`).
	pub Generated_Candidate_Rows:usize,

	/// `states.ProductTile` count in the Water switch ledger.
	pub Switch_ProductTiles:usize,

	/// `states.Corroborated` count in the Water switch ledger.
	pub Switch_Corroborated:usize,

	/// `states.Classified` count in the Water switch ledger.
	pub Switch_Classified:usize,

	/// Promotions with `Corroborated && Gate` to `ProductTile`.
	pub Switch_Promoted:usize,

	/// Generated surface rows whose surface is not a `ProductTile`.
	pub Unpromoted_Generated_Rows:usize,

	/// `ProductTile` surfaces that are not `Corroborated` (no-jump rule).
	pub Uncorroborated_ProductTiles:Vec<String>,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared:bool,

	/// `Passthrough` rows the Water route partition does not classify.
	pub Unclassified:Vec<String>,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent:usize,
}

#[cfg(feature = "Surface_Generated")]
pub mod Detail;

#[cfg(feature = "Surface_Generated")]
pub mod Passed;

use std::path::PathBuf;
