//! # Protocol::Delegation::Service::Test::Uniform: Asserts a `self` call consuming `request.into_inner()` is `Uniform`.

/// Asserts a `self` call consuming `request.into_inner()` is `Uniform`.
#[test]
fn Fn() {

	assert_eq!(
		super::Classify::Fn("{ Handler(self, request.into_inner()).await }"),

		"Uniform"
	);
}
