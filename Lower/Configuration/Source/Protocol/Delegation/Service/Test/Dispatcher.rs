//! # Protocol::Delegation::Service::Test::Dispatcher: Asserts a `self` call passing `request` whole is `Dispatcher`.

/// Asserts a `self` call passing `request` whole is `Dispatcher`.
#[test]
fn Fn() {

	assert_eq!(
		super::Classify::Fn("{ Generic::Dispatcher::Fn(self, request).await }"),

		"Dispatcher"
	);
}
