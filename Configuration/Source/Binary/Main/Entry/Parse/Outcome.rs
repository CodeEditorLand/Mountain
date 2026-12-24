//! # LibraryMountain::Binary::Main::Entry::Parse::Outcome: parsed boot values
//!
//! ## Contract
//!
//! - Struct: the boot values parsed before state and window construction.
//!
//! ## Limits
//!
//! - Carries data only; no behaviour.

/// The boot values parsed before state and window construction.
pub struct Struct {
	/// The built Tokio runtime that drives the remaining boot steps.
	pub Runtime:tokio::runtime::Runtime,

	/// Folders the CLI asked the editor to open.
	pub InitialFolders:Vec<std::path::PathBuf>,

	/// The resolved build-organization route record.
	pub Route:crate::Route::Record::Struct,
}

