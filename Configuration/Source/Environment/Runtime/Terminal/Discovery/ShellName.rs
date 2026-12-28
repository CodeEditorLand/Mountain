//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ShellName: leaf
//!
//! Thin adapter over `Common::Terminal::Resolve::ShellName`: the one shell-name
//! normalization owner.

/// Returns the normalized shell binary name for `ShellPath`: the file name
/// without a trailing `.exe` (any case) and ASCII-lowercased, or an empty
/// string when the path has no file name.
pub(crate) fn Fn(ShellPath:&str) -> String {

	Common::Terminal::Resolve::ShellName(ShellPath)
}

#[cfg(test)]
mod Tests {
	use super::Fn as ShellName;

	#[test]
	fn StripsExeSuffixAndLowercases() {
		assert_eq!(ShellName("C:\\Program Files\\Git\\bin\\BASH.EXE"), "bash");

		assert_eq!(
			ShellName(
				"C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\\
				 PowerShell.exe"
			),

			"powershell"
		);

		assert_eq!(ShellName("/usr/bin/pwsh"), "pwsh");

		assert_eq!(ShellName("cmd.exe"), "cmd");
	}

	#[test]
	fn KeepsNonExeNamesAndEmptyPaths() {
		assert_eq!(ShellName("/usr/bin/bash"), "bash");

		assert_eq!(ShellName("/opt/tools/bash-wrapper"), "bash-wrapper");

		assert_eq!(ShellName(""), "");
	}
}
