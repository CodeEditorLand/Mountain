//! # LibraryMountain::Binary::Host::DeepLink::Parse::Split: split argv
//!
//! ## Contract
//!
//! - `Fn(<Argv>) -> Outcome::Struct`: keeps the program name, the `Open` verb,
//!   flags and `--Folder`/`-F`/`--Workspace` values in `CliArgs`; extracts
//!   positional URI/path-shaped tokens into `Targets`; tokens after `--` are
//!   classified as targets; unknown bare words stay in `CliArgs`.
//!
//! ## Limits
//!
//! - Relative paths resolve against the process CWD at parse time.

use std::ffi::OsString;

use super::Classify;
use super::Outcome::Struct as Outcome;
use super::Target::Enum as Target;

/// Splits argv into clap arguments and deep-link targets.
pub fn Fn(Argv:&[OsString]) -> Outcome {
	let mut CliArgs:Vec<OsString> = Vec::new();

	let mut Targets:Vec<Target> = Vec::new();

	if let Some(First) = Argv.first() {
		CliArgs.push(First.clone());
	}

	let mut ExpectValue = false;

	let mut AfterDoubleDash = false;

	for Token in Argv.iter().skip(1) {
		let Text = Token.to_string_lossy();

		if AfterDoubleDash {
			match Classify::Fn(&Text) {
				Some(Target) => Targets.push(Target),

				None => CliArgs.push(Token.clone()),
			}

			continue;
		}

		if ExpectValue {
			CliArgs.push(Token.clone());

			ExpectValue = false;

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			CliArgs.push(Token.clone());

			ExpectValue = true;

			continue;
		}

		if Text.starts_with("--Folder=")
			|| Text.starts_with("--Workspace=")
			|| (Text.starts_with("-F") && Text.len() > 2)
		{
			CliArgs.push(Token.clone());

			continue;
		}

		if Text == "Open" {
			CliArgs.push(Token.clone());

			continue;
		}

		if Text.starts_with('-') {
			CliArgs.push(Token.clone());

			continue;
		}

		match Classify::Fn(&Text) {
			Some(Target) => Targets.push(Target),

			None => CliArgs.push(Token.clone()),
		}
	}

	Outcome { CliArgs, Targets }
}
