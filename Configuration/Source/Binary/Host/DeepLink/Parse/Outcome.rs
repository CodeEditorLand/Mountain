//! # LibraryMountain::Binary::Host::DeepLink::Parse::Outcome: argv split result
//!
//! ## Contract
//!
//! - `ParseOutcomeRowType`: `CLIArgs` kept for clap (program name included) and
//!   `Targets` extracted from positional arguments.
//!
//! ## Limits
//!
//! - Carries data only.

/// The argv split consumed by `Entry::Parse::Run::Fn`.
pub struct ParseOutcomeRowType {
	/// Arguments kept for the clap parser (program name included).
	pub CLIArgs: Vec<OsString>,

	/// File and URI targets extracted from positional arguments.
	pub Targets: Vec<Target>,
}

use std::ffi::OsString;

use super::Target::Enum as Target;
