//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ShellName: returns the normalized shell binary name for `ShellPath`: the file name without a trailing `.exe` and ASCII-lowercased
//!
//! Thin adapter over `Common::Terminal::Resolve::ShellName`: the one shell-name
//! normalization owner.

/// Returns the normalized shell binary name for `ShellPath`: the file name
/// without a trailing `.exe` (any case) and ASCII-lowercased, or an empty
/// string when the path has no file name.
pub(crate) fn Fn(ShellPath: &str) -> String {
	Common::Terminal::Resolve::ShellName(ShellPath)
}

#[cfg(test)]
mod Tests {
	use super::Fn as ShellName;

	/// The shell name is the lowercased basename without an `.exe` suffix: it
	/// never carries a path separator or the suffix, and is idempotent.
	#[test]
	fn StripsExeSuffixAndLowercases() {
		for Path in [
			"C:\\Program Files\\Git\\bin\\BASH.EXE",
			"C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\PowerShell.exe",
			"/usr/bin/pwsh",
			"cmd.exe",
		] {
			let Name = ShellName(Path);

			assert!(!Name.is_empty(), "{Path}");

			assert_eq!(Name, Name.to_ascii_lowercase(), "{Path} -> {Name}");

			assert!(
				!Name.contains('/') && !Name.contains('\\'),
				"{Path} -> {Name}"
			);

			assert!(!Name.ends_with(".exe"), "{Path} -> {Name}");

			assert_eq!(ShellName(&Name), Name, "idempotent for {Name}");
		}

		assert_eq!(ShellName("C:\\Program Files\\Git\\bin\\BASH.EXE"), "bash");

		assert_eq!(ShellName("cmd.exe"), "cmd");
	}

	#[test]
	fn KeepsNonExeNamesAndEmptyPaths() {
		assert_eq!(ShellName("/usr/bin/bash"), "bash");

		assert_eq!(ShellName("/opt/tools/bash-wrapper"), "bash-wrapper");

		assert_eq!(ShellName(""), "");
	}
}
