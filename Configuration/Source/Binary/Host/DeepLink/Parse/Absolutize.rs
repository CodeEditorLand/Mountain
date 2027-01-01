//! # LibraryMountain::Binary::Host::DeepLink::Parse::Absolutize: absolutise forwarded args
//!
//! ## Contract
//!
//! - `Fn(<Args>) -> Vec<String>`: converts relative path arguments to absolute
//!   paths against the current working directory, leaving URIs and flags
//!   untouched and preserving every flag's value tokens.
//! - `MUST` treat every flag `CLI::FlagValue::Kind` reports as consuming values
//!   and absolutise those values according to `CLI::FlagValue::PathMode`:
//!   `Path` values through `AbsolutizeValue`, `Goto` specs through
//!   `CLI::GotoTarget::Absolutize`, `VSIX` values only when they name a `.vsix`
//!   file, and `Leave` values (command IDs, JSON arguments, locales, ports)
//!   unchanged.
//! - `MUST` keep inline `--flag=value` tokens in place, absolutising the value
//!   side for path/goto/VSIX flags.
//!
//! ## Limits
//!
//! - Resolves against the CWD at forward time; a missing CWD leaves relative
//!   paths unchanged.
//! - An optional-value flag's following non-flag token is left to the
//!   positional pass; the only optional flags are inspector ports, which
//!   `AbsolutizeValue` leaves unchanged.

/// Converts relative path arguments to absolute paths before forwarding.
pub fn Fn(Args: &[OsString]) -> Vec<String> {
	let CWD = std::env::current_dir().ok();

	let mut Out: Vec<String> = Vec::new();

	let mut Pending: Vec<crate::CLI::FlagValue::CLIFlagPathEnum> = Vec::new();

	let mut AfterDoubleDash = false;

	for Token in Args {
		let Text = Token.to_string_lossy().into_owned();

		if AfterDoubleDash {
			Out.push(AbsolutizeValue::Fn(&Text, CWD.as_deref()));

			continue;
		}

		if !Pending.is_empty() {
			let Mode = Pending.remove(0);

			Out.push(match Mode {
				crate::CLI::FlagValue::CLIFlagPathEnum::Path => {
					AbsolutizeValue::Fn(&Text, CWD.as_deref())
				},

				crate::CLI::FlagValue::CLIFlagPathEnum::Goto => {
					crate::CLI::GotoTarget::Absolutize(&Text, CWD.as_deref())
				},

				crate::CLI::FlagValue::CLIFlagPathEnum::VSIX => {
					if Text.to_ascii_lowercase().ends_with(".vsix") {
						AbsolutizeValue::Fn(&Text, CWD.as_deref())
					} else {
						Text
					}
				},

				crate::CLI::FlagValue::CLIFlagPathEnum::Leave => Text,
			});

			continue;
		}

		if Text == "--" {
			AfterDoubleDash = true;

			Out.push(Text);

			continue;
		}

		if Text.len() > 2 && Text.starts_with("-F") && !Text.starts_with("--") {
			Out.push(format!(
				"-F{}",
				AbsolutizeValue::Fn(&Text[2..], CWD.as_deref())
			));

			continue;
		}

		if Text.starts_with('-') {
			if Text.starts_with("--")
				&& let Some((Flag, Value)) = Text.split_once('=')
			{
				let Absolutized = match crate::CLI::FlagValue::PathMode(Flag) {
					crate::CLI::FlagValue::CLIFlagPathEnum::Path => {
						AbsolutizeValue::Fn(Value, CWD.as_deref())
					},

					crate::CLI::FlagValue::CLIFlagPathEnum::Goto => {
						crate::CLI::GotoTarget::Absolutize(
							Value,
							CWD.as_deref(),
						)
					},

					crate::CLI::FlagValue::CLIFlagPathEnum::VSIX => {
						if Value.to_ascii_lowercase().ends_with(".vsix") {
							AbsolutizeValue::Fn(Value, CWD.as_deref())
						} else {
							Value.to_string()
						}
					},

					crate::CLI::FlagValue::CLIFlagPathEnum::Leave => {
						Value.to_string()
					},
				};

				Out.push(format!("{Flag}={Absolutized}"));

				continue;
			}

			Out.push(Text.clone());

			if !Text.contains('=') {
				match crate::CLI::FlagValue::Kind(&Text) {
					crate::CLI::FlagValue::CLIFlagValueEnum::Fixed(Count) => {
						let Mode = crate::CLI::FlagValue::PathMode(&Text);

						for _ in 0..Count {
							Pending.push(Mode);
						}
					},

					crate::CLI::FlagValue::CLIFlagValueEnum::Optional => {},

					crate::CLI::FlagValue::CLIFlagValueEnum::None => {},
				}
			}

			continue;
		}

		Out.push(AbsolutizeValue::Fn(&Text, CWD.as_deref()));
	}

	Out
}

use std::ffi::OsString;

use super::AbsolutizeValue;
