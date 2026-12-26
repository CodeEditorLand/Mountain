//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `Enum`: the closed set of Mountain verbs, one variant per command spelling
//!   (`Open`).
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
//!   and the boot path resolves the folders.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The Mountain verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum Enum {

	/// Launch the editor with the given folders and optional workspace file
	#[command(name = "Open")]
	Open {
		/// A folder to open as a workspace folder; repeatable
		#[arg(long = "Folder", short = 'F', alias = "folder")]
		Folder:Vec<PathBuf>,

		/// A `.code-workspace` file to open
		#[arg(long = "Workspace", alias = "workspace")]
		Workspace:Option<PathBuf>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
