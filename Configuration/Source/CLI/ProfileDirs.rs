//! # CLI::ProfileDirs: the shared --user-data-dir / --extensions-dir profile roots
//!
//! ## Contract
//!
//! - `CLIProfileDirs`: the two VS Code-compatible profile roots shared by the
//!   verbs that resolve a profile or extension directory: `UserDataDir`
//!   (`--user-data-dir`, alias `userDataDir`) and `ExtensionsDir`
//!   (`--extensions-dir`, alias `extensionsDir`), both optional `PathBuf`.
//! - `MUST` keep the long spellings and lowercase camelCase aliases of both
//!   flags (mechanism: explicit `#[arg(long = "...", alias = "...")]`; no
//!   `rename_all`).
//! - `Open` and `Extension` flatten this struct, and `CLI::LaunchOverrides`,
//!   `CLILaunchOutcomeRow` and `CLIExtensionOutcomeRow` carry the same value,
//!   so the two flags and their rows have one declaration.
//! - Canonical help wording describes both uses: the profile root replaces
//!   Tauri's app-data directory for a launch and selects the profile an
//!   extension operation reads/writes; the extensions directory is the
//!   user-scope root used by a launch and by the extension operations.
//!
//! ## Limits
//!
//! - Carries no behaviour and does not create, validate or expand the paths;
//!   consumers resolve precedence (CLI override over environment over default).
//! - `--Profile` (VS Code user-data profile name) stays a separate refused
//!   `Open` flag; it is not part of this pair.
//!
//! Because: `Open` and `Extension` repeated the same two profile-root flags,
//! and the override and outcome rows mirrored them.

/// The VS Code-compatible profile roots shared by `Open` and `Extension`.
#[derive(Args, Debug, Clone, Default)]
pub struct CLIProfileDirs {
	/// VS Code-compatible profile root: replaces Tauri's app-data directory for
	/// a launch and selects the profile an extension operation reads/writes
	#[arg(long = "user-data-dir", alias = "userDataDir")]
	pub UserDataDir: Option<PathBuf>,

	/// VS Code-compatible user-scope extensions directory used by a launch and
	/// by the extension operations
	#[arg(long = "extensions-dir", alias = "extensionsDir")]
	pub ExtensionsDir: Option<PathBuf>,
}

use std::path::PathBuf;

use clap::Args;
