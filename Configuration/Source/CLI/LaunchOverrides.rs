//! # CLI::LaunchOverrides: process-level launch overrides parsed from the CLI
//!
//! ## Contract
//!
//! - `CLILaunchOverrides` carries the optional VS Code-compatible launch
//!   overrides: `ProfileDirs` (`CLI::ProfileDirs::CLIProfileDirs`: `UserDataDir`
//!   `--user-data-dir`, `ExtensionsDir` `--extensions-dir`),
//!   `ExtensionDevelopmentPath`
//!   (`--extensionDevelopmentPath`, repeatable), `ExtensionDevelopmentKind`
//!   (`--extensionDevelopmentKind`, repeatable), `ExtensionTestsPath`
//!   (`--ExtensionTestsPath`), `Locale` (`--locale`), `DisableExtensions`
//!   (`--disable-extensions`), `DisableExtension` (`--DisableExtension`),
//!   `EnableProposedAPI` (`--EnableProposedAPI`), `InspectExtensions`
//!   (`--InspectExtensions` / `--InspectBreakExtensions`), `InspectPtyHost`,
//!   `InspectAgentHost`, `InspectSharedProcess` (their upstream inspect pairs),
//!   `DebugId` (`--debugId`) and `ExtensionEnvironment`
//!   (`--extensionEnvironment`, a JSON-stringified string map).
//! - `Set(Struct)` stores the first parsed value in a `OnceLock`; `Get()`
//!   returns the stored value or an all-`None`/`false`/empty default when the
//!   boot path has not published any override.
//! - `MUST` keep the first write so a later caller cannot replace the launch
//!   options chosen at boot (mechanism: `OnceLock::set`).
//!
//! ## Limits
//!
//! - Holds no behaviour and does not validate paths, locale spelling or flag
//!   combinations; consumers own resolution and fallback to their environment
//!   keys when a field is `None`.
//! - Environment-only launches leave every field unset; consumers read their
//!   existing environment keys (`USER_DATA_PATH`, `Lodge`, `Probe`, `VSLANG`,
//!   `DisableExtensions`) directly.
//! - `ExtensionDevelopmentKind` is not normalized here; consumers use the
//!   upstream map (`ui`/`workspace`/`web`, any other value `workspace`).
//! - `InspectPtyHost`, `InspectAgentHost` and `InspectSharedProcess` bind the
//!   upstream ptyhost/agenthost/sharedprocess inspect pairs; no Mountain launch
//!   owner spawns those child processes yet, so the bindings are carried for a
//!   consumer that does.
//! - `DisableExtension` and `EnableProposedAPI` are launch-scoped (not
//!   persisted), matching VS Code's `--disable-extension` /
//!   `--enable-proposed-api`; the disable list is appended beside the
//!   `DisableExtensions` switch in the sandbox configuration's `userEnv`.

/// The launch overrides chosen on the command line.
#[derive(Debug, Clone, Default)]
pub struct CLILaunchOverrides {
	/// Shared profile roots: `--user-data-dir` (profile root replacing Tauri's
	/// app-data directory) and `--extensions-dir` (user-scope extension root,
	/// `Lodge` equivalent).
	pub ProfileDirs: crate::CLI::ProfileDirs::CLIProfileDirs,

	/// `--extensionDevelopmentPath`: development extension roots (`Probe`
	/// equivalent); one element per occurrence, in argv order.
	pub ExtensionDevelopmentPath: Vec<std::path::PathBuf>,

	/// `--extensionDevelopmentKind`: upstream `ExtensionKind` per
	/// `--extensionDevelopmentPath` occurrence (`ui`, `workspace` or `web`;
	/// any other value resolves to `workspace`, matching upstream
	/// `AbstractNativeEnvironmentService.extensionDevelopmentKind`).
	pub ExtensionDevelopmentKind: Vec<String>,

	/// `--ExtensionTestsPath`: extension-test runner path handed to the
	/// extension host's `extensionTestsLocationURI`.
	pub ExtensionTestsPath: Option<std::path::PathBuf>,

	/// `--locale`: explicit UI locale overriding the environment chain.
	pub Locale: Option<String>,

	/// `--disable-extensions`: request the workbench to disable every
	/// non-builtin extension for this launch.
	pub DisableExtensions: bool,

	/// `--DisableExtension`: individual extensions disabled for this launch
	/// only (never persisted).
	pub DisableExtension: Vec<String>,

	/// `--EnableProposedAPI`: extensions allowed to use proposed APIs for this
	/// launch only (never persisted).
	pub EnableProposedAPI: Vec<String>,

	/// `--InspectExtensions` / `--InspectBreakExtensions`: Node inspector
	/// binding for the extension-host process.
	pub InspectExtensions:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// `--inspect-ptyhost` / `--inspect-brk-ptyhost`: Node inspector binding
	/// for the shared terminal pty host.
	pub InspectPtyHost:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// `--inspect-agenthost` / `--inspect-brk-agenthost`: Node inspector
	/// binding for the agent host child process.
	pub InspectAgentHost:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// `--inspect-sharedprocess` / `--inspect-brk-sharedprocess`: Node
	/// inspector binding for the shared process.
	pub InspectSharedProcess:
		Option<crate::CLI::InspectBinding::CLIInspectBindingRow>,

	/// `--debugId`: upstream `IExtensionHostDebugParams.debugId`, passed
	/// through beside the extension-host inspector binding.
	pub DebugId: Option<String>,

	/// `--extensionEnvironment`: upstream JSON-stringified
	/// `Record<string, string>` passed to the extension-host debug
	/// environment. Kept as the raw text; the consumer parses it.
	pub ExtensionEnvironment: Option<String>,
}

/// Stores the first parsed launch override set for this process.
pub fn Set(Overrides: CLILaunchOverrides) { let _ = Stored.set(Overrides); }

/// Returns the stored launch overrides, or defaults when none were parsed.
pub fn Get() -> &'static CLILaunchOverrides {
	Stored.get_or_init(CLILaunchOverrides::default)
}

static Stored: std::sync::OnceLock<CLILaunchOverrides> =
	std::sync::OnceLock::new();
