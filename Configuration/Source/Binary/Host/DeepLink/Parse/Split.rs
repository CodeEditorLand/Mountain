//! # LibraryMountain::Binary::Host::DeepLink::Parse::Split: split argv
//!
//! ## Contract
//!
//! - `Fn(<Argv>) -> Outcome::ParseOutcomeRowType`: keeps the program name, the
//!   `Open` verb, every flag and every flag value in `CLIArgs`; extracts
//!   positional URI/path-shaped tokens into `Targets`; tokens after `--` are
//!   classified as targets; unknown bare words stay in `CLIArgs`.
//! - `MUST` keep the value tokens of every flag `CLI::FlagValue::Kind` reports
//!   (`--Folder`, `--user-data-dir`, `--Goto`, `--Diff`, `--Merge`,
//!   `--Command`, `--ExtensionTestsPath`, `--InstallExtension`, ...) with clap
//!   and never extract them as file targets (mechanism:
//!   `CLI::FlagValue::Kind`).
//! - An optional-value flag (`--InspectExtensions`, `--InspectBreakExtensions`)
//!   keeps the next token when it is not another flag or the `Open` verb.
//!
//! ## Limits
//!
//! - Relative paths resolve against the process CWD at parse time.

/// Splits argv into clap arguments and deep-link targets.
pub fn Fn(Argv: &[OsString]) -> Outcome {
	let mut CLIArgs: Vec<OsString> = Vec::new();

	let mut Targets: Vec<Target> = Vec::new();

	if let Some(First) = Argv.first() {
		CLIArgs.push(First.clone());
	}

	let mut Remaining: usize = 0;

	let mut OptionalNext = false;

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

		if Remaining > 0 {
			CLIArgs.push(Token.clone());

			Remaining -= 1;

			continue;
		}

		if OptionalNext {
			OptionalNext = false;

			if !Text.starts_with('-') && Text != "Open" {
				CLIArgs.push(Token.clone());

				continue;
			}
		}

		if Text == "--" {
			AfterDoubleDash = true;

			continue;
		}

		if Text == "Open" {
			CLIArgs.push(Token.clone());

			continue;
		}

		if Text.starts_with('-') {
			CLIArgs.push(Token.clone());

			match crate::CLI::FlagValue::Kind(&Text) {
				crate::CLI::FlagValue::CLIFlagValueEnum::Fixed(Count) => {
					Remaining = Count;
				},

				crate::CLI::FlagValue::CLIFlagValueEnum::Optional => {
					OptionalNext = true;
				},

				crate::CLI::FlagValue::CLIFlagValueEnum::None => {},
			}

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

use super::{
	Classify,
	Outcome::ParseOutcomeRowType as Outcome,
	Target::Enum as Target,
};
