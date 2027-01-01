//! # LibraryMountain::ExtensionManagement::Gallery::Test::ExtractsSearchFilters: ExtractsSearchFilters

/// `category:`, `tag:` and `featured` terms are parsed out of the free text;
/// the category-only variant leaves the other filters in place.
#[test]
fn extracts_search_filters() {
	let Parsed = Search_Filters::Extract(
		"git tag:git tag:\"source control\" category:themes featured",
	);

	assert_eq!(Parsed.Text, "git");

	assert_eq!(Parsed.Categories, vec!["themes".to_string()]);

	assert_eq!(
		Parsed.Tags,
		vec!["git".to_string(), "source control".to_string()]
	);

	assert!(Parsed.Featured);

	let (Text, Category) = Search_Filters::Extract_Category(
		"category:\"hello world\" rest tag:git",
	);

	assert_eq!(Text, "rest tag:git");

	assert_eq!(Category.as_deref(), Some("hello world"));

	let Plain = Search_Filters::Extract("plain query");

	assert_eq!(Plain.Text, "plain query");

	assert!(Plain.Categories.is_empty());

	assert!(Plain.Tags.is_empty());

	assert!(!Plain.Featured);
}

use crate::ExtensionManagement::Gallery::Options::Search_Filters;
