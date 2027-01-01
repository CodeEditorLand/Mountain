//! # Protocol::Delegation::Service::Test::BodyWithMoreThanOneStatement: Asserts a body with a statement before the call is `Special`.

/// Asserts a body with a statement before the call is `Special`.
#[test]
fn Fn() {

	assert_eq!(
		super::Classify::Fn(
			"{ Log(); Handler(self, request.into_inner()).await }"
		),

		"Special"
	);
}
