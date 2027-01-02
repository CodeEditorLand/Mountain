//! # LibraryMountain::IPC::DevLog::IsBenignEnoent: optional-probe path classifier
//!
//! ## Contract
//!
//! - `Fn(Path) -> bool`: `true` when `Path` contains any substring in
//!   `Common::Probe::Benign` or any benign substring of the generated
//!   `AgentDirectories` table (the agent and prompt family).
//! - `MUST` treat the listed editor, extension, storage, config and
//!   external-editor probe paths as benign `ENOENT` noise.
//! - `MUST` read the non-agent substrings from `Common::Probe::Benign` and the
//!   agent-family substrings from the generated `AgentDirectories` table
//!   (reflected by the build from Rest's `promptLocations` fact), never from a
//!   local list (mechanism: the two calls in `Fn`).
//! - `MUST` normalize Windows `\` separators to `/` before matching: both
//!   tables spell their needles with `/` (`.vscode/settings.json`,
//!   `/User/globalStorage/`, `.github/prompts`), so a native Windows path would
//!   otherwise miss every row.
//!
//! ## Limits
//!
//! - Separator normalisation only; no filesystem access and no case, `.`/`..`,
//!   symlink or Unicode folding.
//! - The lists are static; paths outside them return `false`.
//! - Ignores an agent row's toggle: a switched-off directory is still benign
//!   when the editor probes it, or the switch would only replace quiet `ENOENT`
//!   noise with noisy `ENOENT` noise.

/// Whether `Path` contains any substring listed as an optional probe.
pub fn Fn(Path: &str) -> bool {
	// Both tables use `/` separators; normalize a Windows path before the
	// substring match so `\` never hides a listed probe.
	let Normalized;

	let Path = if Path.contains('\\') {
		Normalized = Spatial::Path::Slash::Fn(Path);

		Normalized.as_str()
	} else {
		Path
	};

	Common::Probe::Benign::Fn::Fn(Path)
		|| crate::AgentDirectories::Benign().any(|Needle| Path.contains(Needle))
}
