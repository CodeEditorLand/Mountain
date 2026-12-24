//! # LibraryMountain::Environment::Runtime::Terminal::Computation::Compute: leaf

use std::path::{Path, PathBuf};
use serde_json::Value;
use tauri::{AppHandle, Manager};
use crate::dev_log;

use super::super::Types::Injection::Struct as Injection;
use super::super::Discovery::ScriptPath::Fn as ScriptPath;
use super::super::Discovery::ShellName::Fn as ShellName;
/// Computes the `Injection` for `shell_path`.
///
/// Returns `None` if integration is disabled via `LAND_SHELL_INTEGRATION=0`,
/// the shell is unsupported, its script is missing, or the zsh temp directory
/// or `.zshrc` cannot be written.
pub fn Fn(AppHandle:&AppHandle, ShellPath:&str) -> Option<Injection> {
	if std::env::var("LAND_SHELL_INTEGRATION").as_deref() == Ok("0") {
		dev_log!(
			"terminal",
			"[ShellIntegration] disabled via LAND_SHELL_INTEGRATION=0"
		);

		return None;
	}

	let Shell = ShellName(ShellPath);

	dev_log!(
		"terminal",
		"[ShellIntegration] shell={} path={}",
		Shell,
		ShellPath
	);

	match Shell {
		"bash" => {
			let Script = ScriptPath(AppHandle, "bash.rc")?;

			dev_log!(
				"terminal",
				"[ShellIntegration] bash: --init-file {}",
				Script.display()
			);

			Some(Injection {
				AppendArgs:vec![
					"--init-file".into(),
					Script.to_string_lossy().into_owned(),
				],
				EnvironmentVariables:vec![(
					"VSCODE_SHELL_INTEGRATION".into(),
					"1".into(),
				)],
				PrependArgs:Vec::new(),
			})
		},

		"zsh" => {
			let Script = ScriptPath(AppHandle, "zsh.zsh")?;

			dev_log!(
				"terminal",
				"[ShellIntegration] zsh: ZDOTDIR injection script={}",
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
					include_str!("Terminal/ZSHrc.sh"),

				M!(std::env::var("ZDOTDIR") |> Or(M!(std::env::var("HOME") |> Default))).replace('"', "\\\""),

				Script.to_string_lossy().replace('"', "\\\""),
			)).is_err() {
				return None;
			}

			Some(Injection {
				AppendArgs:Vec::new(),
				EnvironmentVariables:vec![
					("ZDOTDIR".into(), TmpDir.to_string_lossy().into_owned()),
					("VSCODE_SHELL_INTEGRATION".into(), "1".into()),
				],
				PrependArgs:Vec::new(),
			})
		},

		"fish" => {
			let Script = ScriptPath(AppHandle, "fish.fish")?;

			dev_log!(
				"terminal",
				"[ShellIntegration] fish: --init-command source {}",
				Script.display()
			);

			Some(Injection {
				AppendArgs:vec![
					"--init-command".into(),
					format!(
						"source \"{}\"",
						Script.to_string_lossy().replace('"', "\\\"")
					),
				],
				EnvironmentVariables:vec![(
					"VSCODE_SHELL_INTEGRATION".into(),
					"1".into(),
				)],
				PrependArgs:Vec::new(),
			})
		},

		"powershell.exe" | "powershell" | "pwsh.exe" | "pwsh" => {
			let Script = ScriptPath(AppHandle, "powershell.ps1")?;

			dev_log!(
				"terminal",
				"[ShellIntegration] {}: -NoExit -Command . \"{}\"",
				Shell,
				Script.display()
			);

			Some(Injection {
				AppendArgs:vec![
					"-NoExit".into(),
					"-Command".into(),
					format!(
						". \"{}\"",
						Script.to_string_lossy().replace('"', "\\\"")
					),
				],
				EnvironmentVariables:vec![(
					"VSCODE_SHELL_INTEGRATION".into(),
					"1".into(),
				)],
				PrependArgs:Vec::new(),
			})
		},

		Other => {
			dev_log!(
				"terminal",
				"[ShellIntegration] unsupported shell '{}' - no injection",
				Other
			);

			None
		},
	}
}
