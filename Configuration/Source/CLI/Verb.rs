//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of Mountain verbs, one variant per command
//!   spelling (`Open`, `Extension`, `Tunnel`).
//! - `Open` is the launch verb and carries the VS Code-compatible launch flags:
//!   folders/workspace, profile roots, development/test extension paths (the
//!   development path repeatable, with `--extensionDevelopmentKind`,
//!   `--extensionEnvironment` and `--debugId`), locale, extension
//!   disabling/proposed-API grants, goto/diff/merge targets, wait and window
//!   targeting, a post-restore workbench command, the extension-host and
//!   ptyhost/agenthost/sharedprocess inspector bindings, and the `--Remote` /
//!   `--Status` / `--Profile` flags that `CLI::Capability::Open` refuses: the
//!   CLI does not model remote window launch (remote workbenches run through
//!   the Remote route with the remote authority from `VSCODE_REMOTE_NAME`),
//!   process status, or user-data profiles.
//! - `Extension` dispatches headless extension management: `--ListExtensions`
//!   (`--ShowVersions`, `--Category`), `--InstallExtension` (`--PreRelease`,
//!   `--Force`), `--UninstallExtension` (`--Force`) and `--UpdateExtensions`;
//!   `--user-data-dir` / `--extensions-dir` pick the profile the operation acts
//!   on.
//! - `Tunnel` is the VS Code tunnel command spelling; the dispatcher refuses it
//!   because tunnel forwarding is withheld and no code-tunnel CLI or GitHub
//!   session backend exists.
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - Every long flag carries one lowercase alias so the VS Code spelling of the
//!   same flag parses (`--Goto`/`--goto`, `--NewWindow`/`--new-window`,
//!   `--InstallExtension`/`--install-extension`). Flags whose declared spelling
//!   is already the upstream camelCase spelling (`--extensionDevelopmentPath`,
//!   `--extensionDevelopmentKind`, `--extensionEnvironment`, `--debugId`) parse
//!   under exactly that upstream spelling; the ptyhost/agenthost/sharedprocess
//!   inspect pairs use the upstream lowercase hyphenated spelling.
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the boot path resolves the folders and executes the operations.
//! - `--Diff` takes exactly two values and `--Merge` exactly four values as one
//!   flag occurrence (VS Code spells them as a boolean flag followed by
//!   positional paths; the Mountain parser keeps every path a named flag
//!   value).
//! - The `Extension` verb is one action per invocation; the dispatcher refuses
//!   two operation flags at once instead of choosing a priority.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The Mountain verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {
	/// Launch the editor with the given folders, workspace and launch flags
	#[command(name = "Open")]
	Open {
		/// A folder to open as a workspace folder; repeatable
		#[arg(long = "Folder", short = 'F', alias = "folder")]
		Folder: Vec<PathBuf>,

		/// A `.code-workspace` file to open
		#[arg(long = "Workspace", alias = "workspace")]
		Workspace: Option<PathBuf>,

		/// VS Code-compatible profile root replacing Tauri's app-data
		/// directory
		#[arg(long = "user-data-dir", alias = "userDataDir")]
		UserDataDir: Option<PathBuf>,

		/// VS Code-compatible user-scope extensions directory
		#[arg(long = "extensions-dir", alias = "extensionsDir")]
		ExtensionsDir: Option<PathBuf>,

		/// VS Code-compatible development extension directory; repeatable (VS
		/// Code `--extensionDevelopmentPath` is `string[]`)
		#[arg(long = "extensionDevelopmentPath")]
		ExtensionDevelopmentPath: Vec<PathBuf>,

		/// Extension kind per development extension path (VS Code
		/// `--extensionDevelopmentKind`: `ui`, `workspace` or `web`);
		/// repeatable
		#[arg(long = "extensionDevelopmentKind", value_name = "KIND")]
		ExtensionDevelopmentKind: Vec<String>,

		/// JSON-stringified `Record<string, string>` passed to the
		/// extension-host debug environment (VS Code `--extensionEnvironment`)
		#[arg(long = "extensionEnvironment", value_name = "JSON")]
		ExtensionEnvironment: Option<String>,

		/// Debug identifier passed beside the extension-host inspector binding
		/// (VS Code `--debugId`)
		#[arg(long = "debugId", value_name = "ID")]
		DebugId: Option<String>,

		/// Extension-test runner path handed to the extension host
		#[arg(long = "ExtensionTestsPath", alias = "extensionTestsPath")]
		ExtensionTestsPath: Option<PathBuf>,

		/// VS Code-compatible UI locale override
		#[arg(long = "locale")]
		Locale: Option<String>,

		/// Disable every non-builtin extension for this launch
		#[arg(long = "disable-extensions")]
		DisableExtensions: bool,

		/// Disable one extension for this launch only; repeatable
		#[arg(long = "DisableExtension", alias = "disable-extension")]
		DisableExtension: Vec<String>,

		/// Allow proposed APIs for one extension for this launch only;
		/// repeatable
		#[arg(long = "EnableProposedAPI", alias = "enable-proposed-api")]
		EnableProposedAPI: Vec<String>,

		/// Open one file at `FILE(:LINE(:CHARACTER))`; repeatable (VS Code
		/// `--goto`)
		#[arg(
			long = "Goto",
			short = 'g',
			alias = "goto",
			value_name = "FILE:LINE:CHARACTER"
		)]
		Goto: Vec<String>,

		/// Compare two files in the diff editor (VS Code `--diff`)
		#[arg(long = "Diff", short = 'd', alias = "diff", num_args = 2, value_names = ["LEFT", "RIGHT"])]
		Diff: Vec<String>,

		/// Three-way merge of two modified files, their common base and the
		/// result file (VS Code `--merge`)
		#[arg(long = "Merge", short = 'm', alias = "merge", num_args = 4, value_names = ["PATH1", "PATH2", "BASE", "RESULT"])]
		Merge: Vec<String>,

		/// Wait for the launched files/window to close before the launch
		/// process returns (VS Code `--wait`)
		#[arg(long = "Wait", short = 'w', alias = "wait")]
		Wait: bool,

		/// Force a new window (VS Code `--new-window`); refused because one
		/// main window is modelled per instance
		#[arg(long = "NewWindow", short = 'n', alias = "new-window")]
		NewWindow: bool,

		/// Reuse the running instance's window (VS Code `--reuse-window`);
		/// this is the default single-instance behaviour
		#[arg(long = "ReuseWindow", short = 'r', alias = "reuse-window")]
		ReuseWindow: bool,

		/// Workbench command to execute once the workbench is restored;
		/// repeatable
		#[arg(long = "Command", alias = "command", value_name = "COMMAND")]
		Command: Vec<String>,

		/// JSON argument for `--Command`; repeatable, applied to every named
		/// command
		#[arg(
			long = "CommandArgument",
			alias = "command-argument",
			value_name = "JSON"
		)]
		CommandArgument: Vec<String>,

		/// Remote authority (VS Code `--remote`); refused because no remote
		/// authority owner exists
		#[arg(long = "Remote", alias = "remote", value_name = "AUTHORITY")]
		Remote: Option<String>,

		/// Print process usage and diagnostics (VS Code `--status`); refused
		/// because no standalone status owner exists
		#[arg(long = "Status", short = 's', alias = "status")]
		Status: bool,

		/// Open with the named profile (VS Code `--profile`); refused because
		/// user-data profiles are not modelled
		#[arg(long = "Profile", alias = "profile", value_name = "NAME")]
		Profile: Option<String>,

		/// Inspect the extension host on a TCP port (VS Code
		/// `--inspect-extensions`)
		#[arg(long = "InspectExtensions", alias = "inspect-extensions", num_args = 0..=1, default_missing_value = "5870", value_name = "PORT")]
		InspectExtensions: Option<String>,

		/// Inspect the extension host and pause on start (VS Code
		/// `--inspect-brk-extensions`)
		#[arg(long = "InspectBreakExtensions", alias = "inspect-brk-extensions", num_args = 0..=1, default_missing_value = "5870", value_name = "PORT")]
		InspectBreakExtensions: Option<String>,

		/// Inspect the pty host on a TCP port (VS Code `--inspect-ptyhost`)
		#[arg(long = "inspect-ptyhost", num_args = 0..=1, default_missing_value = "5877", value_name = "PORT")]
		InspectPtyHost: Option<String>,

		/// Inspect the pty host and pause on start (VS Code
		/// `--inspect-brk-ptyhost`)
		#[arg(long = "inspect-brk-ptyhost", num_args = 0..=1, default_missing_value = "5877", value_name = "PORT")]
		InspectBreakPtyHost: Option<String>,

		/// Inspect the agent host on a TCP port (VS Code
		/// `--inspect-agenthost`)
		#[arg(long = "inspect-agenthost", num_args = 0..=1, default_missing_value = "5878", value_name = "PORT")]
		InspectAgentHost: Option<String>,

		/// Inspect the agent host and pause on start (VS Code
		/// `--inspect-brk-agenthost`)
		#[arg(long = "inspect-brk-agenthost", num_args = 0..=1, default_missing_value = "5878", value_name = "PORT")]
		InspectBreakAgentHost: Option<String>,

		/// Inspect the shared process on a TCP port (VS Code
		/// `--inspect-sharedprocess`)
		#[arg(long = "inspect-sharedprocess", num_args = 0..=1, default_missing_value = "5879", value_name = "PORT")]
		InspectSharedProcess: Option<String>,

		/// Inspect the shared process and pause on start (VS Code
		/// `--inspect-brk-sharedprocess`)
		#[arg(long = "inspect-brk-sharedprocess", num_args = 0..=1, default_missing_value = "5879", value_name = "PORT")]
		InspectBreakSharedProcess: Option<String>,
	},

	/// Manage installed extensions: list, install, uninstall or update
	#[command(name = "Extension")]
	Extension {
		/// Install or update extensions from `publisher.name[@version]` or a
		/// `.vsix` path (VS Code `--install-extension`); repeatable
		#[arg(
			long = "InstallExtension",
			alias = "install-extension",
			value_name = "EXTENSION_OR_VSIX"
		)]
		InstallExtension: Vec<String>,

		/// List installed user extensions (VS Code `--list-extensions`)
		#[arg(long = "ListExtensions", alias = "list-extensions")]
		ListExtensions: bool,

		/// Uninstall extensions by identifier or `.vsix` path (VS Code
		/// `--uninstall-extension`); repeatable
		#[arg(
			long = "UninstallExtension",
			alias = "uninstall-extension",
			value_name = "EXTENSION"
		)]
		UninstallExtension: Vec<String>,

		/// Update installed extensions to their latest compatible version
		/// (VS Code `--update-extensions`)
		#[arg(long = "UpdateExtensions", alias = "update-extensions")]
		UpdateExtensions: bool,

		/// Include the version in `--ListExtensions` output (VS Code
		/// `--show-versions`)
		#[arg(long = "ShowVersions", alias = "show-versions")]
		ShowVersions: bool,

		/// Filter `--ListExtensions` by category (VS Code `--category`)
		#[arg(long = "Category", alias = "category", value_name = "CATEGORY")]
		Category: Option<String>,

		/// Install the pre-release version (VS Code `--pre-release`)
		#[arg(long = "PreRelease", alias = "pre-release")]
		PreRelease: bool,

		/// Override the already-installed / newer-version refusal (VS Code
		/// `--force`)
		#[arg(long = "Force", alias = "force")]
		Force: bool,

		/// Profile root the operation reads/writes (VS Code `--user-data-dir`)
		#[arg(long = "user-data-dir", alias = "userDataDir")]
		UserDataDir: Option<PathBuf>,

		/// User-scope extensions directory the operation reads/writes (VS Code
		/// `--extensions-dir`)
		#[arg(long = "extensions-dir", alias = "extensionsDir")]
		ExtensionsDir: Option<PathBuf>,
	},

	/// Make this machine reachable through a secure tunnel; refused because
	/// tunnel forwarding is withheld and no tunnel backend exists
	#[command(name = "Tunnel")]
	Tunnel,
}

use std::path::PathBuf;

use clap::Subcommand;
