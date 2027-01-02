//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Protocol::CancellationCompletion: protocol_proactor_cancellation_routes_protocol_completion

/// Cancelling a protocol operation by key settles `Cancelled`, drops the
/// invoker future and routes a completion carrying the protocol key.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let started = Arc::new(Semaphore::new(0));

		let invocation = ProtocolInvocation {
			protocol:"ExtHostAuthentication".to_string(),

			method:"$getSession".to_string(),

			sidecar:"cocoon-main".to_string(),

			arguments:json!(["github", ["read"], {}]),

			request_id:None,
		};

		let pending = runtime
			.Submit_Protocol(invocation, {
				let Eliminated:ProtocolInvoker =
					{
						let dropped = dropped.clone();

						let started = started.clone();

						Arc::new(move |_invocation:ProtocolInvocation| -> InvokerFuture {
				let dropped = dropped.clone();

				let started = started.clone();

				Box::pin(async move {
					let _guard = DropFlag::Struct(dropped);

					started.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
					};

				Eliminated
			})
			.expect("protocol admitted");

		let key = pending.Key();

		started.acquire().await.expect("invoker started").forget();

		assert!(runtime.Cancel(key).await);

		assert_eq!(pending.Wait().await, Outcome::Cancelled);

		Eventually::Fn(|| dropped.load(Ordering::SeqCst)).await;

		Eventually::Fn(|| runtime.Metrics().cancelled.Value() == 1).await;

		let event = NextEvent::Fn(&mut completions).await;

		assert_eq!(event.outcome, Outcome::Cancelled);

		assert_eq!(event.kind, None);

		assert_eq!(event.protocol.as_deref(), Some("ExtHostAuthentication"));

		assert_eq!(event.method, "$getSession");

		assert_eq!(event.key, Some(key));
	});
}

use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::Semaphore;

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
	},
	Runtime::Runtime,
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::{
	DropFlag,
	Eventually,
	NextEvent,
};
