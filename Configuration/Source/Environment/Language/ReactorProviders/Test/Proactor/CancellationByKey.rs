//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::CancellationByKey: cancellation_by_key_and_future_drop_is_structured

/// Explicit cancellation by key and dropping an `Invoke` future both settle
/// `Cancelled`, drop the provider future and route one completion.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Configuration::default().With_Timeout(Duration::from_secs(5)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let started = Arc::new(Semaphore::new(0));

		let invoker:Invoker = {
			let dropped = dropped.clone();

			let started = started.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let dropped = dropped.clone();

				let started = started.clone();

				Box::pin(async move {
					let _guard = DropFlag::Struct(dropped);

					started.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let invocation =
			KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover");

		let pending = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("admitted");

		let key = pending.Key();

		started.acquire().await.expect("invoker started").forget();

		assert!(runtime.Cancel(key).await);

		assert_eq!(pending.Wait().await, Outcome::Cancelled);

		Eventually::Fn(|| dropped.load(Ordering::SeqCst)).await;

		Eventually::Fn(|| runtime.Metrics().cancelled.Value() == 1).await;

		let event = NextEvent::Fn(&mut completions).await;

		assert_eq!(event.outcome, Outcome::Cancelled);

		assert_eq!(event.kind, Some(ProviderType::DTOProviderType::Hover));

		assert_eq!(event.method, "$provideHover");

		assert_eq!(event.key, Some(key));

		// Dropping an armed Pending handle cancels cooperatively.
		let dropped_future = Arc::new(AtomicBool::new(false));

		let started2 = Arc::new(Semaphore::new(0));

		let second = runtime
			.Submit(invocation, {
				let Eliminated:Invoker = {
					let dropped_future = dropped_future.clone();

					let started2 = started2.clone();

					Arc::new(move |_invocation:Invocation| -> InvokerFuture {
						let dropped_future = dropped_future.clone();

						let started2 = started2.clone();

						Box::pin(async move {
							let _guard = DropFlag::Struct(dropped_future);

							started2.add_permits(1);

							std::future::pending::<Result<Value, ProviderError>>().await
						})
					})
				};

				Eliminated
			})
			.expect("second admitted");

		started2.acquire().await.expect("second started").forget();

		drop(second);

		Eventually::Fn(|| dropped_future.load(Ordering::SeqCst)).await;

		Eventually::Fn(|| runtime.Metrics().cancelled.Value() == 2).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.cancelled.Value(), 2);

		assert_eq!(metrics.operations.cancelled.Value(), 2);
	});
}

use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::Value;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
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
	KindInvocation,
	NextEvent,
};
