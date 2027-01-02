//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<Outcome::RunOutcomeEnum, String>`:
//!   dispatch each parsed verb to the launch or extension-management outcome;
//!   `None` dispatches the declared default `Open` verb with no folders and no
//!   flags.
//! - `Open` refuses the flags no owner models yet with the typed rows in
//!   `CLI::Capability::Open` (`--NewWindow`, `--Remote`, `--Status`,
//!   `--Profile`); the refusal text comes from `CLI::Capability::Definitions`,
//!   so the flag, reason and owner are data rather than inline strings in the
//!   match arm.
//! - `Open` projects `--Wait`: a launch that lands in this process is measured
//!   by the primary's close marker (`Binary::Host::SingleInstance::Wait`); the
//!   per-file close wait for a launch forwarded to the running instance is the
//!   typed `CLI::Capability::Unsupported` row (`Wait_Forwarded`).
//! - `Open` projects the upstream extension-development and extension-host
//!   debug flags (`--extensionDevelopmentPath` repeatable,
//!   `--extensionDevelopmentKind`, `--extensionEnvironment`, `--debugId`, and
//!   the ptyhost/agenthost/sharedprocess inspect pairs) into the launch row;
//!   the extension-host init data and Cocoon launch consume them.
//! - `Open` parses every `--Goto` spec through `CLI::GotoTarget::Parse`,
//!   resolves `--Diff` / `--Merge` paths against the CWD, validates each
//!   `--CommandArgument` as JSON, and refuses `--CommandArgument` without
//!   `--Command`.
//! - `Extension` requires exactly one operation flag (`--ListExtensions`,
//!   `--InstallExtension`, `--UninstallExtension` or `--UpdateExtensions`) and
//!   refuses `--ShowVersions`/`--Category` on a non-list operation. Both verbs
//!   carry the shared `CLI::ProfileDirs::CLIProfileDirs` flatten into their
//!   outcome rows.
//! - `Tunnel` is refused with the typed `CLI::Capability::Tunnel` row: tunnel
//!   forwarding is withheld and no tunnel backend exists.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm
//!   (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not resolve the folders, run the extension operations or start the
//!   editor; the boot path (`Binary::Main::Entry`) and
//!   `ExtensionManagement::CLI` do.
//! - `--ReuseWindow` is accepted as the documented single-instance default; see
//!   `CLI::Verb`. `--Wait` close tracking is implemented by the primary's wait
//!   marker (`Binary::Host::SingleInstance::Wait::Start_Primary`), not by this
//!   dispatcher.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.

pub mod Outcome;

/// Dispatch one parsed verb to the launch or extension-management outcome.
///
/// # Errors
///
/// Returns a refusal string for an unsupported flag, an invalid goto spec, a
/// non-JSON command argument, or an invalid extension-operation combination.
pub fn Fn(
	Verb: Option<CLIVerbEnum>,
) -> Result<Outcome::RunOutcomeEnum, String> {
	let Some(Verb) = Verb else {
		return Ok(Outcome::RunOutcomeEnum::Launch(
			Outcome::CLILaunchOutcomeRow::default(),
		));
	};

	match Verb {
		CLIVerbEnum::Open {
			Folder,

			Workspace,

			ProfileDirs,

			ExtensionDevelopmentPath,

			ExtensionDevelopmentKind,

			ExtensionEnvironment,

			DebugId,

			ExtensionTestsPath,

			Locale,

			DisableExtensions,

			DisableExtension,

			EnableProposedAPI,

			Goto,

			Diff,

			Merge,

			Wait,

			NewWindow,

			ReuseWindow: _,

			Command,

			CommandArgument,

			Remote,

			Status,

			Profile,

			InspectExtensions,

			InspectBreakExtensions,

			InspectPtyHost,

			InspectBreakPtyHost,

			InspectAgentHost,

			InspectBreakAgentHost,

			InspectSharedProcess,

			InspectBreakSharedProcess,
		} => {
			if let Some(Refused) = crate::CLI::Capability::Open(
				NewWindow,
				Remote.as_deref(),
				Status,
				Profile.as_deref(),
			) {
				return Err(Refused);
			}

			if !CommandArgument.is_empty() && Command.is_empty() {
				return Err(String::from(
					"--CommandArgument requires --Command",
				));
			}

			let Arguments = CommandArgument
				.iter()
				.map(|Text| {
					serde_json::from_str::<serde_json::Value>(Text)
						.map(|_| Text.clone())
						.map_err(|Error| {
							format!(
								"--CommandArgument expects a JSON value (got `{Text}`): {Error}"
							)
						})
				})
				.collect::<Result<Vec<_>, _>>()?;

			let Commands: Vec<
				crate::CLI::CommandInvocation::CLICommandInvocationRow,
			> = Command
				.into_iter()
				.map(|ID| {
					crate::CLI::CommandInvocation::CLICommandInvocationRow {
						ID,

						Arguments: Arguments.clone(),
					}
				})
				.collect();

			let GotoTargets: Vec<crate::CLI::GotoTarget::CLIGotoTargetRow> =
				Goto.iter()
					.map(|Spec| crate::CLI::GotoTarget::Parse(Spec))
					.collect::<Result<Vec<_>, _>>()?;

			let DiffPaths: Vec<std::path::PathBuf> =
				Diff.iter().map(|Raw| AbsolutePathValue(Raw)).collect();

			if !DiffPaths.is_empty() && DiffPaths.len() != 2 {
				return Err(String::from("--Diff expects exactly two paths"));
			}

			let MergePaths: Vec<std::path::PathBuf> =
				Merge.iter().map(|Raw| AbsolutePathValue(Raw)).collect();

			if !MergePaths.is_empty() && MergePaths.len() != 4 {
				return Err(String::from(
					"--Merge expects PATH1, PATH2, BASE and RESULT",
				));
			}

			let Inspect = crate::CLI::InspectBinding::Parse(
				InspectExtensions.as_deref(),
				InspectBreakExtensions.as_deref(),
			)?;

			let InspectPtyHost = crate::CLI::InspectBinding::Parse_Process(
				crate::CLI::InspectBinding::ProcessInspectKind::PtyHost,
				InspectPtyHost.as_deref(),
				InspectBreakPtyHost.as_deref(),
			)?;

			let InspectAgentHost = crate::CLI::InspectBinding::Parse_Process(
				crate::CLI::InspectBinding::ProcessInspectKind::AgentHost,
				InspectAgentHost.as_deref(),
				InspectBreakAgentHost.as_deref(),
			)?;

			let InspectSharedProcess = crate::CLI::InspectBinding::Parse_Process(
				crate::CLI::InspectBinding::ProcessInspectKind::SharedProcess,

				InspectSharedProcess.as_deref(),

				InspectBreakSharedProcess.as_deref(),
			)?;

			Ok(Outcome::RunOutcomeEnum::Launch(Outcome::CLILaunchOutcomeRow {
				Folder,
				Workspace,
				ProfileDirs,
				ExtensionDevelopmentPath,
				ExtensionDevelopmentKind,
				ExtensionTestsPath,
				Locale,
				DisableExtensions,
				DisableExtension,
				EnableProposedAPI,
				Goto: GotoTargets,
				Diff: DiffPaths,
				Merge: MergePaths,
				Wait,
				Commands,
				InspectExtensions: Inspect,
				InspectPtyHost,
				InspectAgentHost,
				InspectSharedProcess,
				DebugId,
				ExtensionEnvironment,
			}))
		},

		CLIVerbEnum::Extension {
			InstallExtension,

			ListExtensions,

			UninstallExtension,

			UpdateExtensions,

			ShowVersions,

			Category,

			PreRelease,

			Force,

			ProfileDirs,
		} => {
			let Actions = u8::from(!InstallExtension.is_empty())
				+ u8::from(ListExtensions)
				+ u8::from(!UninstallExtension.is_empty())
				+ u8::from(UpdateExtensions);

			if Actions != 1 {
				return Err(String::from(
					"Extension expects exactly one of --ListExtensions, --InstallExtension, --UninstallExtension or --UpdateExtensions",
				));
			}

			if !ListExtensions && (ShowVersions || Category.is_some()) {
				return Err(String::from(
					"--ShowVersions and --Category only apply with --ListExtensions",
				));
			}

			Ok(Outcome::RunOutcomeEnum::Extension(
				Outcome::CLIExtensionOutcomeRow {
					InstallExtension,
					ListExtensions,
					UninstallExtension,
					UpdateExtensions,
					ShowVersions,
					Category,
					PreRelease,
					Force,
					ProfileDirs,
				},
			))
		},

		CLIVerbEnum::Tunnel => {
			Err(crate::CLI::Capability::Refusal(
				crate::CLI::Capability::Capability::Tunnel,
			))
		},
	}
}

/// Resolves one path-shaped flag value against the current working directory.
fn AbsolutePathValue(Raw: &str) -> std::path::PathBuf {
	let Raw = Raw.trim();

	let Path = std::path::PathBuf::from(Raw);

	if Path.is_absolute() {
		return Path;
	}

	std::env::current_dir().map(|CWD| CWD.join(&Path)).unwrap_or(Path)
}

use crate::CLI::Verb::CLIVerbEnum;
