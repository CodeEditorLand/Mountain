//! # LibraryMountain::Vine::Server::RendererService::Tests::WatchFiltersMatchExactWildcardAndPrefix: watch filters match empty, exact, wildcard and prefix patterns

#[test]
fn Watch_Filters_Match_Exact_Wildcard_And_Prefix() {
	assert!(FilterMatches::Fn("", "sky://output/append"));

	assert!(FilterMatches::Fn("*", "sky://output/append"));

	assert!(FilterMatches::Fn("sky://output/append", "sky://output/append"));

	assert!(FilterMatches::Fn("sky://output/*", "sky://output/append"));

	assert!(FilterMatches::Fn("sky://*", "sky://output/append"));

	assert!(!FilterMatches::Fn("sky://editor/*", "sky://output/append"));

	assert!(!FilterMatches::Fn("sky://output", "sky://output/append"));
}

use super::super::Protocol::FilterMatches;
