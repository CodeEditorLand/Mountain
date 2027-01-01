//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> Result<Outcome::Enum, String>`: dispatch each
//!   parsed verb to the launch or extension-management outcome; `None` dispatches
//!   the declared default `Open` verb with no folders and no flags.
//! - `Open` refuses the flags no owner models yet with a typed error:
//!   `--NewWindow` (one main window per instance), `--Remote` (no remote
//!   development/tunnel authority), `--Status` (no standalone status owner) and
//!   `--Profile` (user-data profiles are not modelled; use `--user-data-dir`).
//! - `Open` parses every `--Goto` spec through `CLI::GotoTarget::Parse`, resolves
//!   `--Diff` / `--Merge` paths against the CWD, validates each
//!   `--CommandArgument` as JSON, and refuses `--CommandArgument` without
//!   `--Command`.
//! - `Extension` requires exactly one operation flag (`--ListExtensions`,
//!   `--InstallExtension`, `--UninstallExtension` or `--UpdateExtensions`) and
//!   refuses `--ShowVersions`/`--Category` on a non-list operation.
//! - `Tunnel` is refused with a typed error: tunnel forwarding is withheld and
//!   no tunnel backend exists.
//! - `MUST` cover every `CLI::Verb::Enum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not resolve the folders, run the extension operations or start the
//!   editor; the boot path (`Binary::Main::Entry`) and
//!   `ExtensionManagement::CLI` do.
//! - `--Wait` and `--ReuseWindow` are accepted launch flags; see
//!   `CLI::Verb` for their documented window semantics.
//!
//! Because: an exhaustive `match` over `CLI::Verb::Enum` means a new verb
//! cannot be parsed and then silently ignored.

pub mod Outcome;

/// Dispatch one parsed verb to the launch or extension-management outcome.
///
/// # Errors
///
/// Returns a refusal string for an unsupported flag, an invalid goto spec, a
/// non-JSON command argument, or an invalid extension-operation combination.
pub fn Fn(Verb:Option<CLIVerbEnum>) -> Result<Outcome::RunOutcomeEnum, String> {
	let Some(Verb) = Verb else {
		return Ok(Outcome::RunOutcomeEnum::Launch(
			Outcome::CLILaunchOutcomeRow::default(),
		));
	};

	match Verb {
		CLIVerbEnum::Open {
			Folder,
			Workspace,
			UserDataDir,
			ExtensionsDir,
			ExtensionDevelopmentPath,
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
		} => {
			if NewWindow {
				return Err(String::from(
					"--NewWindow is not supported: this host opens one main window per instance; start another instance with its own --user-data-dir instead"
				));
			}

			if Remote.is_some() {
				return Err(String::from(
					"--Remote is not supported: the desktop CLI does not open a remote window; remote workbenches run through the Remote route (LandRemoteURL) with the remote authority from VSCODE_REMOTE_NAME, and tunnel-forwarding is withheld"
				));
			}

			if Status {
				return Err(String::from(
					"--Status is not supported: process usage and diagnostics are served by the running app's IPC status commands; no standalone status owner exists yet"
				));
			}

			if Profile.is_some() {
				return Err(String::from(
					"--Profile is not supported: user-data profiles are not modelled; use --user-data-dir for an isolated profile root"
				));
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

			let Commands:Vec<crate::CLI::CommandInvocation::CLICommandInvocationRow> =
				Command
					.into_iter()
					.map(|ID| crate::CLI::CommandInvocation::CLICommandInvocationRow {
						ID,

						Arguments:Arguments.clone(),
					})
					.collect();

			let GotoTargets:Vec<crate::CLI::GotoTarget::CLIGotoTargetRow> = Goto
				.iter()
				.map(|Spec| crate::CLI::GotoTarget::Parse(Spec))
				.collect::<Result<Vec<_>, _>>()?;

			let DiffPaths:Vec<std::path::PathBuf> =
				Diff.iter().map(|Raw| AbsolutePathValue(Raw)).collect();

			if !DiffPaths.is_empty() && DiffPaths.len() != 2 {
				return Err(String::from(
					"--Diff expects exactly two paths",
				));
			}

			let MergePaths:Vec<std::path::PathBuf> =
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

			Ok(Outcome::RunOutcomeEnum::Launch(Outcome::CLILaunchOutcomeRow {
				Folder,
				Workspace,
				UserDataDir,
				ExtensionsDir,
				ExtensionDevelopmentPath,
				ExtensionTestsPath,
				Locale,
				DisableExtensions,
				DisableExtension,
				EnableProposedAPI,
				Goto:GotoTargets,
				Diff:DiffPaths,
				Merge:MergePaths,
				Wait,
				Commands,
				InspectExtensions:Inspect,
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
			UserDataDir,
			ExtensionsDir,
		} => {
			let Actions = u8::from(!InstallExtension.is_empty())
				+ u8::from(ListExtensions)
				+ u8::from(!UninstallExtension.is_empty())
				+ u8::from(UpdateExtensions);

			if Actions != 1 {
				return Err(String::from(
					"Extension expects exactly one of --ListExtensions, --InstallExtension, --UninstallExtension or --UpdateExtensions"
				));
			}

			if !ListExtensions && (ShowVersions || Category.is_some()) {
				return Err(String::from(
					"--ShowVersions and --Category only apply with --ListExtensions"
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
					UserDataDir,
					ExtensionsDir,
				},
			))
		},

		CLIVerbEnum::Tunnel => Err(String::from(
			"Tunnel is not supported: tunnel forwarding is withheld in this build (no code-tunnel CLI or GitHub session backend)"
		)),
	}
}

/// Resolves one path-shaped flag value against the current working directory.
fn AbsolutePathValue(Raw:&str) -> std::path::PathBuf {
	let Raw = Raw.trim();

	let Path = std::path::PathBuf::from(Raw);

	if Path.is_absolute() {
		return Path;
	}

	std::env::current_dir()
		.map(|CWD| CWD.join(&Path))
		.unwrap_or(Path)
}

use crate::CLI::Verb::CLIVerbEnum;
