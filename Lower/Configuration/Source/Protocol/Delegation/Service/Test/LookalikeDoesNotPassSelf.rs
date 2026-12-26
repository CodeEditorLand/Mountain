//! # Protocol::Delegation::Service::Test::LookalikeDoesNotPassSelf: Asserts a call whose first argument is not `self` is `Special`.

/// Asserts a call whose first argument is not `self` is `Special`.
#[test]
fn Fn() {

	assert_eq!(
		super::Classify::Fn("{ Handler(other, request.into_inner()).await }"),

		"Special"
	);
}
