//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Test::LinkParsingReadsNextPagePath: link parsing reads the next-page path and rejects foreign hosts

#[test]
fn Link_Parsing_Reads_Next_Page_Path() {
	let Link = "<https://api.github.com/repositories/1/issues?page=2>; rel=\"next\", <https://api.github.com/repositories/1/issues?page=5>; rel=\"last\"";

	assert_eq!(
		NextLinkOf::Fn(Link).as_deref(),
		Some("https://api.github.com/repositories/1/issues?page=2")
	);

	assert_eq!(
		NextPagePath::Fn(
			"https://api.github.com",
			"https://api.github.com/repositories/1/issues",
			Some(Link)
		),
		Some(Some(String::from("/repositories/1/issues?page=2")))
	);

	assert_eq!(
		NextPagePath::Fn(
			"https://api.github.com",
			"https://api.github.com/repositories/1/issues",
			Some("<https://evil.example/next>; rel=\"next\"")
		),
		Some(None)
	);

	assert_eq!(
		NextPagePath::Fn(
			"https://api.github.com",
			"https://api.github.com/repositories/1/issues",
			None
		),
		None
	);
}

use super::super::Path::{NextLinkOf, NextPagePath};
