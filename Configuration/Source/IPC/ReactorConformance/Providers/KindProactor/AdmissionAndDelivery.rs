//! # LibraryMountain::IPC::ReactorConformance::Providers::KindProactor::AdmissionAndDelivery: provider-kind admission and delivery checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the `"kind-admission-and-delivery"` check:
//!   a fresh runtime with default `Configuration` admits a hover invocation,
//!   runs the fake invoker once and delivers its JSON reply; the recorded
//!   invocation carries the kind, method, sidecar, handle 7 and JSON
//!   arguments.
//! - Metrics and ledger report one delivered operation
//!   (`operations.completed == 1`, `operations.active == 0`, ledger total 1,
//!   delivered 1, zero failed/degraded/gaps/overloaded/closed/fallbacks),
//!   `In_Flight() == 0`, `Max_In_Flight() == 16` and default config
//!   `max_in_flight == 16`; the `$provideHover` endpoint has one observation,
//!   one delivery, zero failures/degraded/gaps and `Fidelity::Unverified`.
//! - A real JSON `null` reply is `Outcome::Delivered(Value::Null)`,
//!   `Is_Delivered()`, `Into_Result()` is `Ok(Value::Null)` and raises the
//!   delivered counter to 2.
//!
//! ## Limits
//!
//! - Uses fake invokers only; no sidecar, Vine connection, Tauri application or
//!   live extension host is involved.

/// Builds the `kind-admission-and-delivery` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("kind-admission-and-delivery", Endpoint, Family, || {
		Shared_Run(async {
			let Runtime = Runtime::New(Configuration::default());

			let Seen = Arc::new(Mutex::new(None::<Invocation>));

			let Calls = Arc::new(AtomicUsize::new(0));

			let Invoker:Invoker = {
				let Seen = Seen.clone();

				let Calls = Calls.clone();

				Arc::new(
					move |Invocation:Invocation| -> InvokerFuture {
						let Seen = Seen.clone();

						let Calls = Calls.clone();

						Box::pin(async move {
							Calls.fetch_add(1, Ordering::SeqCst);

							*Seen.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) =
								Some(Invocation);

							Ok(json!({ "hover":[] }))
						})
					},
				)
			};

			let Request = Kind_Invocation::Fn(
				ProviderType::DTOProviderType::Hover,
				"$provideHover",
			);

			let Settled = Runtime
				.Invoke(Request.clone(), Invoker.clone())
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!({ "hover":[] }))
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 1);

			let Recorded = Seen
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn)
				.clone()
				.expect("invocation recorded");

			assert_eq!(Recorded, Request);

			assert_eq!(
				Recorded.kind,
				ProviderType::DTOProviderType::Hover
			);

			assert_eq!(Recorded.method, "$provideHover");

			assert_eq!(Recorded.sidecar, "cocoon-main");

			assert_eq!(Recorded.handle, 7);

			assert_eq!(
				Recorded.arguments,
				vec![
					json!(7),
					json!("file:///workspace/main.rs")
				]
			);

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.delivered.Value() == 1
					&& Metrics.operations.completed.Value() == 1
					&& Metrics.operations.active.Value() == 0
					&& Ledger.total == 1
					&& Ledger.delivered == 1
			})
			.await;

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.delivered.Value(), 1);

			assert_eq!(Metrics.failed.Value(), 0);

			assert_eq!(Metrics.degraded.Value(), 0);

			assert_eq!(Metrics.gaps.Value(), 0);

			assert_eq!(Metrics.timed_out.Value(), 0);

			assert_eq!(Metrics.cancelled.Value(), 0);

			assert_eq!(Metrics.overloaded.Value(), 0);

			assert_eq!(Metrics.closed.Value(), 0);

			assert_eq!(Metrics.fallbacks.Value(), 0);

			assert_eq!(Metrics.operations.submitted.Value(), 1);

			assert_eq!(Metrics.operations.completed.Value(), 1);

			assert_eq!(Metrics.operations.active.Value(), 0);

			assert_eq!(Runtime.In_Flight(), 0);

			assert_eq!(Runtime.Max_In_Flight(), 16);

			assert_eq!(Runtime.Config().max_in_flight, 16);

			let Ledger = Runtime.Ledger_Report();

			assert_eq!(Ledger.total, 1);

			assert_eq!(Ledger.delivered, 1);

			assert_eq!(Ledger.failed, 0);

			assert_eq!(Ledger.degraded, 0);

			assert_eq!(Ledger.gaps, 0);

			let Stats = Ledger
				.endpoints
				.iter()
				.find(|(Name, _)| Name == "$provideHover")
				.map(|(_, Stats)| Stats.clone())
				.expect("ledger surface for $provideHover");

			assert_eq!(Stats.observations, 1);

			assert_eq!(Stats.delivered, 1);

			assert_eq!(Stats.failed, 0);

			assert_eq!(Stats.degraded, 0);

			assert_eq!(Stats.gaps, 0);

			assert_eq!(
				Stats.best_fidelity,
				Fidelity::Unverified
			);

			// A real JSON null reply is Delivered, not a gap.
			let Null_Settled = Runtime
				.Invoke(
					Kind_Invocation::Fn(
						ProviderType::DTOProviderType::Hover,
						"$provideHover",
					),
					Immediate_Invoker::Fn(Value::Null),
				)
				.await;

			assert_eq!(
				Null_Settled,
				Outcome::Delivered(Value::Null)
			);

			assert!(Null_Settled.Is_Delivered());

			assert!(matches!(
				Null_Settled.Into_Result(),
				Ok(Value::Null)
			));

			Eventually::Fn(|| Runtime.Metrics().delivered.Value() == 2)
				.await;
		});
	})
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use Common::LanguageFeature::DTO::ProviderType;
use Reactor::Conformance::Check as Conformance_Check;
use Reactor::Routing::Fidelity;
use serde_json::{Value, json};

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		Invocation,
		Invoker,
		InvokerFuture,
	},
	Outcome::Outcome,
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	Invocation::{
		Immediate as Immediate_Invoker,
		Kind as Kind_Invocation,
	},
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
