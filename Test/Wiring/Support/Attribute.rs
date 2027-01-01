//! # LibraryMountain::Test::Wiring::Support::Attribute: shared test helper

/// One Atlas node attribute value by key.
pub fn Fn(
	Node: &Composite::Structure::Atlas::Node::Struct,

	Key: &str,
) -> String {
	Node.Body
		.Attributes
		.iter()
		.find(|(Each, _)| Each == Key)
		.map(|(_, Value)| Value.clone())
		.unwrap_or_default()
}
