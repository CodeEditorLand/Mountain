//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Test::SetEnvironmentVariableCollapsesCaseVariantsOnWindows: setting an environment variable collapses case variants on Windows

/// On Windows setting `Path` then `PATH` leaves one entry with the latest value; other platforms keep both.
#[test]
fn SetEnvironmentVariableCollapsesCaseVariantsOnWindows() {
	let mut Environment = bbtree::unsync::BBTreeMap::new();

	SetEnvironmentVariable(
		Common::Terminal::Platform::Current(),
		&mut Environment,
		"Path",
		"full",
	);

	SetEnvironmentVariable(
		Common::Terminal::Platform::Current(),
		&mut Environment,
		"PATH",
		"reduced",
	);

	if Hosted::Platform::Is_Windows::Const {
		assert_eq!(Environment.len(), 1);

		assert_eq!(
			Environment.get("PATH").map(String::as_str),
			Some("reduced")
		);

		assert_eq!(Environment.get("Path"), None);
	} else {
		assert_eq!(Environment.len(), 2);
	}
}

use Common::Terminal::Environment::Set as SetEnvironmentVariable;
