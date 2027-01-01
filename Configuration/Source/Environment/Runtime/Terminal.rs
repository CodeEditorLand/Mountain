//! # LibraryMountain::Environment::Runtime::Terminal: shell integration injection for the integrated terminal
//!
//! ## Contract
//!
//! - `Compute(<AppHandle>, <ShellPath>) -> Option<Injection>`: resolves the
//!   resource-dir script
//!   `scripts/shell-integration/{bash.rc,zsh.zsh,fish.fish,powershell.ps1}` and
//!   returns an `Injection` setting `VSCODE_SHELL_INTEGRATION=1`.
//! - bash appends `--init-file <script>`; zsh writes a temp `ZDOTDIR` `.zshrc`
//!   that sources the script and exports `LAND_ORIG_ZDOTDIR`; fish appends
//!   `--init-command source "<script>"`; PowerShell appends `-NoExit -Command .
//!   "<script>"` (the same shape upstream uses for `powershell.exe`/`pwsh`).
//! - Refuses `LAND_SHELL_INTEGRATION=0`, a missing script, an unsupported shell
//!   or a temp-dir/`.zshrc` write failure with `None` (mechanism: `Option`).
//! - `MUST NOT` return an `Injection` for a shell other than `bash`, `zsh`,
//!   `fish`, `powershell` or `pwsh` after `ShellName` normalization (mechanism:
//!   `match` default arm).
//! - `ShellName(<ShellPath>) -> String`: the binary file name with a trailing
//!   `.exe` (any case) stripped and ASCII-lowercased, so `bash.exe`,
//!   `PowerShell.EXE` and `pwsh` all resolve to the same family name; a path
//!   without a file name yields an empty string.
//! - `PlatformKey() -> &'static str`: `windows`, `osx` or `linux` for the
//!   terminal platform-suffixed settings (`terminal.integrated.*.<platform>`).
//! - `FindExecutable(<Name>) -> Option<String>`: resolves an executable on
//!   `PATH` (Windows probes `PATHEXT`) or an existing absolute/relative path
//!   without spawning a process.
//! - `ResolveNamedShell(<Name>) -> Option<String>`: resolves a profile name to
//!   an executable on `PATH`; on Windows the `Git Bash` profile also probes the
//!   common Git for Windows install locations (`%ProgramFiles%`,
//!   `%ProgramW6432%`, `%ProgramFiles(x86)%` and `%LOCALAPPDATA%\Programs`
//!   under `Git/bin/bash.exe` and `Git/usr/bin/bash.exe`) before falling back
//!   to `PATH`.
//! - `ResolveDefaultProfile(<Platform>, <LegacyShell>, <LegacyShellArgs>,
//!   <DefaultProfileName>, <Profiles>) -> ResolvedProfile`: applies
//!   `terminal.integrated.shell.<platform>`, then
//!   `terminal.integrated.defaultProfile.<platform>` (a configured entry in
//!   `terminal.integrated.profiles.<platform>`, a known profile name such as
//!   `PowerShell`/`Command Prompt`/`Git Bash`/`bash`/`zsh`/`fish`/`cmd`, or a
//!   resolvable executable), then the platform default (`pwsh` -> `powershell`
//!   -> `cmd`/`%COMSPEC%` on Windows; `$SHELL` -> `bash` -> `zsh` -> `fish` ->
//!   `sh` elsewhere). Empty/missing settings fall through; a configured profile
//!   entry with a non-empty `path` wins over the known name mapping and carries
//!   its `args`.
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
//! - `ShellName` only strips a trailing `.exe` and folds case; versioned names
//!   such as `bash-5.2` or `python3.12` still do not match a shell family.
//! - Shell resolution only probes the filesystem (`PATH`, `PATHEXT`, absolute
//!   paths); it never executes a candidate shell to validate it, so a broken
//!   executable still resolves. A configured profile `path` is returned as
//!   written and is not checked for existence.

pub mod Computation;

pub mod Discovery;

pub mod Profiles;

pub mod Types;

pub(crate) use Computation::Compute::Fn as Compute;

pub(crate) use Discovery::{

	FindExecutable::Fn as FindExecutable,

	PlatformKey::Fn as PlatformKey,

	ResolveNamedShell::Fn as ResolveNamedShell,

	ScriptPath::Fn as ScriptPath,

	ShellName::Fn as ShellName,

	WindowsExecutableExtensions::Fn as WindowsExecutableExtensions,
};

pub(crate) use Profiles::{

	PlatformDefaultProfile::Fn as PlatformDefaultProfile,

	ProfileEntry::Fn as ProfileEntry,

	ResolveAutomationProfile::Fn as ResolveAutomationProfile,

	ResolveDefaultProfile::Fn as ResolveDefaultProfile,

	StringArrayOf::Fn as StringArrayOf,
};

pub(crate) use Types::Injection::TypesInjection as Injection;

pub(crate) use Common::Terminal::Resolve::Resolved as ResolvedProfile;
