//! # LibraryMountain::Boundary::Summary: product-plane boundary report
//!
//! ## Contract
//!
//! - `BoundarySummaryRow`: the boundary report fields (files scanned, forbidden
//!   refs, the generated row counts, silent-null count, plane declaration).
//! - `Struct::Passed()`: no forbidden references, files, dependencies, local
//!   ledgers or facades, `Silent == 0`, `Generated_Rows > 0`,
//!   `Generated_Candidate_Rows == 0` and `Plane_Declared`.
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
pub struct BoundarySummaryRow {
	/// Product source files scanned.
	pub Files_Scanned: usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs: Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files: Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps: Vec<String>,

	/// Local classification ledgers that must never live in the product tree.
	pub Local_Ledgers: Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades: Vec<String>,

	/// Generated surface rows from the canonical `SurfaceDescriptor` transport
	/// projection for family `Surface`
	/// (`Configuration/Generated/Transport/SurfaceDescriptor.rs`).
	pub Generated_Rows: usize,

	/// Generated rows whose `State` is `Generated` (legacy candidate-derived;
	/// 0 when every row is `ProductTile`).
	pub Generated_Candidate_Rows: usize,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared: bool,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent: usize,
}

#[cfg(feature = "Surface_Generated")]
pub mod Detail;

#[cfg(feature = "Surface_Generated")]
pub mod Passed;
