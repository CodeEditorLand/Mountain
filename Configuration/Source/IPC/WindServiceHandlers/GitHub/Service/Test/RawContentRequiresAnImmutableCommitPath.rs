//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::RawContentRequiresAnImmutableCommitPath: raw content URLs require a full commit SHA path

#[test]
fn Raw_Content_Requires_An_Immutable_Commit_Path() {
	let Commit = "0123456789abcdef0123456789abcdef01234567";

	assert_eq!(
		RawContentUrl::Fn(
			"https://raw.githubusercontent.com",
			&format!("/o/r/{Commit}/a.txt")
		),
		Some(format!(
			"https://raw.githubusercontent.com/o/r/{Commit}/a.txt"
		))
	);

	assert!(
		RawContentUrl::Fn(
			"https://raw.githubusercontent.com",
			"/o/r/main/a.txt"
		)
		.is_none()
	);

	assert!(
		RawContentUrl::Fn(
			"https://raw.githubusercontent.com",
			"/o/r/abc/a.txt"
		)
		.is_none()
	);
}

use super::super::Path::RawContentUrl;
