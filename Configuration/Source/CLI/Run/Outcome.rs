//! # CLI::Run::Outcome: what one parsed verb asks the process to do
//!
//! ## Contract
//!
//! - `RunOutcomeEnum`: either `Launch(CLILaunchOutcomeRow)` - open or reuse the
//!   editor with the parsed folders, launch targets and overrides - or
//!   `Extension(CLIExtensionOutcomeRow)` - a headless extension-management
//!   operation that exits without opening a window.
//! - `CLILaunchOutcomeRow` carries the explicit folders and workspace file, the
//!   launch overrides (including the repeatable `--extensionDevelopmentPath`
//!   list, `--extensionDevelopmentKind`, `--extensionEnvironment`, `--debugId`
//!   and the ptyhost/agenthost/sharedprocess inspect bindings), the typed goto
//!   targets, the two-value diff paths, the four-value merge paths, the wait
//!   flag, the post-restore command invocations and the extension-host
//!   inspector binding.
//! - `CLIExtensionOutcomeRow` carries one management action (`ListExtensions`,
//!   `InstallExtension`, `UninstallExtension` or `UpdateExtensions`) with its
//!   option flags and the profile roots the operation acts on.
//! - `MUST` carry the folders, workspace file and launch targets as owned
//!   values (mechanism: `Vec<PathBuf>` / `Option<PathBuf>` / typed rows).
//! - `Default` is the declared `Open` launch with no folders and no flags,
//!   which the dispatcher returns for a bare invocation.
//!
//! ## Limits
//!
//! - Carries no behaviour; `Binary::Main::Entry` acts on it and
//!   `ExtensionManagement::CLI` executes the extension outcome.
//!
//! Because: the launcher arguments are one value the boot path reads before
//! the window exists.

/// What one parsed `Open` verb asks the editor to open and configure.
#[derive(Debug, Clone, Default)]
pub struct CLILaunchOutcomeRow {
	/// Folders passed with `--Folder`; empty when none were given.
	pub Folder: Vec<std::path::PathBuf>,

	/// The `.code-workspace` file passed with `--Workspace`.
	pub Workspace: Option<std::path::PathBuf>,

	/// Profile root passed with `--user-data-dir`.
	pub UserDataDir: Option<std::path::PathBuf>,

	/// User-scope extensions root passed with `--extensions-dir`.
	pub ExtensionsDir: Option<std::path::PathBuf>,

	/// Development extension roots passed with `--extensionDevelopmentPath`;
	/// one element per occurrence in argv order.
	pub ExtensionDevelopmentPath: Vec<std::path::PathBuf>,

	/// Extension-kind override passed with `--extensionDevelopmentKind`; one
	/// element per occurrence, kept in raw upstream spelling (the consumer
	/// maps `ui`/`workspace`/`web`, any other value to `workspace`).
	pub ExtensionDevelopmentKind: Vec<String>,

	/// Extension-test runner path passed with `--ExtensionTestsPath`.
	pub ExtensionTestsPath: Option<std::path::PathBuf>,

	/// UI locale passed with `--locale`.
	pub Locale: Option<String>,

	/// Whether `--disable-extensions` was passed.
	pub DisableExtensions: bool,

	/// Extensions disabled for this launch only (`--DisableExtension`).
	pub DisableExtension: Vec<String>,

	/// Extensions granted proposed APIs for this launch only
	/// (`--EnableProposedAPI`).
	pub EnableProposedAPI: Vec<String>,

	/// Files opened at a line/character (`--Goto`).
	pub Goto: Vec<crate::CLI::GotoTarget::CLIGotoTargetRow>,

	/// Diff pair passed with `--Diff`; empty or exactly two paths.
	pub Diff: Vec<std::path::PathBuf>,

	/// Merge quadruple passed with `--Merge`; empty or exactly four paths.
	pub Merge: Vec<std::path::PathBuf>,

	/// Whether `--Wait` was passed.
	pub Wait: bool,

	/// Workbench commands to execute once the workbench is restored
	/// (`--Command`).
	pub Commands: Vec<crate::CLI::CommandInvocation::CLICommandInvocationRow>,

	/// Extension-host inspector binding (`--InspectExtensions` /
	/// `--InspectBreakExtensions`).
	pub InspectExtensions:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// Pty host inspector binding (`--inspect-ptyhost` /
	/// `--inspect-brk-ptyhost`).
	pub InspectPtyHost:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// Agent host inspector binding (`--inspect-agenthost` /
	/// `--inspect-brk-agenthost`).
	pub InspectAgentHost:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// Shared process inspector binding (`--inspect-sharedprocess` /
	/// `--inspect-brk-sharedprocess`).
	pub InspectSharedProcess:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// Upstream `IExtensionHostDebugParams.debugId` (`--debugId`).
	pub DebugId: Option<String>,

	/// Upstream extension-host debug environment (`--extensionEnvironment`),
	/// as the raw JSON-stringified string map; the consumer parses it.
	pub ExtensionEnvironment: Option<String>,
}

/// What one parsed `Extension` verb asks the headless manager to do.
#[derive(Debug, Clone, Default)]
pub struct CLIExtensionOutcomeRow {
	/// Extension specs installed from `publisher.name[@version]` or `.vsix`.
	pub InstallExtension: Vec<String>,

	/// Whether installed user extensions are listed.
	pub ListExtensions: bool,

	/// Extension identifiers or `.vsix` paths to uninstall.
	pub UninstallExtension: Vec<String>,

	/// Whether installed extensions are updated to the latest compatible
	/// version.
	pub UpdateExtensions: bool,

	/// Whether the version is included in `--ListExtensions` output.
	pub ShowVersions: bool,

	/// Category filter for `--ListExtensions`.
	pub Category: Option<String>,

	/// Whether a pre-release version is installed.
	pub PreRelease: bool,

	/// Whether an already-installed/newer refusal is overridden.
	pub Force: bool,

	/// Profile root the operation acts on (`--user-data-dir`).
	pub UserDataDir: Option<std::path::PathBuf>,

	/// User-scope extensions root the operation acts on (`--extensions-dir`).
	pub ExtensionsDir: Option<std::path::PathBuf>,
}

/// What one parsed verb asks the process to do.
#[derive(Debug, Clone)]
pub enum RunOutcomeEnum {
	/// Launch or reuse the editor with these folders, targets and overrides.
	Launch(CLILaunchOutcomeRow),

	/// Run one headless extension-management operation and exit.
	Extension(CLIExtensionOutcomeRow),
}
