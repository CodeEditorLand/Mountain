//! # LibraryMountain::Environment::Runtime::Terminal::Discovery::GitBashPath: probes the common Git for Windows install locations for `bash.exe`

/// Probes the common Git for Windows install locations for `bash.exe`.
///
/// Never spawns a process; only checks file existence. Returns `None` on
/// non-Windows hosts or when no known location holds a Git Bash executable, so
/// callers can fall back to a `PATH` lookup.
pub(crate) fn Fn() -> Option<String> {
	if !Hosted::Platform::Is_Windows::Const {
		return None;
	}

	let mut Candidates: Vec<PathBuf> = Vec::new();

	for Variable in ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"] {
		if let Some(Base) = Hosted::Environment::Read::OS(Variable) {
			Candidates.push(PathBuf::from(&Base).join("Git/bin/bash.exe"));

			Candidates.push(PathBuf::from(&Base).join("Git/usr/bin/bash.exe"));
		}
	}

	if let Some(Base) = Hosted::Environment::Read::OS("LOCALAPPDATA") {
		let Base = PathBuf::from(Base);

		Candidates.push(Base.join("Programs/Git/bin/bash.exe"));

		Candidates.push(Base.join("Programs/Git/usr/bin/bash.exe"));
	}

	for Candidate in Candidates {
		if Candidate.is_file() {
			return Some(Candidate.to_string_lossy().into_owned());
		}
	}

	None
}

#[cfg(test)]
mod Tests {
	use super::Fn as GitBashPath;

	#[test]
	fn AnyReportedPathIsAnExistingFile() {
		if let Some(Path) = GitBashPath() {
			assert!(std::path::Path::new(&Path).is_file(), "{Path}");
		}
	}
}

use std::path::PathBuf;
