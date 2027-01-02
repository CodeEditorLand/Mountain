//! # LibraryMountain::Environment::Core::Utility::EnhanceShellEnvironment::Launch::DefaultShell: returns the fallback interactive shell when `SHELL` is unset or empty: the first POSIX shell found among `/bin/zsh`, `/bin/bash` and `/bin/sh`

/// Returns the fallback interactive shell when `SHELL` is unset or empty: the
/// first existing POSIX shell among `/bin/zsh`, `/bin/bash` and `/bin/sh`.
///
/// Only checks file existence; never spawns a process. Returns `None` when none
/// of the candidates exists (for example on Windows), so the caller skips the
/// probe instead of attempting to spawn a missing binary.
pub(crate) fn Fn() -> Option<String> {
	["/bin/zsh", "/bin/bash", "/bin/sh"]
		.into_iter()
		.find(|Candidate| std::path::Path::new(Candidate).is_file())
		.map(str::to_string)
}
