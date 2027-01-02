//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Protocol::ValidateAdmitInvocation: protocol_proactor_validates_admits_and_preserves_invocation

/// The protocol path of the shared proactor validates protocol/method pairs,
/// carries the exact invocation to the fake invoker and never runs the
/// invoker for a structural gap under `Unavailable`.
#[test]
fn Fn() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default());

		let seen = Arc::new(Mutex::new(None::<ProtocolInvocation>));

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker: ProtocolInvoker = {
			let seen = seen.clone();

			let calls = calls.clone();

			Arc::new(move |invocation: ProtocolInvocation| -> InvokerFuture {
				let seen = seen.clone();

				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					*seen.lock().expect("seen lock") = Some(invocation);

					Ok(json!({ "accounts":[] }))
				})
			})
		};

		assert_eq!(
			runtime
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol: "ExtHostAuthentication".to_string(),

						method: "$getAccounts".to_string(),

						sidecar: "cocoon-main".to_string(),

						arguments: json!(["github"]),

						request_id: Some("req-auth-1".to_string()),
					},
					invoker.clone()
				)
				.await,
			Outcome::Delivered(json!({ "accounts":[] }))
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let recorded = seen
			.lock()
			.expect("seen lock")
			.clone()
			.expect("protocol invocation recorded");

		assert_eq!(recorded.protocol, "ExtHostAuthentication");

		assert_eq!(recorded.method, "$getAccounts");

		assert_eq!(recorded.sidecar, "cocoon-main");

		assert_eq!(recorded.arguments, json!(["github"]));

		assert_eq!(recorded.request_id.as_deref(), Some("req-auth-1"));

		assert_eq!(runtime.Metrics().gaps.Value(), 0);

		let unavailable = Runtime::New(
			Configuration::default().With_Fallback(Fallback::Unavailable),
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol: "ExtHostAuthentication".to_string(),

						method: "$notAProtocolMethod".to_string(),

						sidecar: "cocoon-main".to_string(),

						arguments: json!([]),

						request_id: None,
					},
					invoker.clone()
				)
				.await,
			Outcome::Gap(ProviderGap::UnknownInvocation {
				kind: "ExtHostAuthentication".to_string(),

				method: "$notAProtocolMethod".to_string(),
			})
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol: "ExtHostNotAProtocol".to_string(),

						method: "$getSession".to_string(),

						sidecar: "cocoon-main".to_string(),

						arguments: json!([]),

						request_id: None,
					},
					invoker.clone()
				)
				.await,
			Outcome::Gap(ProviderGap::Unsupported {
				kind: "ExtHostNotAProtocol".to_string(),

				reason: "protocol is not in the derived protocol catalog"
					.to_string(),
			})
		);

		assert_eq!(
			unavailable
				.Invoke_Protocol(
					ProtocolInvocation {
						protocol: "ExtHostAuthentication".to_string(),

						method: "$getAccounts".to_string(),

						sidecar: String::new(),

						arguments: json!([]),

						request_id: None,
					},
					invoker.clone()
				)
				.await,
			Outcome::Gap(ProviderGap::MissingExtHost {
				kind: "ExtHostAuthentication".to_string(),

				method: "$getAccounts".to_string(),

				sidecar: String::new(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);
	});
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use Reactor::Capability::Fallback::Fallback;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{InvokerFuture, ProtocolInvocation, ProtocolInvoker},
	Outcome::{Outcome, ProviderGap},
	Runtime::Runtime,
	Shared,
};