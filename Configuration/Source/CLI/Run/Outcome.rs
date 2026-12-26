//! # CLI::Run::Outcome: what one parsed verb asks the editor to open
//!
//! ## Contract
//!
//! - `Enum`: `Launch { Folder, Workspace }` carries the explicit folders and
//!   the optional workspace file the boot path resolves.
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
pub enum Enum {

	/// Launch the editor with these folders and workspace file.
	Launch {
		/// Folders passed with `--Folder`; empty when none were given.
		Folder:Vec<std::path::PathBuf>,

		/// The `.code-workspace` file passed with `--Workspace`.
		Workspace:Option<std::path::PathBuf>,
	},
}
