//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of ObservationMain verbs, one variant per
//!   command spelling (`Observe`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Observe` helper owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The ObservationMain verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {
	/// Derive the Track model and write one observation file
	#[command(name = "Observe")]
	Observe {
		/// The Mountain root the Track model is derived from
		#[arg(long = "MountainRoot", aliases = ["mountainroot", "mountain-root"])]
		MountainRoot: PathBuf,

		/// The path the observation text is written to
		#[arg(long = "Out", alias = "out")]
		Out: PathBuf,

		/// The upstream editor root, when the observation compares against
		/// one
		#[arg(long = "EditorRoot", aliases = ["editorroot", "editor-root"])]
		EditorRoot: Option<PathBuf>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
