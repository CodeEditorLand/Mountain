//! # TrackTest::Observation::DerivesTheCocoonDelegationSurface: Asserts 4 delegates: 1 Uniform, 2 Dispatcher, 1 Special, with the named calls.

use crate::TrackTest::Support::Model::Model::Fn as Model;

/// Asserts 4 delegates: 1 Uniform, 2 Dispatcher, 1 Special, with the named
/// calls.
#[test]
fn Fn() {
	let Model = Model();

	let Count = |Kind:&str| {
		Model.Delegate.iter().filter(|Each| Each.Kind == Kind).count()
	};

	assert_eq!(Model.Delegate.len(), 4);

	assert_eq!(Count("Uniform"), 1);

	assert_eq!(Count("Dispatcher"), 2);

	assert_eq!(Count("Special"), 1);

	let Cancel = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "cancel_operation")
		.expect("cancel_operation must be a delegate");

	assert_eq!(Cancel.Request, "CancelOperationRequest");

	assert_eq!(Cancel.Response, "Empty");

	assert_eq!(Cancel.Kind, "Uniform");

	assert_eq!(
		Cancel.Call,
		"Initialization::CancelOperation::Fn(self, request.into_inner())"
	);

	let Dispatch = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "process_mountain_request")
		.expect("process_mountain_request must be a delegate");

	assert_eq!(Dispatch.Kind, "Dispatcher");

	assert_eq!(Dispatch.Call, "GenericRequest::Dispatcher::Fn(self, request)");

	let Notification = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "send_mountain_notification")
		.expect("send_mountain_notification must be a delegate");

	assert_eq!(Notification.Kind, "Dispatcher");

	assert_eq!(
		Notification.Call,
		"GenericNotification::Dispatcher::Fn(self, request)"
	);

	let Channel = Model
		.Delegate
		.iter()
		.find(|Each| Each.Name == "open_channel_from_mountain")
		.expect("open_channel_from_mountain must be a delegate");

	assert_eq!(Channel.Kind, "Special");
}
