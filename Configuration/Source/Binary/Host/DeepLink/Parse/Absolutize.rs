//! # LibraryMountain::Binary::Host::DeepLink::Parse::Absolutize: absolutise forwarded args
//!
//! ## Contract
//!
//! - `Fn(<Args>) -> Vec<String>`: converts relative path arguments to absolute
//!   paths against the current working directory, leaving URIs and flags
//!   untouched and preserving `--Folder=`/`--Workspace=`/`-F` forms.
//!
//! ## Limits
//!
//! - Resolves against the CWD at forward time; a missing CWD leaves relative
//!   paths unchanged.

use std::ffi::OsString;
use std::path::Path;

use super::AbsolutizeValue;

/// Converts relative path arguments to absolute paths before forwarding.
pub fn Fn(Args:&[OsString]) -> Vec<String> {
	let Cwd = std::env::current_dir().ok();

	let mut Out:Vec<String> = Vec::new();

	let mut ExpectValue = false;

	let mut AfterDoubleDash = false;

	for Token in Args {
		let Text = Token.to_string_lossy().into_owned();

		if AfterDoubleDash {
			Out.push(AbsolutizeValue::Fn(&Text, Cwd.as_deref()));

			continue;
		}

		if ExpectValue {
			Out.push(AbsolutizeValue::Fn(&Text, Cwd.as_deref()));

			ExpectValue = false;

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			Out.push(Text);

			continue;
		}

		if Text == "--Folder" || Text == "-F" || Text == "--Workspace" {
			Out.push(Text);

			ExpectValue = true;

			continue;
		}

		if let Some(Rest) = Text.strip_prefix("--Folder=") {
			Out.push(format!(
				"--Folder={}",
				AbsolutizeValue::Fn(Rest, Cwd.as_deref())
			));

			continue;
		}

		if let Some(Rest) = Text.strip_prefix("--Workspace=") {
			Out.push(format!(
				"--Workspace={}",
				AbsolutizeValue::Fn(Rest, Cwd.as_deref())
			));

			continue;
		}

		if Text.len() > 2 {
			if let Some(Rest) = Text.strip_prefix("-F") {
				Out.push(format!(
					"-F{}",
					AbsolutizeValue::Fn(Rest, Cwd.as_deref())
				));

				continue;
			}
		}

		if Text == "Open" || Text.starts_with('-') {
			Out.push(Text);

			continue;
		}

		Out.push(AbsolutizeValue::Fn(&Text, Cwd.as_deref()));
	}

	Out
}
