//! # LibraryMountain::Binary::Host::DeepLink::Parse::Split: split argv
//!
//! ## Contract
//!
//! - `Fn(<Argv>) -> Outcome::Struct`: keeps the program name, the `Open` verb,
//!   flags and `--Folder`/`-F`/`--Workspace` values in `CLIArgs`; extracts
//!   positional URI/path-shaped tokens into `Targets`; tokens after `--` are
//!   classified as targets; unknown bare words stay in `CLIArgs`.
//!
//! ## Limits
//!
//! - Relative paths resolve against the process CWD at parse time.

/// Splits argv into clap arguments and deep-link targets.
pub fn Fn(Argv:&[OsString]) -> Outcome {
	let mut CLIArgs:Vec<OsString> = Vec::new();

	let mut Targets:Vec<Target> = Vec::new();

	if let Some(First) = Argv.first() {
		CLIArgs.push(First.clone());
	}

	let mut ExpectValue = false;

	let mut AfterDoubleDash = false;

	for Token in Argv.iter().skip(1) {
		let Text = Token.to_string_lossy();

		if AfterDoubleDash {
			match Classify::Fn(&Text) {
				Some(Target) => Targets.push(Target),

				None => CLIArgs.push(Token.clone()),
			}

			continue;
		}

		if ExpectValue {
			CLIArgs.push(Token.clone());

			ExpectValue = false;

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			CLIArgs.push(Token.clone());

			ExpectValue = true;

			continue;
		}

		if Text.starts_with("--Folder=")
			|| Text.starts_with("--Workspace=")
			|| (Text.starts_with("-F") && Text.len() > 2)
		{
			CLIArgs.push(Token.clone());

			continue;
		}

		if Text == "Open" {
			CLIArgs.push(Token.clone());

			continue;
		}

		if Text.starts_with('-') {
			CLIArgs.push(Token.clone());

			continue;
		}

		match Classify::Fn(&Text) {
			Some(Target) => Targets.push(Target),

			None => CLIArgs.push(Token.clone()),
		}
	}

	Outcome { CLIArgs, Targets }
}

use std::ffi::OsString;

use super::{Classify, Outcome::ParseOutcomeRowType as Outcome, Target::Enum as Target};
