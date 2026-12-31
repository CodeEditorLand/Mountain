//! # CLI::LaunchOverrides: process-level launch overrides parsed from the CLI
//!
//! ## Contract
//!
//! - `Struct` carries the optional VS Code-compatible launch overrides:
//!   `UserDataDir` (`--user-data-dir`), `ExtensionsDir` (`--extensions-dir`),
//!   `ExtensionDevelopmentPath` (`--extensionDevelopmentPath`), `Locale`
//!   (`--locale`) and `DisableExtensions` (`--disable-extensions`).
//! - `Set(Struct)` stores the first parsed value in a `OnceLock`; `Get()`
//!   returns the stored value or an all-`None`/`false` default when the boot
//!   path has not published any override.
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

/// The launch overrides chosen on the command line.
#[derive(Debug, Clone, Default)]
pub struct CLILaunchOverrides {
	/// `--user-data-dir`: profile root replacing Tauri's app-data directory.
	pub UserDataDir:Option<std::path::PathBuf>,

	/// `--extensions-dir`: user-scope extension root (`Lodge` equivalent).
	pub ExtensionsDir:Option<std::path::PathBuf>,

	/// `--extensionDevelopmentPath`: development extension root (`Probe`
	/// equivalent).
	pub ExtensionDevelopmentPath:Option<std::path::PathBuf>,

	/// `--locale`: explicit UI locale overriding the environment chain.
	pub Locale:Option<String>,

	/// `--disable-extensions`: request the workbench to disable every
	/// non-builtin extension for this launch.
	pub DisableExtensions:bool,
}

/// Stores the first parsed launch override set for this process.
pub fn Set(Overrides:CLILaunchOverrides) { let _ = Stored.set(Overrides); }

/// Returns the stored launch overrides, or defaults when none were parsed.
pub fn Get() -> &'static CLILaunchOverrides { Stored.get_or_init(CLILaunchOverrides::default) }

static Stored:std::sync::OnceLock<CLILaunchOverrides> = std::sync::OnceLock::new();
