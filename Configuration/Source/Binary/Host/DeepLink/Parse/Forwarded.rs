//! # LibraryMountain::Binary::Host::DeepLink::Parse::Forwarded: forwarded argv targets
//!
//! ## Contract
//!
//! - `Fn(<Args>) -> Vec<Target::Enum>`: drops `Open`, `--` and flags, extracts
//!   positional targets and the values of `--Folder`/`-F`/`--Workspace`
//!   (including `=` and attached forms).
//!
//! ## Limits
//!
//! - Lossy string args; no program name expected.

/// Parses argv forwarded by a second instance into targets.
pub fn Fn(Args:&[String]) -> Vec<Target> {
	let mut Targets:Vec<Target> = Vec::new();

	let mut ExpectValue = false;

	for Text in Args {
		if ExpectValue {
			if let Some(Target) = Classify::Fn(Text) {
				Targets.push(Target);
			}

			ExpectValue = false;

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			ExpectValue = true;

			continue;
		}

		if let Some(Rest) = Text
			.strip_prefix("--Folder=")
			.or_else(|| Text.strip_prefix("--Workspace="))
		{
			if let Some(Target) = Classify::Fn(Rest) {
				Targets.push(Target);
			}

			continue;
		}

		if Text.len() > 2 {
			if let Some(Rest) = Text.strip_prefix("-F") {
				if let Some(Target) = Classify::Fn(Rest) {
					Targets.push(Target);
				}

				continue;
			}
		}

		if Text == "Open" || Text == "--" || Text.starts_with('-') {
			continue;
		}

		if let Some(Target) = Classify::Fn(Text) {
			Targets.push(Target);
		}
	}

	Targets
}

use super::Classify;
use super::Target::Enum as Target;
