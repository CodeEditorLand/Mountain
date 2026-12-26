//! # LibraryMountain::Environment::Language::ReactorProviders::Test: provider catalog and proactor tests
//!
//! ## Contract
//!
//! - Catalog tests pin the live fact-derived counts, mapped descriptors, plan
//!   coverage and structural gaps without any live extension host.
//! - Proactor tests cover bounded in-flight admission and overload, timeout,
//!   cooperative cancellation, completion routing order, missing
//!   provider/ext-host structured fallback versus legacy delegation, retry
//!   degradation and metrics.
//! - Every test runs on the one shared Tokio runtime
//!   (`Proactor::Shared::Get()`), never a per-test runtime; each proactor
//!   runtime is created inside that shared runtime.
//!
//! ## Limits
//!
//! - Tests use fake invokers only; no sidecar, Vine connection or Tauri
//!   application is started.
//! - The process-wide `Runtime::Shared()` test is monotonic on its cumulative
//!   counters.

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
	time::Duration,
};

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::{
	Capability::Fallback,
	Routing::{Policy, Route as RoutingRoute},
};
use serde_json::{Value, json};
use tokio::sync::{Semaphore, broadcast};

use super::{
	Proactor::{
		Config::Config,
		Event::CompletionEvent,
		Invocation::{Invocation, Invoker, InvokerFuture},
		Outcome::{Outcome, ProviderError, ProviderGap},
		Runtime::Runtime,
		Shared,
	},
	Providers::{Catalog::Catalog, Gap::Gap},
};

/// Build one invocation for a derived provider method.
fn Kind_Invocation(kind:ProviderType::Enum, method:&str) -> Invocation {
	Invocation {
		kind,

		method:method.to_string(),

		sidecar:"cocoon-main".to_string(),

		handle:7,

		arguments:vec![json!(7), json!("file:///workspace/main.rs")],

		request_id:None,
	}
}

/// Invoker returning `value` immediately.
fn Immediate_Invoker(value:Value) -> Invoker {
	Arc::new(move |_invocation:Invocation| -> InvokerFuture {
		let value = value.clone();

		Box::pin(async move { Ok(value) })
	})
}

/// Poll `condition` with short sleeps for a bounded number of iterations.
async fn Eventually(mut condition:impl FnMut() -> bool) {
	for _ in 0..2000 {
		if condition() {
			return;
		}

		tokio::time::sleep(Duration::from_millis(1)).await;
	}

	panic!("condition did not hold within the bounded wait");
}

/// Await the next broadcast completion event within a generous deadline.
async fn Next_Event(
	receiver:&mut broadcast::Receiver<CompletionEvent>,
) -> CompletionEvent {
	tokio::time::timeout(Duration::from_secs(5), receiver.recv())
		.await
		.expect("completion event within deadline")
		.expect("completion channel still open")
}

/// Sets a flag when the provider future is dropped.
struct DropFlag(Arc<AtomicBool>);

impl Drop for DropFlag {
	fn drop(&mut self) { self.0.store(true, Ordering::SeqCst); }
}

/// Provider descriptors, API rows, plan coverage and gaps derive from facts.
#[test]
fn catalog_derives_provider_descriptors_and_gaps() {
	let catalog = Catalog::Current();

	assert!(std::ptr::eq(catalog, Catalog::Current()));

	let summary = catalog.summary();

	assert!(std::ptr::eq(summary, catalog.summary()));

	assert_eq!(summary.provider_kinds, 37);

	assert_eq!(summary.registration_wires, 72);

	assert_eq!(summary.registration_apis, 49);

	assert_eq!(summary.apis_mapped, 31);

	assert_eq!(summary.apis_unmapped, 18);

	assert_eq!(summary.kinds_with_invocation, 35);

	assert_eq!(summary.kinds_with_feature_surface, 32);

	assert_eq!(summary.kinds_in_schema, 29);

	assert_eq!(summary.water_invocations, 42);

	assert_eq!(summary.water_registrations, 35);

	let api_gaps = summary
		.gaps
		.iter()
		.filter(|gap| matches!(gap, Gap::ApiWithoutProviderKind { .. }))
		.count();

	assert_eq!(api_gaps, 18);

	assert_eq!(summary.gap_count(), 28);

	assert!(summary.has_gap(&Gap::ApiWithoutProviderKind {
		api:"lm.registerMcpServerDefinitionProvider".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind:"InlineEdit".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutInvocation {
		kind:"MappedEdits".to_string(),
	}));

	assert!(summary.has_gap(&Gap::ProviderKindWithoutFeatureSurface {
		kind:"WorkspaceSymbol".to_string(),
	}));

	assert!(summary.has_gap(&Gap::FeatureSurfaceNotInSchema {
		kind:"NewSymbolNames".to_string(),

		surface:
			"VSCodeAPI/languages/registerNewSymbolNamesProvider".to_string(),
	}));

	let hover = catalog
		.descriptor(ProviderType::Enum::Hover)
		.expect("hover descriptor");

	assert_eq!(hover.primary_invocation, Some("$provideHover"));

	assert_eq!(
		hover.feature_surface,
		Some("VSCodeAPI/languages/registerHoverProvider")
	);

	assert_eq!(
		hover.api_key.as_deref(),
		Some("languages.registerHoverProvider")
	);

	assert!(hover.schema_present);

	assert!(hover.gaps.is_empty());

	assert!(hover.registration_wires.iter().any(|wire| {
		wire.wire == "registerHoverProvider"
			&& wire.table == "MainThreadLanguageFeaturesShape"
			&& wire.water_surface.as_deref()
				== Some(
					"ExtHostRPC/MainThreadLanguageFeaturesShape/\
					 $registerHoverProvider",
				)
	}));

	assert!(hover.registration_wires.iter().any(|wire| {
		wire.wire == "register_hover_provider"
			&& wire.table == "LegacyNotification"
			&& wire.water_surface.is_none()
	}));

	assert_eq!(
		hover.water_invocations,
		vec![
			"ExtHostRPC/ExtHostLanguageFeaturesShape/$provideHover".to_string()
		]
	);

	let completion = catalog
		.descriptor(ProviderType::Enum::Completion)
		.expect("completion descriptor");

	assert_eq!(completion.primary_invocation, Some("$provideCompletionItems"));

	assert_eq!(
		completion.api_key.as_deref(),
		Some("languages.registerCompletionItemProvider")
	);

	let semantic = catalog
		.descriptor(ProviderType::Enum::SemanticTokens)
		.expect("semantic tokens descriptor");

	assert_eq!(
		semantic.primary_invocation,
		Some("$provideDocumentSemanticTokens")
	);

	let range = catalog
		.descriptor(ProviderType::Enum::DocumentRangeSemanticTokens)
		.expect("range semantic tokens descriptor");

	assert_eq!(
		range.primary_invocation,
		Some("$provideDocumentRangeSemanticTokens")
	);

	let call = catalog
		.descriptor(ProviderType::Enum::CallHierarchy)
		.expect("call hierarchy descriptor");

	assert!(call.primary_invocation.is_some());

	assert!(call.invocation_methods.contains(&"$prepareCallHierarchy"));

	assert!(
		call.invocation_methods.contains(&"$provideCallHierarchyIncomingCalls")
	);

	assert!(call.feature_surface.is_none());

	assert!(call.gaps.contains(&Gap::ProviderKindWithoutFeatureSurface {
		kind:"CallHierarchy".to_string(),
	}));

	let inline = catalog
		.descriptor(ProviderType::Enum::InlineEdit)
		.expect("inline edit descriptor");

	assert!(inline.primary_invocation.is_none());

	assert!(inline.gaps.contains(&Gap::ProviderKindWithoutInvocation {
		kind:"InlineEdit".to_string(),
	}));

	let hover_api =
		catalog.api("languages.registerHoverProvider").expect("hover API row");

	assert_eq!(hover_api.provider_kind, Some(ProviderType::Enum::Hover));

	assert_eq!(hover_api.invocation_method, Some("$provideHover"));

	assert_eq!(
		hover_api.feature_surface,
		Some("VSCodeAPI/languages/registerHoverProvider")
	);

	assert!(hover_api.gaps.is_empty());

	assert_eq!(hover_api.source, "vscode-api.json");

	let workspace_symbol = catalog
		.api("languages.registerWorkspaceSymbolProvider")
		.expect("workspace symbol API row");

	assert_eq!(
		workspace_symbol.provider_kind,
		Some(ProviderType::Enum::WorkspaceSymbol)
	);

	let mcp = catalog
		.api("lm.registerMcpServerDefinitionProvider")
		.expect("MCP API row");

	assert_eq!(mcp.provider_kind, None);

	assert_eq!(
		mcp.gaps,
		vec![Gap::ApiWithoutProviderKind {
			api:"lm.registerMcpServerDefinitionProvider".to_string(),
		}]
	);

	assert_eq!(summary.capability_coverage.total, 37);

	assert_eq!(summary.capability_coverage.available, 35);

	assert_eq!(summary.capability_coverage.missing, 2);

	assert_eq!(summary.capability_coverage.legacy, 2);

	assert_eq!(summary.capability_coverage.degraded, 0);

	assert_eq!(summary.capability_coverage.unavailable, 0);

	assert_eq!(summary.capability_coverage.fallback, 2);

	assert_eq!(summary.compatible.total, 37);

	assert_eq!(summary.compatible.unverified, 35);

	assert_eq!(summary.compatible.gaps, 2);

	assert_eq!(summary.parity.gaps, 37);

	let compatible = catalog.resolve("$provideHover", &Policy::Compatible());

	assert!(!compatible.is_gap());

	assert_eq!(compatible.route, Some(RoutingRoute::Native));

	let strict = catalog.resolve("$provideHover", &Policy::Parity());

	assert!(strict.is_gap());
}

/// A full in-flight bound rejects a second invocation without starting it and
/// the runtime recovers after settlement.
#[test]
fn bounded_in_flight_rejects_overload_and_recovers() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Config::default()
				.With_Max_In_Flight(1)
				.With_Timeout(Duration::from_secs(5)),
		);

		let gate = Arc::new(Semaphore::new(0));

		let started = Arc::new(Semaphore::new(0));

		let calls = Arc::new(AtomicUsize::new(0));

		let invoker:Invoker = {
			let gate = gate.clone();

			let started = started.clone();

			let calls = calls.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let gate = gate.clone();

				let started = started.clone();

				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					started.add_permits(1);

					gate.acquire().await.expect("gate permit").forget();

					Ok(json!({ "ok":true }))
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::Enum::Hover, "$provideHover");

		let first = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("first admitted");

		let first_key = first.Key();

		started.acquire().await.expect("first started").forget();

		let rejected = runtime.Invoke(invocation, invoker).await;

		assert_eq!(
			rejected,
			Outcome::Gap(ProviderGap::Overloaded { max_in_flight:1 })
		);

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.overloaded, 1);

		assert_eq!(metrics.gaps, 1);

		assert_eq!(metrics.operations.rejected, 1);

		assert_eq!(runtime.In_Flight(), 1);

		gate.add_permits(1);

		let outcome = first.Wait().await;

		assert_eq!(outcome, Outcome::Delivered(json!({ "ok":true })));

		Eventually(|| runtime.Metrics().delivered == 1).await;

		assert!(!runtime.Cancel(first_key).await);

		let metrics = runtime.Metrics();

		assert_eq!(metrics.delivered, 1);

		assert_eq!(metrics.fallbacks, 0);

		assert_eq!(metrics.operations.completed, 1);

		assert_eq!(runtime.In_Flight(), 0);

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 2);

		assert_eq!(report.delivered, 1);

		assert_eq!(report.gaps, 1);
	});
}

/// One total deadline settles `TimedOut` and drops the provider future so its
/// cancellation guard fires.
#[test]
fn timeout_is_bounded_and_cancels_cooperatively() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Config::default().With_Timeout(Duration::from_millis(80)),
		);

		let mut completions = runtime.Completions();

		let dropped = Arc::new(AtomicBool::new(false));

		let invoker:Invoker = {
			let dropped = dropped.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let dropped = dropped.clone();

				Box::pin(async move {
					let _guard = DropFlag(dropped);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::Enum::Hover, "$provideHover");

		let began = std::time::Instant::now();

		let outcome = runtime.Invoke(invocation, invoker).await;

		assert_eq!(outcome, Outcome::TimedOut);

		assert!(began.elapsed() < Duration::from_secs(2));

		Eventually(|| dropped.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().timed_out == 1).await;

		let event = Next_Event(&mut completions).await;

		assert_eq!(event.outcome, Outcome::TimedOut);

		assert_eq!(event.kind, Some(ProviderType::Enum::Hover));

		assert_eq!(event.method, "$provideHover");

		assert!(event.key.is_some());

		let metrics = runtime.Metrics();

		assert_eq!(metrics.timed_out, 1);

		assert_eq!(metrics.operations.timed_out, 1);

		assert_eq!(metrics.delivered, 0);
	});
}

/// Explicit cancellation by key and dropping an `Invoke` future both settle
/// `Cancelled`, drop the provider future and route one completion.
#[test]
fn cancellation_by_key_and_future_drop_is_structured() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(
			Config::default().With_Timeout(Duration::from_secs(5)),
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
					let _guard = DropFlag(dropped);

					started.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let invocation =
			Kind_Invocation(ProviderType::Enum::Hover, "$provideHover");

		let pending = runtime
			.Submit(invocation.clone(), invoker.clone())
			.expect("admitted");

		let key = pending.Key();

		started.acquire().await.expect("invoker started").forget();

		assert!(runtime.Cancel(key).await);

		assert_eq!(pending.Wait().await, Outcome::Cancelled);

		Eventually(|| dropped.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().cancelled == 1).await;

		let event = Next_Event(&mut completions).await;

		assert_eq!(event.outcome, Outcome::Cancelled);

		assert_eq!(event.kind, Some(ProviderType::Enum::Hover));

		assert_eq!(event.method, "$provideHover");

		assert_eq!(event.key, Some(key));

		// Dropping an armed Pending handle cancels cooperatively.
		let dropped_future = Arc::new(AtomicBool::new(false));

		let started2 = Arc::new(Semaphore::new(0));

		let invoker2:Invoker = {
			let dropped_future = dropped_future.clone();

			let started2 = started2.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let dropped_future = dropped_future.clone();

				let started2 = started2.clone();

				Box::pin(async move {
					let _guard = DropFlag(dropped_future);

					started2.add_permits(1);

					std::future::pending::<Result<Value, ProviderError>>().await
				})
			})
		};

		let second =
			runtime.Submit(invocation, invoker2).expect("second admitted");

		started2.acquire().await.expect("second started").forget();

		drop(second);

		Eventually(|| dropped_future.load(Ordering::SeqCst)).await;

		Eventually(|| runtime.Metrics().cancelled == 2).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.cancelled, 2);

		assert_eq!(metrics.operations.cancelled, 2);
	});
}

/// Completion events follow settlement order and carry the generational key.
#[test]
fn completion_routing_follows_settlement_order() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(Config::default().With_Max_In_Flight(4));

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
				Kind_Invocation(ProviderType::Enum::Hover, "$provideHover");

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
			events.push(Next_Event(&mut completions).await);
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
			event.kind == Some(ProviderType::Enum::Hover)
				&& event.method == "$provideHover"
		}));

		Eventually(|| runtime.Metrics().delivered == 3).await;

		let report = runtime.Ledger_Report();

		assert_eq!(report.total, 3);

		assert_eq!(report.delivered, 3);

		assert_eq!(report.failed, 0);

		assert_eq!(report.gaps, 0);

		assert_eq!(runtime.Metrics().operations.completed, 3);

		assert_eq!(runtime.In_Flight(), 0);
	});
}

/// Missing provider/ext-host is structured under `Unavailable`, delegated to
/// the existing path under `Legacy`, and a failure is never an empty `Ok`.
#[test]
fn missing_provider_and_ext_host_are_structured_or_delegated() {
	Shared::Get().block_on(async {
		let unavailable = Runtime::New(
			Config::default().With_Fallback(Fallback::Unavailable),
		);

		let calls = Arc::new(AtomicUsize::new(0));

		let counting_invoker:Invoker = {
			let calls = calls.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let calls = calls.clone();

				Box::pin(async move {
					calls.fetch_add(1, Ordering::SeqCst);

					Ok(json!("delegated"))
				})
			})
		};

		let mut missing_sidecar =
			Kind_Invocation(ProviderType::Enum::Hover, "$provideHover");

		missing_sidecar.sidecar = String::new();

		let outcome = unavailable
			.Invoke(missing_sidecar.clone(), counting_invoker.clone())
			.await;

		assert_eq!(
			outcome,
			Outcome::Gap(ProviderGap::MissingExtHost {
				kind:"Hover".to_string(),

				method:"$provideHover".to_string(),

				sidecar:String::new(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		assert_eq!(unavailable.Metrics().gaps, 1);

		assert!(outcome.Into_Result().is_err());

		assert!(
			unavailable.MissingProvider(ProviderType::Enum::Hover).is_err()
		);

		assert_eq!(unavailable.Metrics().gaps, 2);

		assert_eq!(
			unavailable.ReportMissingProvider(ProviderType::Enum::Hover),
			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"Hover".to_string()
			})
		);

		let unsupported = Kind_Invocation(
			ProviderType::Enum::InlineEdit,
			"$provideInlineEdit",
		);

		let outcome =
			unavailable.Invoke(unsupported, counting_invoker.clone()).await;

		assert!(matches!(
			outcome,

			Outcome::Gap(ProviderGap::Unsupported { ref kind, .. })
				if kind.as_str() == "InlineEdit"
		));

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		let unknown =
			Kind_Invocation(ProviderType::Enum::Hover, "$provideNotHover");

		let outcome =
			unavailable.Invoke(unknown, counting_invoker.clone()).await;

		assert_eq!(
			outcome,
			Outcome::Gap(ProviderGap::UnknownInvocation {
				kind:"Hover".to_string(),

				method:"$provideNotHover".to_string(),
			})
		);

		assert_eq!(calls.load(Ordering::SeqCst), 0);

		let failing:Invoker =
			Arc::new(|_invocation:Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Forward {
						description:"ext host unreachable".to_string(),
					})
				})
			});

		let outcome = unavailable
			.Invoke(
				Kind_Invocation(ProviderType::Enum::Hover, "$provideHover"),
				failing,
			)
			.await;

		assert_eq!(
			outcome,
			Outcome::Failed(ProviderError::Forward {
				description:"ext host unreachable".to_string(),
			})
		);

		assert!(outcome.Into_Result().is_err());

		// A real JSON null reply is Delivered, not a gap.
		let null_outcome = Outcome::Delivered(Value::Null);

		assert!(null_outcome.Is_Delivered());

		assert!(matches!(null_outcome.Into_Result(), Ok(Value::Null)));

		assert!(Outcome::TimedOut.Into_Result().is_err());

		assert!(Outcome::Cancelled.Into_Result().is_err());

		let legacy =
			Runtime::New(Config::default().With_Fallback(Fallback::Legacy));

		let outcome = legacy.Invoke(missing_sidecar, counting_invoker).await;

		assert_eq!(outcome, Outcome::Delivered(json!("delegated")));

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		assert_eq!(legacy.Metrics().fallbacks, 1);

		assert_eq!(legacy.Metrics().gaps, 1);

		assert!(legacy.MissingProvider(ProviderType::Enum::Hover).is_ok());

		assert_eq!(legacy.Metrics().gaps, 2);

		assert_eq!(
			legacy.ReportMissingProvider(ProviderType::Enum::Hover),
			Outcome::Gap(ProviderGap::MissingProvider {
				kind:"Hover".to_string()
			})
		);
	});
}

/// Retryable transient failures retry up to the bound and settle `Degraded`
/// for a best-effort policy, with retry/degrade counters and ledger entries.
#[test]
fn retries_degrade_and_metrics_are_accounted() {
	Shared::Get().block_on(async {
		let runtime = Runtime::New(Config::default().With_Attempts(
			2,
			Duration::from_millis(1),
			true,
		));

		let attempts = Arc::new(AtomicUsize::new(0));

		let transient:Invoker = {
			let attempts = attempts.clone();

			Arc::new(move |_invocation:Invocation| -> InvokerFuture {
				let attempts = attempts.clone();

				Box::pin(async move {
					attempts.fetch_add(1, Ordering::SeqCst);

					Err(ProviderError::Transient {
						description:"try again".to_string(),
					})
				})
			})
		};

		let outcome = runtime
			.Invoke(
				Kind_Invocation(ProviderType::Enum::Hover, "$provideHover"),
				transient,
			)
			.await;

		assert_eq!(
			outcome,
			Outcome::Degraded(ProviderError::Transient {
				description:"try again".to_string(),
			})
		);

		assert_eq!(attempts.load(Ordering::SeqCst), 2);

		Eventually(|| runtime.Metrics().degraded == 1).await;

		let metrics = runtime.Metrics();

		assert_eq!(metrics.degraded, 1);

		assert_eq!(metrics.operations.degraded, 1);

		assert_eq!(metrics.operations.retries, 1);

		assert_eq!(metrics.operations.submitted, 1);

		let report = runtime.Ledger_Report();

		assert_eq!(report.degraded, 1);

		assert_eq!(report.total, 1);

		let strict = Runtime::New(Config::default().With_Attempts(
			2,
			Duration::ZERO,
			false,
		));

		let failing:Invoker =
			Arc::new(|_invocation:Invocation| -> InvokerFuture {
				Box::pin(async move {
					Err(ProviderError::Transient {
						description:"still failing".to_string(),
					})
				})
			});

		let outcome = strict
			.Invoke(
				Kind_Invocation(ProviderType::Enum::Hover, "$provideHover"),
				failing,
			)
			.await;

		assert_eq!(
			outcome,
			Outcome::Failed(ProviderError::Transient {
				description:"still failing".to_string(),
			})
		);

		Eventually(|| strict.Metrics().failed == 1).await;

		assert_eq!(strict.Metrics().operations.retries, 1);
	});
}

/// The process-wide runtime is a single shared instance on the shared Tokio
/// runtime and delivers through its proactor.
#[test]
fn shared_runtime_is_process_wide() {
	let first = Runtime::Shared();

	let second = Runtime::Shared();

	assert!(std::ptr::eq(first, second));

	Shared::Get().block_on(async {
		let outcome = first
			.Invoke(
				Kind_Invocation(ProviderType::Enum::Hover, "$provideHover"),
				Immediate_Invoker(json!({ "shared":true })),
			)
			.await;

		assert_eq!(outcome, Outcome::Delivered(json!({ "shared":true })));

		let delivered = first.Metrics().delivered;

		Eventually(|| first.Metrics().delivered >= delivered).await;

		assert!(first.Metrics().delivered >= 1);
	});
}
