//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Protocol::RejectNotifications: protocol_proactor_rejects_notification_methods

/// Catalogued notification methods are never admitted as protocol requests:
/// the proactor returns a non-delegable `InvalidRequest` gap and the invoker
/// never runs, even under the default `Legacy` fallback policy.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default());

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:ProtocolInvoker = {
			let calls = calls.clone();

			Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					Store::Foundation::Discard::Ack_With::Fn::<ProviderError>(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Test:ProtocolInvoker:Notification",
						),
					)
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostComments".to_string(),

						method:"$deleteCommentThread".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:json!([7]),

						request_id:None,
					},

					invoker.clone()
				)
				.await,

			Outcome::Gap(ProviderGap::InvalidRequest {
				reason:
					"protocol method $deleteCommentThread is a notification, \
				        not a request"
						.to_string(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert!(matches!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol:"ExtHostChatProvider".to_string(),

						method:"$onChatModelsChange".to_string(),

						sidecar:"cocoon-main".to_string(),

						arguments:Value::Null,

						request_id:None,
					},

					invoker
				)
				.await,

			Outcome::Gap(ProviderGap::InvalidRequest { .. })
		));

		assert_eq!(calls.load(Ordering::SeqCst), 0);
	});
}

use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

use serde_json::{Value, json};

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		InvokerFuture,
		ProtocolInvocation,
		ProtocolInvoker,
	},
	Outcome::{
		Outcome,
		ProviderError,
		ProviderGap,
	},
	Runtime::Runtime,
	Shared,
};
