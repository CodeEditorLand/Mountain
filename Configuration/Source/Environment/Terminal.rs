//! # LibraryMountain::Environment::Terminal: shell integration injection for the integrated terminal
//!
//! ## Contract
//!
//! - `Compute(<AppHandle>, <ShellPath>) -> Option<Injection>`: resolves the
//!   resource-dir script
//!   `scripts/shell-integration/{bash.rc,zsh.zsh,fish.fish,powershell.ps1}`
//!   and returns an `Injection` setting `VSCODE_SHELL_INTEGRATION=1`.
//! - bash appends `--init-file <script>`; zsh writes a temp `ZDOTDIR` `.zshrc`
//!   that sources the script and exports `LAND_ORIG_ZDOTDIR`; fish appends
//!   `--init-command source "<script>"`; PowerShell appends `-NoExit -Command
//!   . "<script>"` (the same shape upstream uses for `powershell.exe`/`pwsh`).
//! - Refuses `LAND_SHELL_INTEGRATION=0`, a missing script, an unsupported shell
//!   or a temp-dir/`.zshrc` write failure with `None` (mechanism: `Option`).
//! - `MUST NOT` return an `Injection` for a shell other than `bash`, `zsh`,
//!   `fish`, `powershell.exe`, `powershell`, `pwsh.exe` or `pwsh`
//!   (mechanism: `match` default arm).
//! - `PlatformKey() -> &'static str`: `windows`, `osx` or `linux` for the
//!   terminal platform-suffixed settings (`terminal.integrated.*.<platform>`).
//! - `FindExecutable(<Name>) -> Option<String>`: resolves an executable on
//!   `PATH` (Windows probes `PATHEXT`) or an existing absolute/relative path
//!   without spawning a process.
//! - `ResolveDefaultProfile(<Platform>, <LegacyShell>, <LegacyShellArgs>,
//!   <DefaultProfileName>, <Profiles>) -> ResolvedProfile`: applies
//!   `terminal.integrated.shell.<platform>`, then
//!   `terminal.integrated.defaultProfile.<platform>` (a configured entry in
//!   `terminal.integrated.profiles.<platform>`, a known profile name such as
//!   `PowerShell`/`Command Prompt`/`Git Bash`/`bash`/`zsh`/`fish`/`cmd`, or a
//!   resolvable executable), then the platform default (`pwsh` ->
//!   `powershell` -> `cmd`/`%COMSPEC%` on Windows; `$SHELL` -> `bash` ->
//!   `zsh` -> `fish` -> `sh` elsewhere). Empty/missing settings fall through;
//!   a configured profile entry with a non-empty `path` wins over the known
//!   name mapping and carries its `args`.
//! - `ResolveAutomationProfile(<Automation>, <Default>) -> ResolvedProfile`:
//!   uses `terminal.integrated.automationProfile.<platform>` (`{ path, args,
//!   name }`) when it has a non-empty `path`, otherwise the default profile.
//!
//! ## Limits
//!
//! - The zsh temp directory `land-zsh-integration-<pid>` is never removed by
//!   this module.
//! - `ScriptPath` reads the bundled resource dir only; a missing resource dir
//!   or script yields `None`.
//! - `ShellName` matches the exact file name, so `bash.exe` or versioned names
//!   do not match.
//! - Shell resolution only probes the filesystem (`PATH`, `PATHEXT`, absolute
//!   paths); it never executes a candidate shell to validate it, so a broken
//!   executable still resolves. A configured profile `path` is returned as
//!   written and is not checked for existence.

use std::path::{Path, PathBuf};

use serde_json::Value;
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

/// A terminal profile resolved from configuration or platform defaults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedProfile {
	/// Human-readable profile name (for example `PowerShell` or `bash`).
	pub Name:String,

	/// Executable path or command name used to spawn the shell.
	pub Path:String,

	/// Extra arguments configured for the profile.
	pub Args:Vec<String>,
}

/// Returns the terminal platform key used by the platform-suffixed settings.
pub fn PlatformKey() -> &'static str {
	if cfg!(windows) {
		"windows"
	} else if cfg!(target_os = "macos") {
		"osx"
	} else {
		"linux"
	}
}

/// Returns the executable extensions probed on Windows, lower-cased.
fn WindowsExecutableExtensions() -> Vec<String> {
	let Raw = std::env::var("PATHEXT")
		.unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());

	let Extensions:Vec<String> = Raw
		.split(';')
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_lowercase())
		.collect();

	if Extensions.is_empty() {
		vec![
			".com".to_string(),
			".exe".to_string(),
			".bat".to_string(),
			".cmd".to_string(),
		]
	} else {
		Extensions
	}
}

/// Resolves `Name` as an existing path or an executable on `PATH`.
///
/// Never spawns a process; only checks file existence.
pub fn FindExecutable(Name:&str) -> Option<String> {
	if Name.is_empty() {
		return None;
	}

	let Candidate = Path::new(Name);

	if Candidate.is_absolute()
		|| Name.contains('/')
		|| Name.contains('\\')
	{
		return if Candidate.is_file() {
			Some(Name.to_string())
		} else {
			None
		};
	}

	let Paths = std::env::var_os("PATH")?;

	for Directory in std::env::split_paths(&Paths) {
		if cfg!(windows) {
			let Extensions = WindowsExecutableExtensions();

			let Lower = Name.to_lowercase();

			if Extensions.iter().any(|Ext| Lower.ends_with(Ext)) {
				let Direct = Directory.join(Name);

				if Direct.is_file() {
					return Some(Direct.to_string_lossy().into_owned());
				}
			}

			for Extension in &Extensions {
				let Direct =
					Directory.join(format!("{}{}", Name, Extension));

				if Direct.is_file() {
					return Some(Direct.to_string_lossy().into_owned());
				}
			}
		} else {
			let Direct = Directory.join(Name);

			if Direct.is_file() {
				return Some(Direct.to_string_lossy().into_owned());
			}
		}
	}

	None
}

/// Resolves a profile name to its executable.
fn ResolveNamedShell(Name:&str) -> Option<String> {
	let Key = Name.trim().to_lowercase();

	if matches!(
		Key.as_str(),
		"command prompt" | "cmd" | "cmd.exe"
	) {
		if let Ok(Comspec) = std::env::var("COMSPEC") {
			if !Comspec.is_empty() {
				return Some(Comspec);
			}
		}

		return FindExecutable("cmd");
	}

	let Candidates:&[&str] = match Key.as_str() {
		"powershell" | "powershell core" | "pwsh" | "pwsh.exe" => {
			if cfg!(windows) {
				&["pwsh", "powershell"]
			} else {
				&["pwsh"]
			}
		},

		"windows powershell" | "powershell.exe" => &["powershell"],

		"git bash" | "bash" | "bash.exe" => &["bash"],

		"zsh" | "zsh.exe" => &["zsh"],

		"fish" | "fish.exe" => &["fish"],

		"sh" | "sh.exe" => &["sh"],

		_ => return FindExecutable(Name),
	};

	for Candidate in Candidates {
		if let Some(Found) = FindExecutable(Candidate) {
			return Some(Found);
		}
	}

	None
}

/// Returns the platform default shell profile.
pub fn PlatformDefaultProfile(Platform:&str) -> Option<ResolvedProfile> {
	if Platform == "windows" {
		for (Executable, Name) in [
			("pwsh", "PowerShell"),
			("powershell", "Windows PowerShell"),
			("cmd", "Command Prompt"),
		] {
			if let Some(Path) = FindExecutable(Executable) {
				return Some(ResolvedProfile {
					Args:Vec::new(),
					Name:Name.to_string(),
					Path,
				});
			}
		}

		if let Ok(Comspec) = std::env::var("COMSPEC") {
			if !Comspec.is_empty() {
				return Some(ResolvedProfile {
					Args:Vec::new(),
					Name:"Command Prompt".to_string(),
					Path:Comspec,
				});
			}
		}

		return Some(ResolvedProfile {
			Args:Vec::new(),
			Name:"Command Prompt".to_string(),
			Path:"cmd.exe".to_string(),
		});
	}

	if let Ok(Shell) = std::env::var("SHELL") {
		if !Shell.is_empty() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:ShellName(&Shell).to_string(),
				Path:Shell,
			});
		}
	}

	for (Executable, Name) in [
		("bash", "bash"),
		("zsh", "zsh"),
		("fish", "fish"),
		("sh", "sh"),
	] {
		if let Some(Path) = FindExecutable(Executable) {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path,
			});
		}
	}

	for (Candidate, Name) in [
		("/bin/bash", "bash"),
		("/bin/zsh", "zsh"),
		("/usr/bin/fish", "fish"),
		("/bin/sh", "sh"),
	] {
		if Path::new(Candidate).is_file() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path:Candidate.to_string(),
			});
		}
	}

	None
}

/// Reads a JSON string array (for example a profile's `args`).
fn StringArrayOf(Value:Option<&Value>) -> Vec<String> {
	Value
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

/// Reads one named entry from `terminal.integrated.profiles.<platform>`.
fn ProfileEntry(Profiles:Option<&Value>, Name:&str) -> Option<ResolvedProfile> {
	let Entry = Profiles?.as_object()?.get(Name)?;

	if Entry.is_null() {
		return None;
	}

	if let Some(Path) = Entry.as_str() {
		if !Path.is_empty() {
			return Some(ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path:Path.to_string(),
			});
		}
	}

	let Path = Entry.get("path").and_then(Value::as_str)?;

	if Path.is_empty() {
		return None;
	}

	Some(ResolvedProfile {
		Args:StringArrayOf(Entry.get("args")),
		Name:Name.to_string(),
		Path:Path.to_string(),
	})
}

/// Resolves the default profile from legacy shell settings, the configured
/// default profile name and platform defaults.
pub fn ResolveDefaultProfile(
	Platform:&str,

	LegacyShell:Option<&str>,

	LegacyShellArgs:Option<&[String]>,

	DefaultProfileName:Option<&str>,

	Profiles:Option<&Value>,
) -> ResolvedProfile {
	if let Some(Path) = LegacyShell.filter(|Each| !Each.is_empty()) {
		return ResolvedProfile {
			Args:LegacyShellArgs
				.map(|Each| Each.to_vec())
				.unwrap_or_default(),
			Name:ShellName(Path).to_string(),
			Path:Path.to_string(),
		};
	}

	if let Some(Name) = DefaultProfileName.filter(|Each| !Each.is_empty()) {
		if let Some(Profile) = ProfileEntry(Profiles, Name) {
			return Profile;
		}

		if let Some(Path) = ResolveNamedShell(Name) {
			return ResolvedProfile {
				Args:Vec::new(),
				Name:Name.to_string(),
				Path,
			};
		}
	}

	PlatformDefaultProfile(Platform).unwrap_or_else(|| {
		if Platform == "windows" {
			ResolvedProfile {
				Args:Vec::new(),
				Name:"Command Prompt".to_string(),
				Path:"cmd.exe".to_string(),
			}
		} else {
			ResolvedProfile {
				Args:Vec::new(),
				Name:"sh".to_string(),
				Path:"sh".to_string(),
			}
		}
	})
}

/// Resolves the automation profile, falling back to the default profile.
pub fn ResolveAutomationProfile(
	Automation:Option<&Value>,
	Default:&ResolvedProfile,
) -> ResolvedProfile {
	if let Some(Value::Object(Object)) = Automation {
		if let Some(Path) = Object
			.get("path")
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
		{
			return ResolvedProfile {
				Args:StringArrayOf(Object.get("args")),
				Name:Object
					.get("name")
					.and_then(Value::as_str)
					.unwrap_or("Automation")
					.to_string(),
				Path:Path.to_string(),
			};
		}
	}

	Default.clone()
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
