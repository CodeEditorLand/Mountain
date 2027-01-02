//! # LibraryMountain::IPC::ReactorConformance::Providers::ProtocolProactor::AdmissionDeliveryAndGaps: protocol admission, delivery and gap checks
//!
//! ## Contract
//!
//! - `Fn(Endpoint, Family)` builds the
//!   `"protocol-admission-delivery-and-gaps"` check: a protocol invocation for
//!   `ExtHostAuthentication` `$getAccounts` with request id `req-auth-1` and
//!   JSON arguments is delivered, runs the invoker once and records the exact
//!   invocation; metrics report delivered 1, gaps 0, fallbacks 0, operations
//!   submitted 1 and completed 1, ledger total 1 and delivered 1, and the
//!   `$getAccounts` endpoint has delivered 1.
//! - Under `Fallback::Unavailable`, pre-admission gaps are structured and run
//!   the invoker no further: unknown method yields `UnknownInvocation`, unknown
//!   protocol yields `Unsupported` with the catalog reason, empty sidecar
//!   yields `MissingExtHost` and empty method yields `InvalidRequest`; calls
//!   stay 1 and eventual gaps and ledger total and gaps reach 4 with fallbacks 0
//!   and delivered 0. Under `Fallback::Legacy`, an unknown protocol delegates
//!   and delivers (calls 2, fallbacks 1, gaps 1).
//!
//! ## Limits
//!
//! - Uses fake protocol invokers only; no sidecar, gRPC connection or live
//!   extension host is involved.

/// Builds the `protocol-admission-delivery-and-gaps` provider conformance check.
pub fn Fn(Endpoint: &str, Family: &str) -> Conformance_Check {
	Verify("protocol-admission-delivery-and-gaps", Endpoint, Family, || {
		Shared_Run(async {
			let Seen = Arc::new(Mutex::new(
				None::<ProtocolInvocation>,
			));

			let Calls = Arc::new(AtomicUsize::new(0));

			let Invoker:ProtocolInvoker = {
				let Seen = Seen.clone();

				let Calls = Calls.clone();

				Arc::new(
					move |Invocation:ProtocolInvocation| -> InvokerFuture {
						let Seen = Seen.clone();

						let Calls = Calls.clone();

						Box::pin(async move {
							Calls.fetch_add(1, Ordering::SeqCst);

							*Seen.lock().unwrap_or_else(Hosted::Poison::Recover::Fn) =
								Some(Invocation);

							Ok(json!({ "accounts":[] }))
						})
					},
				)
			};

			let Runtime = Runtime::New(Configuration::default());

			let mut Request = Protocol_Invocation::Fn(
				"ExtHostAuthentication",
				"$getAccounts",
			);

			Request.request_id = Some("req-auth-1".to_string());

			Request.arguments = json!(["github"]);

			let Settled = Runtime
				.Invoke_Protocol(
					Request.clone(),
					Invoker.clone(),
				)
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!({ "accounts":[] }))
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 1);

			let Recorded = Seen
				.lock()
				.unwrap_or_else(Hosted::Poison::Recover::Fn)
				.clone()
				.expect("protocol invocation recorded");

			assert_eq!(Recorded, Request);

			assert_eq!(
				Recorded.protocol,
				"ExtHostAuthentication"
			);

			assert_eq!(Recorded.method, "$getAccounts");

			assert_eq!(Recorded.sidecar, "cocoon-main");

			assert_eq!(Recorded.arguments, json!(["github"]));

			assert_eq!(
				Recorded.request_id.as_deref(),
				Some("req-auth-1")
			);

			Eventually::Fn(|| {
				let Metrics = Runtime.Metrics();

				let Ledger = Runtime.Ledger_Report();

				Metrics.delivered.Value() == 1
					&& Metrics.operations.completed.Value() == 1
					&& Ledger.total == 1
					&& Ledger.delivered == 1
			})
			.await;

			let Metrics = Runtime.Metrics();

			assert_eq!(Metrics.delivered.Value(), 1);

			assert_eq!(Metrics.gaps.Value(), 0);

			assert_eq!(Metrics.fallbacks.Value(), 0);

			assert_eq!(Metrics.operations.submitted.Value(), 1);

			assert_eq!(Metrics.operations.completed.Value(), 1);

			let Ledger = Runtime.Ledger_Report();

			assert_eq!(Ledger.total, 1);

			assert_eq!(Ledger.delivered, 1);

			assert_eq!(Ledger.gaps, 0);

			assert!(Ledger.endpoints.iter().any(
				|(Name, Stats)| {
					Name == "$getAccounts"
						&& Stats.delivered == 1
				}
			));

			// Protocol pre-admission gaps are structured and
			// never run the invoker under `Unavailable`.
			let Unavailable = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Unavailable),
			);

			let Unknown_Method = Protocol_Invocation::Fn(
				"ExtHostAuthentication",
				"$notAProtocolMethod",
			);

			assert_eq!(
				Unavailable
					.Invoke_Protocol(
						Unknown_Method,
						Invoker.clone()
					)
					.await,
				Outcome::Gap(ProviderGap::UnknownInvocation {
					kind:"ExtHostAuthentication".to_string(),

					method:"$notAProtocolMethod".to_string(),
				})
			);

			let Unknown_Protocol = Protocol_Invocation::Fn(
				"ExtHostNotAProtocol",
				"$getSession",
			);

			assert_eq!(
				Unavailable
					.Invoke_Protocol(
						Unknown_Protocol,
						Invoker.clone()
					)
					.await,
				Outcome::Gap(ProviderGap::Unsupported {
					kind:"ExtHostNotAProtocol".to_string(),

					reason:"protocol is not in the derived \
						protocol catalog"
						.to_string(),
				})
			);

			let mut Missing_Sidecar = Protocol_Invocation::Fn(
				"ExtHostAuthentication",
				"$getAccounts",
			);

			Missing_Sidecar.sidecar = String::new();

			assert_eq!(
				Unavailable
					.Invoke_Protocol(
						Missing_Sidecar,
						Invoker.clone()
					)
					.await,
				Outcome::Gap(ProviderGap::MissingExtHost {
					kind:"ExtHostAuthentication".to_string(),

					method:"$getAccounts".to_string(),

					sidecar:String::new(),
				})
			);

			let Empty_Method = Protocol_Invocation::Fn(
				"ExtHostAuthentication",
				"",
			);

			assert_eq!(
				Unavailable
					.Invoke_Protocol(
						Empty_Method,
						Invoker.clone()
					)
					.await,
				Outcome::Gap(ProviderGap::InvalidRequest {
					reason:"empty invocation method"
						.to_string(),
				})
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 1);

			Eventually::Fn(|| {
				let Metrics = Unavailable.Metrics();

				let Ledger = Unavailable.Ledger_Report();

				Metrics.gaps.Value() == 4
					&& Ledger.total == 4
					&& Ledger.gaps == 4
			})
			.await;

			assert_eq!(Unavailable.Metrics().fallbacks.Value(), 0);

			assert_eq!(Unavailable.Metrics().delivered.Value(), 0);

			// Under `Legacy`, an unsupported protocol method is
			// delegated to the caller's existing path.
			let Legacy = Runtime::New(
				Configuration::default()
					.With_Fallback(Fallback::Legacy),
			);

			let Delegated = Protocol_Invocation::Fn(
				"ExtHostNotAProtocol",
				"$getSession",
			);

			let Settled = Legacy
				.Invoke_Protocol(Delegated, Invoker.clone())
				.await;

			assert_eq!(
				Settled,
				Outcome::Delivered(json!({ "accounts":[] }))
			);

			assert_eq!(Calls.load(Ordering::SeqCst), 2);

			assert_eq!(Legacy.Metrics().fallbacks.Value(), 1);

			assert_eq!(Legacy.Metrics().gaps.Value(), 1);
		});
	})
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicUsize, Ordering},
};

use Reactor::Capability::Fallback;
use Reactor::Conformance::Check as Conformance_Check;
use serde_json::json;

use crate::Environment::Language::ReactorProviders::Proactor::{
	Config::Configuration,
	Invocation::{
		InvokerFuture,
		ProtocolInvocation,
		ProtocolInvoker,
	},
	Outcome::{
		Outcome,
		ProviderGap,
	},
	Runtime::Runtime,
};
use crate::IPC::ReactorConformance::Providers::Support::{
	Eventually,
	Invocation::Protocol as Protocol_Invocation,
};
use crate::IPC::ReactorConformance::Runtime::Run as Shared_Run;
use crate::IPC::ReactorConformance::State::Check::Fn as Verify;
