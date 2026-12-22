//! # LibraryMountain::Environment::Terminal: shell integration injection for the integrated terminal
//!
//! ## Contract
//!
//! - `Compute(<AppHandle>, <ShellPath>) -> Option<Injection>`: resolves the
//!   resource-dir script
//!   `scripts/shell-integration/{bash.rc,zsh.zsh,fish.fish}` and returns an
//!   `Injection` setting `VSCODE_SHELL_INTEGRATION=1`.
//! - bash appends `--init-file <script>`; zsh writes a temp `ZDOTDIR` `.zshrc`
//!   that sources the script and exports `LAND_ORIG_ZDOTDIR`; fish appends
//!   `--init-command source "<script>"`.
//! - Refuses `LAND_SHELL_INTEGRATION=0`, a missing script, an unsupported shell
//!   or a temp-dir/`.zshrc` write failure with `None` (mechanism: `Option`).
//! - `MUST NOT` return an `Injection` for a shell other than `bash`, `zsh` or
//!   `fish` (mechanism: `match` default arm).
//!
//! ## Limits
//!
//! - The zsh temp directory `land-zsh-integration-<pid>` is never removed by
//!   this module.
//! - `ScriptPath` reads the bundled resource dir only; a missing resource dir
//!   or script yields `None`.
//! - `ShellName` matches the exact file name, so `bash.exe` or versioned names
//!   do not match.

use std::path::{Path, PathBuf};

use tauri::{AppHandle, Manager};

use crate::dev_log;

/// Describes how a shell integration script should be injected.
pub struct Injection {

	/// Additional environment variables to set before spawning the shell.
	pub EnvironmentVariables:Vec<(String, String)>,

	/// Extra arguments to prepend to the shell's argument list.
	pub PrependArgs:Vec<String>,

	/// Extra arguments to append to the shell's argument list.
	pub AppendArgs:Vec<String>,
}

/// Returns the resource-dir path for a named integration script.
fn ScriptPath(AppHandle:&AppHandle, Name:&str) -> Option<PathBuf> {

	let Base = AppHandle.path().resource_dir().ok()?;

	let Candidate = Base.join("scripts/shell-integration").join(Name);

	if Candidate.exists() {
		Some(Candidate)
	} else {
		dev_log!(
			"terminal",

			"[ShellIntegration] script not found at {} (bundled .app only)",

			Candidate.display()
		);

		None
	}
}

/// Returns the shell binary file name from a full path, or an empty string.
fn ShellName(ShellPath:&str) -> &str {

	Path::new(ShellPath).file_name().and_then(|N| N.to_str()).unwrap_or("")
}

/// Computes the `Injection` for `shell_path`.
///
/// Returns `None` if integration is disabled via `LAND_SHELL_INTEGRATION=0`,
/// the shell is unsupported, its script is missing, or the zsh temp directory
/// or `.zshrc` cannot be written.
pub fn Compute(AppHandle:&AppHandle, ShellPath:&str) -> Option<Injection> {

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
