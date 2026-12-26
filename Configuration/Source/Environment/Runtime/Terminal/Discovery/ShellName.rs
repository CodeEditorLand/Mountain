//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::ShellName: leaf

/// Returns the normalized shell binary name for `ShellPath`: the file name
/// without a trailing `.exe` (any case) and ASCII-lowercased, or an empty
/// string when the path has no file name.
///
/// Normalizing here lets `bash.exe`, `PowerShell.EXE` and other case or
/// extension variants match the same shell family as their bare names.
pub(crate) fn Fn(ShellPath:&str) -> String {
	let Name = Path::new(ShellPath)
		.file_name()
		.and_then(|N| N.to_str())
		.unwrap_or("");

	let Stem = match Name.len().checked_sub(4) {
		Some(Cut)
			if Name.is_char_boundary(Cut)
				&& Name[Cut..].eq_ignore_ascii_case(".exe") =>
		{
			&Name[..Cut]
		},

		_ => Name,
	};

	Stem.to_ascii_lowercase()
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

use std::path::Path;
