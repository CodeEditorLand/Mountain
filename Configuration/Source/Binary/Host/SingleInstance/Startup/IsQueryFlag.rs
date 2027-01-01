//! # LibraryMountain::Binary::Host::SingleInstance::Startup::IsQueryFlag: local-only CLI predicate
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> bool`: true for a CLI query (`--help`, `-h`, `--version`,
//!   `-V`, `help`), a verb that runs locally (`Extension`, `Tunnel`), and a
//!   flag the dispatcher refuses locally (`--Status`/`--status`/`-s`,
//!   `--Remote`/`--remote`, `--Profile`/`--profile`/`--profiles`,
//!   `--NewWindow`/`--new-window`).
//! - `MUST` run these locally instead of forwarding argv to a running primary:
//!   extension management edits the install root and prints its own result, and
//!   a refusal must be shown by the process that invoked it.
//!
//! ## Limits
//!
//! - Fixed spelling list mirrored from `CLI::Verb`; a future local-only flag
//!   belongs here too.

/// Whether a token is a local-only CLI command or flag that must not be
/// forwarded.
pub(super) fn Fn(Token: &str) -> bool {
	matches!(
		Token,
		"--help"
			| "-h"
			| "--version"
			| "-V"
			| "help"
			| "Extension"
			| "Tunnel"
			| "--Status"
			| "--status"
			| "-s"
			| "--Remote"
			| "--remote"
			| "--Profile"
			| "--profile"
			| "--profiles"
			| "--NewWindow"
			| "--new-window"
	)
}
