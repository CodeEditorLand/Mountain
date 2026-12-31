//! # CLI::Run::Outcome: what one parsed verb asks the editor to open
//!
//! ## Contract
//!
//! - `Enum`: `Launch { Folder, Workspace, UserDataDir, ExtensionsDir,
//!   ExtensionDevelopmentPath, Locale, DisableExtensions }` carries the
//!   explicit folders, the optional workspace file and the optional VS
//!   Code-compatible launch overrides the boot path resolves.
//! - `MUST` carry the folders and workspace file as owned values (mechanism:
//!   `Vec<PathBuf>` / `Option<PathBuf>`).
//!
//! ## Limits
//!
//! - Carries no behaviour; `Binary::Main::Entry` acts on it.
//!
//! Because: the launcher arguments are one value the boot path reads before
//! the window exists.

/// What one parsed verb asks the editor to open.
#[derive(Debug, Clone)]
pub enum RunOutcomeEnum {
	/// Launch the editor with these folders and workspace file.
	Launch {
		/// Folders passed with `--Folder`; empty when none were given.
		Folder:Vec<std::path::PathBuf>,

		/// The `.code-workspace` file passed with `--Workspace`.
		Workspace:Option<std::path::PathBuf>,

		/// Profile root passed with `--user-data-dir`.
		UserDataDir:Option<std::path::PathBuf>,

		/// User-scope extensions root passed with `--extensions-dir`.
		ExtensionsDir:Option<std::path::PathBuf>,

		/// Development extensions root passed with
		/// `--extensionDevelopmentPath`.
		ExtensionDevelopmentPath:Option<std::path::PathBuf>,

		/// UI locale passed with `--locale`.
		Locale:Option<String>,

		/// Whether `--disable-extensions` was passed.
		DisableExtensions:bool,
	},
}
