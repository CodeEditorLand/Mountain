//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Proactor::CompletionOrder: completion_routing_follows_settlement_order

/// Completion events follow settlement order and carry the generational key.
#[test]
fn Fn() {

	Shared::Get().block_on(async {
		let runtime = Runtime::New(Configuration::default().With_Max_In_Flight(4));

		let mut completions = runtime.Completions();

		let gates = [
			Arc::new(Semaphore::new(0)),
			Arc::new(Semaphore::new(0)),
			Arc::new(Semaphore::new(0)),
		];

		let invoker:Invoker = {
			let gates = gates.clone();

			Arc::new(move |invocation:Invocation| -> InvokerFuture {
				let gates = gates.clone();

				Box::pin(async move {
					let index = invocation
						.request_id
						.as_deref()
						.expect("request id index")
						.parse::<usize>()
						.expect("numeric request id");

					gates[index].acquire().await.expect("gate permit").forget();

					Ok(json!(index))
				})
			})
		};

		let indexed = |index:usize| {
			let mut invocation =
				KindInvocation::Fn(ProviderType::DTOProviderType::Hover, "$provideHover");

			invocation.request_id = Some(index.to_string());

			invocation
		};

		let first = runtime
			.Submit(indexed(0), invoker.clone())
			.expect("first admitted");

		let second = runtime
			.Submit(indexed(1), invoker.clone())
			.expect("second admitted");

		let third =
			runtime.Submit(indexed(2), invoker).expect("third admitted");

		let keys = [first.Key(), second.Key(), third.Key()];

		// Release in reverse submit order; completions must follow settlement.
		gates[2].add_permits(1);

		assert_eq!(third.Wait().await, Outcome::Delivered(json!(2)));

		gates[0].add_permits(1);

		assert_eq!(first.Wait().await, Outcome::Delivered(json!(0)));

		gates[1].add_permits(1);

		assert_eq!(second.Wait().await, Outcome::Delivered(json!(1)));

		let mut events = Vec::new();

		for _ in 0..3 {
			events.push(NextEvent::Fn(&mut completions).await);
		}

		assert_eq!(
			events.iter().map(|event| event.key).collect::<Vec<_>>(),

			vec![Some(keys[2]), Some(keys[0]), Some(keys[1])]
		);

		assert_eq!(
			events
				.iter()
				.map(|event| event.outcome.Value().cloned())
				.collect::<Vec<_>>(),

			vec![Some(json!(2)), Some(json!(0)), Some(json!(1))]
		);

		assert!(events.iter().all(|event| {
			event.kind == Some(ProviderType::DTOProviderType::Hover)

				&& event.method == "$provideHover"
		}));

		Eventually::Fn(|| runtime.Metrics().delivered.Value() == 3).await;

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 3);

		assert_eq!(report.delivered, 3);

		assert_eq!(report.failed, 0);

		assert_eq!(report.gaps, 0);

		assert_eq!(runtime.Metrics().operations.completed.Value(), 3);

		assert_eq!(runtime.In_Flight(), 0);
	});
}

use std::sync::Arc;

use Common::LanguageFeature::DTO::ProviderType;
use serde_json::json;
use tokio::sync::Semaphore;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
	},
	Outcome::Outcome,
	Runtime::Runtime,
	Shared,
};
use crate::Environment::Language::ReactorProviders::Test::Support::{
	Eventually,
	KindInvocation,
	NextEvent,
};
