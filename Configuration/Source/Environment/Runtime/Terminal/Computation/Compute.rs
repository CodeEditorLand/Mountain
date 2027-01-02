//! # LibraryMountain::Environment::Runtime::Terminal::Computation::Compute: computes the `Injection` for `shell_path`
//!
//! Thin adapter over `Common::Terminal::Table::Shell::Rows::Const` integration
//! recipes: the registry owns which shell families receive shell integration
//! and how.

/// Computes the `Injection` for `shell_path`.
///
/// Returns `None` if integration is disabled via `LAND_SHELL_INTEGRATION=0`,
/// the shell is unsupported, its script is missing, or the zsh temp directory
/// or `.zshrc` cannot be written.
pub fn Fn(AppHandle: &AppHandle, ShellPath: &str) -> Option<Injection> {
	let Gate = Common::Terminal::Table::Environment::EnvironmentOfSymbol::Fn(
		"LandShellIntegrationGate",
	)?;

	if Hosted::Environment::Read::String(Gate.Key).as_deref()
		== Some(Gate.Value)
	{
		dev_log!("terminal", "[ShellIntegration] disabled via {}=0", Gate.Key);

		return None;
	}

	let Shell = ShellName(ShellPath);

	dev_log!(
		"terminal",
		"[ShellIntegration] shell={} path={}",
		Shell,
		ShellPath
	);

	let Some(Integration) =
		Common::Terminal::Table::Shell::ShellOfID::Fn(&Shell)
			.and_then(|Row| Row.Integration)
	else {
		dev_log!(
			"terminal",
			"[ShellIntegration] unsupported shell '{}' - no injection",
			Shell
		);

		return None;
	};

	let EnvRow = Common::Terminal::Table::Environment::EnvironmentOfSymbol::Fn(
		"VSCodeShellIntegration",
	)?;

	let IntegrationEnvironment = |Extra: Vec<(String, String)>| {
		let mut Environment =
			vec![(EnvRow.Key.to_string(), EnvRow.Value.to_string())];

		Environment.extend(Extra);

		Environment
	};

	match Integration.Kind {
		Common::Terminal::Shell::InjectionKind::ArgumentsAfter => {
			let Script = ScriptPath(AppHandle, Integration.Script)?;

			dev_log!(
				"terminal",
				"[ShellIntegration] {}: --init-file {}",
				Shell,
				Script.display()
			);

			Some(Injection {
				AppendArgs: vec![
					"--init-file".into(),
					Script.to_string_lossy().into_owned(),
				],
				EnvironmentVariables: IntegrationEnvironment(Vec::new()),
				PrependArgs: Vec::new(),
			})
		},

		Common::Terminal::Shell::InjectionKind::InitCommand => {
			let Script = ScriptPath(AppHandle, Integration.Script)?;

			dev_log!(
				"terminal",
				"[ShellIntegration] {}: --init-command source {}",
				Shell,
				Script.display()
			);

			Some(Injection {
				AppendArgs: vec![
					"--init-command".into(),
					format!(
						"source \"{}\"",
						Script.to_string_lossy().replace('"', "\\\"")
					),
				],
				EnvironmentVariables: IntegrationEnvironment(Vec::new()),
				PrependArgs: Vec::new(),
			})
		},

		Common::Terminal::Shell::InjectionKind::ZdotDirectory => {
			let Script = ScriptPath(AppHandle, Integration.Script)?;

			dev_log!(
				"terminal",
				"[ShellIntegration] {}: ZDOTDIR injection script={}",
				Shell,
				Script.display()
			);

			// Create a temporary ZDOTDIR containing a .zshrc that sources our
			// script. Preserve the user's original ZDOTDIR so the integration
			// script can re-source their config.
			let TmpDir = std::env::temp_dir()
				.join(format!("land-zsh-integration-{}", std::process::id()));

			if std::fs::create_dir_all(&TmpDir).is_err() {
				return None;
			}

			// Write a minimal .zshrc that forwards to our integration script.
			// Do not set `LAND_SHELL_INTEGRATION_ACTIVE` here: the
			// integration script sets that guard itself before sourcing
			// the user's `.zshrc`. Setting it first made `zsh.zsh` return
			// immediately and the user's config never loaded.
			if std::fs::write(
				&TmpDir.join(".zshrc"),

				format!(
					include_str!("../ZSHrc.template"),

				M!(Hosted::Environment::Read::String("ZDOTDIR") |> Or(M!(Hosted::Environment::Read::String("HOME") |> Default))).replace('"', "\\\""),

				Script.to_string_lossy().replace('"', "\\\""),
			)).is_err() {
				return None;
			}

			Some(Injection {
				AppendArgs: Vec::new(),
				EnvironmentVariables: IntegrationEnvironment(vec![(
					"ZDOTDIR".into(),
					TmpDir.to_string_lossy().into_owned(),
				)]),
				PrependArgs: Vec::new(),
			})
		},

		Common::Terminal::Shell::InjectionKind::PowerShell => {
			let Script = ScriptPath(AppHandle, Integration.Script)?;

			dev_log!(
				"terminal",
				"[ShellIntegration] {}: -NoExit -Command . \"{}\"",
				Shell,
				Script.display()
			);

			Some(Injection {
				AppendArgs: vec![
					"-NoExit".into(),
					"-Command".into(),
					format!(
						". \"{}\"",
						Script.to_string_lossy().replace('"', "\\\"")
					),
				],
				EnvironmentVariables: IntegrationEnvironment(Vec::new()),
				PrependArgs: Vec::new(),
			})
		},
	}
}

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
use super::super::{
	Discovery::{ScriptPath::Fn as ScriptPath, ShellName::Fn as ShellName},
	Types::Injection::TypesInjection as Injection,
};
