//! # LibraryMountain::Binary::Host::DeepLink::Parse::Forwarded: forwarded argv targets
//!
//! ## Contract
//!
//! - `Fn(<Args>) -> Vec<Target::Enum>`: drops `Open`, `--` and flags, extracts
//!   positional targets, the values of `--Folder`/`-F`/`--Workspace` (also
//!   inline `--Folder=`/`--Workspace=`), each `--Goto` spec as `Goto`, each
//!   `--Diff` pair as `Diff`, each `--Merge` quadruple as `Merge`, and
//!   `--Command` with its `--CommandArgument` texts as `Command`.
//! - `MUST` consume the value tokens of every other flag through
//!   `CLI::FlagValue::Kind` so a flag value (`--user-data-dir <dir>`, `--locale
//!   <locale>`, `--ExtensionTestsPath <path>`) is never misread as a positional
//!   target.
//! - An optional-value flag keeps the next non-flag token; value texts already
//!   absolutised by the sender stay unchanged through `GotoTarget::Parse`.
//!
//! ## Limits
//!
//! - Lossy string args; no program name expected.
//! - A malformed `--Goto`/`--Diff`/`--Merge` value is dropped here; the sender
//!   already parsed the same value locally and reported its error.

/// Parses argv forwarded by a second instance into targets.
pub fn Fn(Args: &[String]) -> Vec<Target> {
	let mut Targets: Vec<Target> = Vec::new();

	let mut Commands: Vec<String> = Vec::new();

	let mut CommandArguments: Vec<String> = Vec::new();

	let mut Index = 0;

	while Index < Args.len() {
		let Text = &Args[Index];

		if Text == "--" || Text == "Open" {
			Index += 1;

			continue;
		}

		if Text.starts_with('-') {
			let (Flag, Inline) = match Text
				.strip_prefix("--")
				.and_then(|Rest| Rest.split_once('='))
			{
				Some((Name, Value)) => {
					(format!("--{Name}"), Some(Value.to_string()))
				},

				None => (Text.clone(), None),
			};

			let mut Consumed = 0usize;

			match crate::CLI::FlagValue::Name(&Flag).as_str() {
				"folder" | "f" | "workspace" => {
					let Value = match Inline {
						Some(Value) => Some(Value),

						None => NextValue(Args, Index, &mut Consumed),
					};

					if let Some(Target) =
						Value.and_then(|Each| Classify::Fn(&Each))
					{
						Targets.push(Target);
					}
				},

				"goto" | "g" => {
					let Value = match Inline {
						Some(Value) => Some(Value),

						None => NextValue(Args, Index, &mut Consumed),
					};

					if let Some(Row) = Value.and_then(|Each| {
						crate::CLI::GotoTarget::Parse(&Each).ok()
					}) {
						Targets.push(Target::Goto(Row));
					}
				},

				"diff" | "d" => {
					let Paths: Vec<std::path::PathBuf> =
						NextValues(Args, Index, 2, &mut Consumed)
							.into_iter()
							.map(std::path::PathBuf::from)
							.collect();

					if Paths.len() == 2 {
						Targets.push(Target::Diff(Paths));
					}
				},

				"merge" | "m" => {
					let Paths: Vec<std::path::PathBuf> =
						NextValues(Args, Index, 4, &mut Consumed)
							.into_iter()
							.map(std::path::PathBuf::from)
							.collect();

					if Paths.len() == 4 {
						Targets.push(Target::Merge(Paths));
					}
				},

				"command" => {
					let Value = match Inline {
						Some(Value) => Some(Value),

						None => NextValue(Args, Index, &mut Consumed),
					};

					if let Some(ID) = Value {
						Commands.push(ID);
					}
				},

				"commandargument" => {
					let Value = match Inline {
						Some(Value) => Some(Value),

						None => NextValue(Args, Index, &mut Consumed),
					};

					if let Some(Argument) = Value {
						CommandArguments.push(Argument);
					}
				},

				_ => {
					if Inline.is_none() {
						match crate::CLI::FlagValue::Kind(&Flag) {
							crate::CLI::FlagValue::CLIFlagValueEnum::Fixed(Count) => {
								Consumed = Count;
							},

							crate::CLI::FlagValue::CLIFlagValueEnum::Optional => {
								if Args
									.get(Index + 1)
									.is_some_and(|Next| !Next.starts_with('-') && Next != "Open")

								{
									Consumed = 1;
								}
							},

							crate::CLI::FlagValue::CLIFlagValueEnum::None => {},
						}
					}
				},
			}

			Index += 1 + Consumed;

			continue;
		}

		if let Some(Target) = Classify::Fn(Text) {
			Targets.push(Target);
		}

		Index += 1;
	}

	for ID in Commands {
		Targets.push(Target::Command(
			crate::CLI::CommandInvocation::CLICommandInvocationRow {
				ID,

				Arguments: CommandArguments.clone(),
			},
		));
	}

	Targets
}

/// Returns the next argv token as a value and counts it as consumed.
fn NextValue(
	Args: &[String],

	Index: usize,

	Consumed: &mut usize,
) -> Option<String> {
	let Value = Args.get(Index + 1).cloned();

	if Value.is_some() {
		*Consumed = 1;
	}

	Value
}

/// Returns up to `Count` following argv tokens and counts them as consumed.
fn NextValues(
	Args: &[String],

	Index: usize,

	Count: usize,

	Consumed: &mut usize,
) -> Vec<String> {
	let Values: Vec<String> =
		Args.iter().skip(Index + 1).take(Count).cloned().collect();

	*Consumed = Values.len();

	Values
}

use super::{Classify, Target::Enum as Target};
