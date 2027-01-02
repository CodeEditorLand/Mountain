//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Test::RemoveEnvironmentVariableMatchesEveryCaseVariantOnWindows: removing an environment variable matches every case variant on Windows

/// On Windows removing `path` removes `Path` and `PATH` alike; other platforms match names exactly and remove nothing.
#[test]
fn RemoveEnvironmentVariableMatchesEveryCaseVariantOnWindows() {
	let mut Environment = bbtree::unsync::BBTreeMap::new();

	Environment.insert("Path".to_string(), "full".to_string());

	Environment.insert("PATH".to_string(), "reduced".to_string());

	RemoveEnvironmentVariable(
		Common::Terminal::Platform::Current(),
		&mut Environment,
		"path",
	);

	if Hosted::Platform::Is_Windows::Const {
		assert!(Environment.is_empty());
	} else {
		assert_eq!(Environment.len(), 2);
	}
}

use Common::Terminal::Environment::Remove as RemoveEnvironmentVariable;
