//! # Protocol::Delegation::Service::Test::LookalikeConsumesAnotherValue: Asserts `into_inner` on a binding other than `request` is `Special`.

/// Asserts `into_inner` on a binding other than `request` is `Special`.
#[test]
fn Fn() {

	// `into_inner` on something that is not the request binding.
	assert_eq!(
		super::Classify::Fn("{ Handler(self, payload.into_inner()).await }"),

		"Special"
	);
}
