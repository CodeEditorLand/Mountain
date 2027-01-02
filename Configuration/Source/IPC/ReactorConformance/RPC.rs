//! # LibraryMountain::IPC::ReactorConformance::RPC: inbound RPC/notification safety checks
//!
//! ## Contract
//!
//! - With `ReactorRPC`, builds one behavioural suite named
//!   `"RPC::InboundSafety"` for family `"RPC"`.
//! - `RPC::Classification` checks explicit-route/handler precedence and
//!   fact-based classification (`Dispatched`, `Handler`, `Known`, `Gap`,
//!   `Unknown`) with the compiled generated RPC and canonical-schema facts when
//!   available.
//! - `RPC::Request` checks `Request::Finish`, `Request::FinishResult` and
//!   `Request::Failure`: unknown null success becomes `-32601`, empty results
//!   become `-32000`, existing structured errors and non-null/null known
//!   successes are preserved, and status errors pass through unchanged.
//! - `RPC::Notification` checks `Delivered`, `Degraded`, `Unknown` and
//!   `StateChanging` accounting, acknowledgement, propagated internal status
//!   errors and the state-changing method set.
//! - `RPC::Observe` checks a fresh local `Registry` route/fidelity/gap
//!   accounting for every request and notification outcome, plus the shared
//!   process-wide registry using per-call unique method names and monotonic
//!   counter bounds.
//! - `RPC::GapRing` checks bounded local ledger/gap-ring capacities, evictions,
//!   oldest-first retention, cumulative counters and the fixed process-wide
//!   capacities.
//! - Without `ReactorRPC`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Pure classification/observation functions only: no live Cocoon sidecar,
//!   gRPC connection, dispatcher or Tauri application is started.
//! - Functions that record into the process-wide `Observe::Shared()` registry
//!   use unique per-call method names so per-method statistics are isolated;
//!   shared cumulative totals are only checked with monotonic bounds because
//!   several suites may run concurrently in one process.

/// Builds the `RPC` behavioural suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorRPC")]
	{
		Active::Fn()
	}

	#[cfg(not(feature = "ReactorRPC"))]
	{
		super::State::Unsupported("RPC::InboundSafety", "RPC", "ReactorRPC")
	}
}

#[cfg(feature = "ReactorRPC")]
mod Active {
	use std::sync::atomic::{AtomicU64, Ordering};

	use Reactor::Conformance::Suite::Suite;
	use Reactor::Routing::EndpointStats::EndpointStats;
	use Reactor::Routing::Fidelity::Fidelity;
	use Reactor::Routing::ObservationReport::ObservationReport;
	use serde_json::{Value, json};
	use tonic::{Code, Response, Status};
	use Vine::Generated::{Empty, GenericResponse, RPCError};

	use crate::{
		IPC::ReactorConformance::State::Check::Fn as Verify,
		RPC::ReactorRPC::{
			Capacity,
			Classify::{self, Classification, Kind},
			Notification,
			Observe::{self, Outcome, Registry},
			Request,
			Snapshot::{self, DiagnosticsSnapshotQuery},
		},
	};

	const Family: &str = "RPC";

	const Classification_Endpoint: &str = "RPC::Classification";

	const Request_Endpoint: &str = "RPC::Request";

	const Notification_Endpoint: &str = "RPC::Notification";

	const Observe_Endpoint: &str = "RPC::Observe";

	const GapRing_Endpoint: &str = "RPC::GapRing";

	/// Returns a process-unique method name so concurrent report runs never
	/// share per-method ledger or gap statistics.
	fn Unique(Tag: &str) -> String {
		static NEXT: AtomicU64 = AtomicU64::new(0);

		format!(
			"reactor-conformance-rpc.{Tag}.{}",
			NEXT.fetch_add(1, Ordering::Relaxed)
		)
	}

	/// Per-method statistics from a ledger report, or zeroed defaults.
	fn Stats(Report: &ObservationReport, Method: &str) -> EndpointStats {
		Report
			.endpoints
			.iter()
			.find(|(Name, _)| Name == Method)
			.map(|(_, Stats)| Stats.clone())
			.unwrap_or_default()
	}

	/// A successful generic response whose JSON result is `null`.
	fn Null_Response(Request_ID: u64) -> Response<GenericResponse> {
		Response::new(GenericResponse {
			error: None,

			request_identifier: Request_ID,

			result: serde_json::to_vec(&Value::Null).expect("serialise null"),
		})
	}

	/// A successful generic response with an empty result payload.
	fn Empty_Response(Request_ID: u64) -> Response<GenericResponse> {
		Response::new(GenericResponse {
			error: None,

			request_identifier: Request_ID,

			result: Vec::new(),
		})
	}

	/// A successful generic response carrying one JSON value.
	fn Value_Response(
		Request_ID: u64,

		Payload: &Value,
	) -> Response<GenericResponse> {
		Response::new(GenericResponse {
			error: None,

			request_identifier: Request_ID,

			result: serde_json::to_vec(Payload).expect("serialise value"),
		})
	}

	/// A generic response carrying one structured error.
	fn Error_Response(
		Request_ID: u64,

		Error_Code: i32,

		Message: &str,
	) -> Response<GenericResponse> {
		Response::new(GenericResponse {
			error: Some(RPCError {
				code: Error_Code,

				data: Vec::new(),

				message: Message.to_string(),
			}),

			request_identifier: Request_ID,

			result: Vec::new(),
		})
	}

	/// Builds the `RPC` behavioural suite.
	pub fn Fn() -> Suite {
		Suite::new(
			"RPC::InboundSafety",
			Family,
			vec![
				Verify(
					"explicit-route-and-handler-win",
					Classification_Endpoint,
					Family,
					|| {
						let Routed = Classify::Request("fs.readFile", true);

						assert_eq!(Routed.kind, Kind::Dispatched);

						assert_eq!(Routed.evidence, "explicit-route");

						assert!(!Routed.is_unknown());

						let Handled =
							Classify::Notification("storeSecret", true);

						assert_eq!(Handled.kind, Kind::Dispatched);

						assert_eq!(Handled.evidence, "explicit-handler");

						assert!(!Handled.is_unknown());

						// An explicit local route or handler wins even when the
						// facts would classify the method as unknown.
						let Unknown_Name = Unique("explicit-unknown");

						assert_eq!(
							Classify::Request(&Unknown_Name, true),
							Classification::new(
								Kind::Dispatched,
								"explicit-route"
							)
						);

						assert_eq!(
							Classify::Notification(&Unknown_Name, true),
							Classification::new(
								Kind::Dispatched,
								"explicit-handler"
							)
						);

						assert_eq!(
							Request::Classify(&Unknown_Name, true),
							Classification::new(
								Kind::Dispatched,
								"explicit-route"
							)
						);

						// Without an explicit route/handler the wrapper falls
						// back to pure fact classification.
						assert_eq!(
							Request::Classify(&Unknown_Name, false),
							Classify::Fact(&Unknown_Name)
						);

						assert_eq!(
							Classify::Request(&Unknown_Name, false),
							Classify::Fact(&Unknown_Name)
						);

						assert_eq!(
							Classify::Notification(&Unknown_Name, false),
							Classify::Fact(&Unknown_Name)
						);
					},
				),
				Verify(
					"facts-classify-by-precedence",
					Classification_Endpoint,
					Family,
					|| {
						let Unknown_Name = Unique("unknown");

						let Unknown = Classify::Fact(&Unknown_Name);

						assert_eq!(Unknown.kind, Kind::Unknown);

						assert_eq!(Unknown.evidence, "unknown");

						assert!(Unknown.is_unknown());

						// EffectClaims domains own their methods and classify
						// as `Handler` with `effect-claims` evidence.
						let Claim = Classify::Fact("FileSystem.ReadFile");

						assert_eq!(Claim.kind, Kind::Handler);

						assert_eq!(Claim.evidence, "effect-claims");

						assert!(!Claim.is_unknown());

						// Existing `:`/`.` segment and `$`-stripped
						// normalisations reach the same claim.
						for Spelling in
							["ipc:FileSystem.ReadFile", "$FileSystem.ReadFile"]
						{
							let Normalized = Classify::Fact(Spelling);

							assert_eq!(
								Normalized.kind,
								Kind::Handler,
								"normalised claim {Spelling}"
							);

							assert_eq!(Normalized.evidence, "effect-claims");
						}

						#[cfg(feature = "Surface_Generated")]
						{
							use crate::Generated::RPC;

							let Dispatch = RPC::DISPATCH
								.first()
								.expect("generated dispatch rows");

							assert_eq!(
								Classify::Fact(Dispatch.Surface),
								Classification::new(
									Kind::Handler,
									"generated:dispatch"
								)
							);

							let Bare = Dispatch
								.Method
								.strip_prefix('$')
								.unwrap_or(Dispatch.Method);

							assert_eq!(
								Classify::Fact(Bare),
								Classification::new(
									Kind::Handler,
									"generated:dispatch"
								)
							);

							let Gap_Row =
								RPC::GAPS.first().expect("generated gap rows");

							assert_eq!(
								Classify::Fact(Gap_Row.Surface),
								Classification::new(
									Kind::Gap,
									"generated:gaps"
								)
							);

							assert_eq!(
								Classify::Fact(Gap_Row.Shape),
								Classification::new(
									Kind::Gap,
									"generated:gaps"
								)
							);

							assert!(
								Classify::Fact(Gap_Row.Surface).is_unknown()
							);

							let Method_Row = RPC::METHODS
								.iter()
								.find(|Row| {
									Row.Side == "ExtHost"
										&& RPC::Find_Dispatch(Row.Surface)
											.is_none()
								})
								.expect("generated ExtHost method row");

							assert_eq!(
								Classify::Fact(Method_Row.Surface),
								Classification::new(
									Kind::Known,
									"generated:methods"
								)
							);

							let Handler = RPC::HANDLERS
								.first()
								.expect("generated handler rows");

							assert_eq!(
								Classify::Fact(Handler.Surface),
								Classification::new(
									Kind::Known,
									"generated:handlers"
								)
							);

							assert_eq!(
								Classify::Fact(
									"ExtHostRPC/MainThreadCommandsShape/\
									 $reactorConformanceRPCMissing"
								),
								Classification::new(Kind::Unknown, "unknown")
							);
						}

						#[cfg(feature = "ReactorSchema")]
						{
							let Descriptor = crate::IPC::ReactorSchema::Canonical::Canonical::Current()
								.iter()
								.find(|Descriptor| {
									Classify::Fact(&Descriptor.id).evidence
										== "canonical-schema"
								})
								.expect(
									"a canonical schema descriptor not claimed by \
									 higher-precedence facts",
								);

							assert_eq!(
								Classify::Fact(&Descriptor.id),
								Classification::new(
									Kind::Known,
									"canonical-schema"
								)
							);
						}
					},
				),
				Verify(
					"request-finish-rewrites-silent-success",
					Request_Endpoint,
					Family,
					|| {
						// Unknown null success becomes a structured -32601 and
						// records one gap in the request ledger and gap ring.
						let Null_Method = Unique("request.null");

						let Response = Request::Finish(
							&Null_Method,
							false,
							Null_Response(77),
						);

						let Inner = Response.get_ref();

						let Error = Inner
							.error
							.as_ref()
							.expect("structured error frame");

						assert_eq!(Error.code, -32601);

						assert_eq!(
							Error.message,
							format!("Method '{Null_Method}' not found")
						);

						assert_eq!(Inner.request_identifier, 77);

						assert!(Inner.result.is_empty());

						let Snapshot = Snapshot::Fn();

						assert_eq!(Snapshot.gap_count(&Null_Method), 1);

						let Null_Stats =
							Stats(&Snapshot.Body.requests, &Null_Method);

						assert_eq!(Null_Stats.gaps, 1);

						assert_eq!(Null_Stats.delivered, 0);

						assert_eq!(Null_Stats.failed, 0);

						let Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| Entry.method == Null_Method)
							.expect("retained gap entry for unknown request");

						assert_eq!(Entry.reason, "unknown-request");

						assert_eq!(
							Entry.route,
							Reactor::Coverage::Decision::Decision::Unavailable
						);

						assert_eq!(Entry.count, 1);

						// An empty result becomes a structured -32000 and
						// records a failure, not a gap.
						let Empty_Method = Unique("request.empty");

						let Response = Request::Finish(
							&Empty_Method,
							false,
							Empty_Response(88),
						);

						let Inner = Response.get_ref();

						let Error = Inner
							.error
							.as_ref()
							.expect("structured error frame");

						assert_eq!(Error.code, -32000);

						assert!(Error.message.contains(&Empty_Method));

						assert!(Error.message.contains("empty response"));

						assert_eq!(Inner.request_identifier, 88);

						assert!(Inner.result.is_empty());

						let Snapshot = Snapshot::Fn();

						let Empty_Stats =
							Stats(&Snapshot.Body.requests, &Empty_Method);

						assert_eq!(Empty_Stats.failed, 1);

						assert_eq!(Empty_Stats.gaps, 0);

						assert_eq!(Empty_Stats.delivered, 0);

						assert_eq!(Snapshot.gap_count(&Empty_Method), 0);

						assert!(Snapshot.Body.gap_total.Value() >= 1);

						assert_eq!(
							Snapshot.Body.gap_capacity.Value() as usize,
							Capacity::GAP
						);

						assert_eq!(
							Snapshot.Body.request_capacity.Value() as usize,
							Capacity::LEDGER
						);

						assert_eq!(
							Snapshot.Body.notification_capacity.Value()
								as usize,
							Capacity::LEDGER
						);

						assert!(
							Snapshot.Body.gaps.len()
								<= Snapshot.Body.gap_capacity.Value() as usize
						);

						assert!(
							Snapshot.Body.requests.len()
								<= Snapshot.Body.request_capacity.Value()
									as usize
						);
					},
				),
				Verify(
					"request-preserves-existing-errors-and-successes",
					Request_Endpoint,
					Family,
					|| {
						// Existing -32601 error frames are preserved exactly
						// and recorded as Unknown/gap.
						let Unknown_Method = Unique("request.existing.unknown");

						let Message =
							format!("Method '{Unknown_Method}' not found");

						let Response = Request::Finish(
							&Unknown_Method,
							false,
							Error_Response(11, -32601, &Message),
						);

						let Inner = Response.get_ref();

						let Error =
							Inner.error.as_ref().expect("error preserved");

						assert_eq!(Error.code, -32601);

						assert_eq!(Error.message, Message);

						assert_eq!(Inner.request_identifier, 11);

						assert!(Inner.result.is_empty());

						let Snapshot = Snapshot::Fn();

						assert_eq!(
							Stats(&Snapshot.Body.requests, &Unknown_Method)
								.gaps,
							1
						);

						assert_eq!(Snapshot.gap_count(&Unknown_Method), 1);

						let Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| Entry.method == Unknown_Method)
							.expect("retained unknown-request gap entry");

						assert_eq!(Entry.reason, "unknown-request");

						assert_eq!(
							Entry.route,
							Reactor::Coverage::Decision::Decision::Unavailable
						);

						// Existing -32000 error frames are preserved exactly
						// and recorded as Failed without a gap.
						let Failed_Method = Unique("request.existing.failed");

						let Response = Request::Finish(
							&Failed_Method,
							true,
							Error_Response(12, -32000, "downstream failure"),
						);

						let Inner = Response.get_ref();

						let Error =
							Inner.error.as_ref().expect("error preserved");

						assert_eq!(Error.code, -32000);

						assert_eq!(Error.message, "downstream failure");

						assert_eq!(Inner.request_identifier, 12);

						assert!(Inner.result.is_empty());

						let Snapshot = Snapshot::Fn();

						let Failed_Stats =
							Stats(&Snapshot.Body.requests, &Failed_Method);

						assert_eq!(Failed_Stats.failed, 1);

						assert_eq!(Failed_Stats.delivered, 0);

						assert_eq!(Failed_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Failed_Method), 0);

						// A non-null success for an unknown method is preserved
						// and recorded Delivered.
						let Success_Method = Unique("request.success.unknown");

						let Response = Request::Finish(
							&Success_Method,
							false,
							Value_Response(21, &json!({ "ok":true })),
						);

						let Inner = Response.get_ref();

						assert!(Inner.error.is_none());

						assert_eq!(Inner.request_identifier, 21);

						assert_eq!(
							serde_json::from_slice::<Value>(&Inner.result)
								.expect("json result"),
							json!({ "ok":true })
						);

						let Snapshot = Snapshot::Fn();

						let Success_Stats =
							Stats(&Snapshot.Body.requests, &Success_Method);

						assert_eq!(Success_Stats.delivered, 1);

						assert_eq!(Success_Stats.failed, 0);

						assert_eq!(Success_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Success_Method), 0);

						// A null success for an explicit route is a legitimate
						// void success and is recorded Delivered.
						let Dispatched_Method =
							Unique("request.dispatched.null");

						let Response = Request::Finish(
							&Dispatched_Method,
							true,
							Null_Response(22),
						);

						let Inner = Response.get_ref();

						assert!(Inner.error.is_none());

						assert_eq!(Inner.request_identifier, 22);

						assert_eq!(
							serde_json::from_slice::<Value>(&Inner.result)
								.expect("json result"),
							Value::Null
						);

						let Snapshot = Snapshot::Fn();

						let Dispatched_Stats =
							Stats(&Snapshot.Body.requests, &Dispatched_Method);

						assert_eq!(Dispatched_Stats.delivered, 1);

						assert_eq!(Dispatched_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Dispatched_Method), 0);

						// A null success for a fact-known (EffectClaims) method
						// is preserved and accumulates delivered observations
						// on the shared method surface.
						let Before = Stats(
							&Snapshot::Fn().Body.requests,
							"FileSystem.ReadFile",
						)
						.delivered;

						let Response = Request::Finish(
							"FileSystem.ReadFile",
							false,
							Null_Response(23),
						);

						assert!(Response.get_ref().error.is_none());

						assert_eq!(
							serde_json::from_slice::<Value>(
								&Response.get_ref().result
							)
							.expect("json result"),
							Value::Null
						);

						let After = Stats(
							&Snapshot::Fn().Body.requests,
							"FileSystem.ReadFile",
						)
						.delivered;

						assert!(
							After >= Before + 1,
							"known null success must be recorded delivered"
						);

						assert_eq!(
							Snapshot::Fn().gap_count("FileSystem.ReadFile"),
							0
						);
					},
				),
				Verify(
					"request-finish-result-and-failure-frame",
					Request_Endpoint,
					Family,
					|| {
						// `FinishResult` applies `Finish` to an `Ok` response.
						let Ok_Method = Unique("request.finish-result.ok");

						let Response = Request::FinishResult(
							&Ok_Method,
							false,
							Ok(Null_Response(31)),
						)
						.expect("ok response");

						let Error = Response
							.get_ref()
							.error
							.as_ref()
							.expect("structured error frame");

						assert_eq!(Error.code, -32601);

						assert_eq!(
							Error.message,
							format!("Method '{Ok_Method}' not found")
						);

						assert_eq!(Response.get_ref().request_identifier, 31);

						let Snapshot = Snapshot::Fn();

						assert_eq!(
							Stats(&Snapshot.Body.requests, &Ok_Method).gaps,
							1
						);

						assert_eq!(Snapshot.gap_count(&Ok_Method), 1);

						// An `Err(Status)` is recorded Failed and returned
						// unchanged.
						let Status_Method = Unique("request.finish-result.err");

						let Returned = match Request::FinishResult(
							&Status_Method,
							false,
							Err(Status::unavailable("downstream unavailable")),
						) {
							Err(Status) => Status,

							Ok(_) => panic!("status error must be preserved"),
						};

						assert_eq!(Returned.code(), Code::Unavailable);

						assert_eq!(
							Returned.message(),
							"downstream unavailable"
						);

						let Snapshot = Snapshot::Fn();

						let Status_Stats =
							Stats(&Snapshot.Body.requests, &Status_Method);

						assert_eq!(Status_Stats.failed, 1);

						assert_eq!(Status_Stats.delivered, 0);

						assert_eq!(Status_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Status_Method), 0);

						// `Failure` builds the existing structured -32000
						// frame.
						let Frame = Request::Failure(
							41,
							"explicit failure".to_string(),
						);

						let Inner = Frame.get_ref();

						let Error =
							Inner.error.as_ref().expect("failure frame");

						assert_eq!(Error.code, -32000);

						assert_eq!(Error.message, "explicit failure");

						assert_eq!(Inner.request_identifier, 41);

						assert!(Inner.result.is_empty());
					},
				),
				Verify(
					"notification-outcomes-and-state-changing",
					Notification_Endpoint,
					Family,
					|| {
						// Handled delivery records Delivered and no gap.
						let Delivered_Method = Unique("notification.delivered");

						Notification::Delivered(&Delivered_Method);

						let Snapshot = Snapshot::Fn();

						let Delivered_Stats = Stats(
							&Snapshot.Body.notifications,
							&Delivered_Method,
						);

						assert_eq!(Delivered_Stats.delivered, 1);

						assert_eq!(Delivered_Stats.degraded, 0);

						assert_eq!(Delivered_Stats.failed, 0);

						assert_eq!(Delivered_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Delivered_Method), 0);

						// A known handler that cannot report failure is
						// recorded explicitly degraded without a gap.
						let Degraded_Method = Unique("notification.degraded");

						Notification::Degraded(&Degraded_Method);

						let Snapshot = Snapshot::Fn();

						let Degraded_Stats = Stats(
							&Snapshot.Body.notifications,
							&Degraded_Method,
						);

						assert_eq!(Degraded_Stats.degraded, 1);

						assert_eq!(Degraded_Stats.delivered, 0);

						assert_eq!(Degraded_Stats.failed, 0);

						assert_eq!(Degraded_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Degraded_Method), 0);

						// An unknown notification still acknowledges with
						// `Ok(Empty)` and records degraded plus a gap entry.
						let Unknown_Method = Unique("notification.unknown");

						let Response = Notification::Unknown(&Unknown_Method)
							.expect("acknowledged");

						// swallow-policy: justified: into_inner returns the
						// empty acknowledgement payload; not a failure
						let _: Empty = Response.into_inner();

						let Snapshot = Snapshot::Fn();

						let Unknown_Stats = Stats(
							&Snapshot.Body.notifications,
							&Unknown_Method,
						);

						assert_eq!(Unknown_Stats.degraded, 1);

						assert_eq!(Unknown_Stats.delivered, 0);

						assert_eq!(Unknown_Stats.failed, 0);

						assert_eq!(Unknown_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&Unknown_Method), 1);

						let Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| Entry.method == Unknown_Method)
							.expect("retained unknown-notification gap entry");

						assert_eq!(Entry.reason, "unknown-notification");

						assert_eq!(
							Entry.route,
							Reactor::Coverage::Decision::Decision::DiscardAck
						);

						assert_eq!(Entry.count, 1);

						// A failed state-changing notification propagates an
						// internal Status error and records Failed.
						let State_Method =
							Unique("notification.state-changing");

						let Status = match Notification::StateChanging(
							&State_Method,
							Err("keyring unavailable"),
						) {
							Err(Status) => Status,

							Ok(_) => panic!("failure must propagate"),
						};

						assert_eq!(Status.code(), Code::Internal);

						assert!(Status.message().contains(&State_Method));

						assert!(
							Status.message().contains("keyring unavailable")
						);

						assert_eq!(
							Status.message(),
							format!(
								"Notification '{State_Method}' failed: keyring \
								 unavailable"
							)
						);

						let Snapshot = Snapshot::Fn();

						let Failed_Stats =
							Stats(&Snapshot.Body.notifications, &State_Method);

						assert_eq!(Failed_Stats.failed, 1);

						assert_eq!(Failed_Stats.delivered, 0);

						assert_eq!(Failed_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&State_Method), 0);

						// A later success records Delivered and acknowledges.
						let Response = Notification::StateChanging(
							&State_Method,
							Ok::<(), &str>(()),
						)
						.expect("success acknowledged");

						// swallow-policy: justified: into_inner returns the
						// empty acknowledgement payload; not a failure
						let _: Empty = Response.into_inner();

						let Snapshot = Snapshot::Fn();

						let Mixed_Stats =
							Stats(&Snapshot.Body.notifications, &State_Method);

						assert_eq!(Mixed_Stats.failed, 1);

						assert_eq!(Mixed_Stats.delivered, 1);

						assert_eq!(Mixed_Stats.gaps, 0);

						assert_eq!(Snapshot.gap_count(&State_Method), 0);

						// The state-changing method set is explicit.
						assert_eq!(Notification::STATE_CHANGING.len(), 7);

						for Name in [
							"storeSecret",
							"deleteSecret",
							"writeFile",
							"setPassword",
							"deletePassword",
							"registerCommand",
							"unregisterCommand",
						] {
							assert!(
								Notification::IsStateChanging(Name),
								"{Name} must be state-changing"
							);

							assert!(
								Notification::STATE_CHANGING.contains(&Name)
							);
						}

						assert!(!Notification::IsStateChanging(
							"reactor-conformance-rpc.not-state-changing"
						));

						assert!(!Notification::IsStateChanging(""));

						// A generated gap notification acknowledges as Gap.
						#[cfg(feature = "Surface_Generated")]
						{
							let Gap_Row = crate::Generated::RPC::GAPS
								.first()
								.expect("generated gap rows");

							let Before_Stats = Stats(
								&Snapshot::Fn().Body.notifications,
								Gap_Row.Surface,
							);

							let Before_Total =
								Snapshot::Fn().Body.gap_total.Value();

							let Response =
								Notification::Unknown(Gap_Row.Surface)
									.expect("gap acknowledged");

							// swallow-policy: justified: into_inner returns the
							// empty acknowledgement payload; not a failure
							let _: Empty = Response.into_inner();

							let After_Snapshot = Snapshot::Fn();

							let After_Stats = Stats(
								&After_Snapshot.Body.notifications,
								Gap_Row.Surface,
							);

							assert!(
								After_Stats.gaps >= Before_Stats.gaps + 1,
								"generated gap notification must record a gap"
							);

							assert_eq!(
								After_Stats.degraded,
								Before_Stats.degraded
							);

							assert!(
								After_Snapshot.Body.gap_total.Value()
									>= Before_Total + 1
							);

							if let Some(Entry) =
								After_Snapshot.Body.gaps.iter().find(|Entry| {
									Entry.method == Gap_Row.Surface
								}) {
								assert_eq!(Entry.reason, "generated-gap");

								assert_eq!(
									Entry.route,
									Reactor::Coverage::Decision::Decision::Unavailable
								);
							}
						}
					},
				),
				Verify(
					"observe-local-registry-routes-and-gaps",
					Observe_Endpoint,
					Family,
					|| {
						let Registry = Registry::New(8, 8);

						let Dispatched = Classification::new(
							Kind::Dispatched,
							"explicit-route",
						);

						let Notification_Dispatched = Classification::new(
							Kind::Dispatched,
							"explicit-handler",
						);

						let Known = Classification::new(
							Kind::Known,
							"generated:methods",
						);

						let Unknown = Classify::Fact("local.unknown");

						assert_eq!(Unknown.kind, Kind::Unknown);

						let Gap_Class =
							Classification::new(Kind::Gap, "generated:gaps");

						// Request outcomes.
						Registry.RecordRequest(
							"local.request.dispatched.delivered",
							Dispatched,
							Outcome::Delivered,
						);

						Registry.RecordRequest(
							"local.request.dispatched.failed",
							Dispatched,
							Outcome::Failed,
						);

						Registry.RecordRequest(
							"local.request.known.delivered",
							Known,
							Outcome::Delivered,
						);

						Registry.RecordRequest(
							"local.request.known.failed",
							Known,
							Outcome::Failed,
						);

						Registry.RecordRequest(
							"local.request.unknown",
							Unknown,
							Outcome::Unknown,
						);

						Registry.RecordRequest(
							"local.request.gap",
							Gap_Class,
							Outcome::Gap,
						);

						Registry.RecordRequest(
							"local.request.degraded-notification",
							Known,
							Outcome::DegradedNotification,
						);

						let Snapshot = Registry.snapshot();

						assert_eq!(
							Snapshot.Body.request_capacity.Value() as usize,
							8
						);

						assert_eq!(
							Snapshot.Body.notification_capacity.Value()
								as usize,
							8
						);

						assert_eq!(
							Snapshot.Body.gap_capacity.Value() as usize,
							8
						);

						assert_eq!(Snapshot.Body.requests.total, 7);

						assert_eq!(Snapshot.Body.requests.len(), 7);

						assert_eq!(Snapshot.Body.requests.evicted, 0);

						assert_eq!(Snapshot.Body.requests.delivered, 2);

						assert_eq!(Snapshot.Body.requests.failed, 2);

						assert_eq!(Snapshot.Body.requests.degraded, 0);

						assert_eq!(Snapshot.Body.requests.gaps, 3);

						let Request_Stats =
							|Name: &str| Stats(&Snapshot.Body.requests, Name);

						assert_eq!(
							Request_Stats("local.request.dispatched.delivered")
								.best_fidelity,
							Fidelity::Exact
						);

						assert_eq!(
							Request_Stats("local.request.dispatched.delivered")
								.delivered,
							1
						);

						assert_eq!(
							Request_Stats("local.request.dispatched.failed")
								.best_fidelity,
							Fidelity::Exact
						);

						assert_eq!(
							Request_Stats("local.request.dispatched.failed")
								.failed,
							1
						);

						assert_eq!(
							Request_Stats("local.request.known.delivered")
								.best_fidelity,
							Fidelity::Unverified
						);

						assert_eq!(
							Request_Stats("local.request.known.delivered")
								.delivered,
							1
						);

						assert_eq!(
							Request_Stats("local.request.known.failed")
								.best_fidelity,
							Fidelity::Unverified
						);

						assert_eq!(
							Request_Stats("local.request.known.failed").failed,
							1
						);

						for Name in [
							"local.request.unknown",
							"local.request.gap",
							"local.request.degraded-notification",
						] {
							let Outcome_Stats = Request_Stats(Name);

							assert_eq!(Outcome_Stats.gaps, 1, "{Name}");

							assert_eq!(Outcome_Stats.delivered, 0, "{Name}");

							assert_eq!(Outcome_Stats.failed, 0, "{Name}");

							assert_eq!(
								Outcome_Stats.best_fidelity,
								Fidelity::Incompatible,
								"{Name}"
							);
						}

						assert_eq!(Snapshot.Body.gap_total.Value(), 2);

						assert_eq!(Snapshot.Body.gaps.len(), 2);

						assert_eq!(Snapshot.Body.gap_evicted.Value(), 0);

						assert_eq!(
							Snapshot.gap_count("local.request.unknown"),
							1
						);

						assert_eq!(Snapshot.gap_count("local.request.gap"), 1);

						assert_eq!(
							Snapshot.gap_count(
								"local.request.degraded-notification"
							),
							0
						);

						let Unknown_Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| {
								Entry.method == "local.request.unknown"
							})
							.expect("unknown request gap entry");

						assert_eq!(Unknown_Entry.reason, "unknown-request");

						assert_eq!(
							Unknown_Entry.route,
							Reactor::Coverage::Decision::Decision::Unavailable
						);

						let Gap_Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| Entry.method == "local.request.gap")
							.expect("generated request gap entry");

						assert_eq!(Gap_Entry.reason, "generated-gap");

						assert_eq!(
							Gap_Entry.route,
							Reactor::Coverage::Decision::Decision::Unavailable
						);

						// Notification outcomes.
						Registry.RecordNotification(
							"local.notification.dispatched.delivered",
							Notification_Dispatched,
							Outcome::Delivered,
						);

						Registry.RecordNotification(
							"local.notification.ack.delivered",
							Known,
							Outcome::Delivered,
						);

						Registry.RecordNotification(
							"local.notification.dispatched.degraded",
							Notification_Dispatched,
							Outcome::DegradedNotification,
						);

						Registry.RecordNotification(
							"local.notification.ack.degraded",
							Known,
							Outcome::DegradedNotification,
						);

						Registry.RecordNotification(
							"local.notification.dispatched.failed",
							Notification_Dispatched,
							Outcome::Failed,
						);

						Registry.RecordNotification(
							"local.notification.unknown",
							Unknown,
							Outcome::Unknown,
						);

						Registry.RecordNotification(
							"local.notification.gap",
							Gap_Class,
							Outcome::Gap,
						);

						let Snapshot = Registry.snapshot();

						assert_eq!(Snapshot.Body.notifications.total, 7);

						assert_eq!(Snapshot.Body.notifications.len(), 7);

						assert_eq!(Snapshot.Body.notifications.evicted, 0);

						assert_eq!(Snapshot.Body.notifications.delivered, 2);

						assert_eq!(Snapshot.Body.notifications.degraded, 3);

						assert_eq!(Snapshot.Body.notifications.failed, 1);

						assert_eq!(Snapshot.Body.notifications.gaps, 1);

						let Notification_Stats = |Name: &str| {
							Stats(&Snapshot.Body.notifications, Name)
						};

						assert_eq!(
							Notification_Stats(
								"local.notification.dispatched.delivered"
							)
							.delivered,
							1
						);

						assert_eq!(
							Notification_Stats(
								"local.notification.dispatched.delivered"
							)
							.best_fidelity,
							Fidelity::Exact
						);

						assert_eq!(
							Notification_Stats(
								"local.notification.ack.delivered"
							)
							.delivered,
							1
						);

						assert_eq!(
							Notification_Stats(
								"local.notification.ack.delivered"
							)
							.best_fidelity,
							Fidelity::Exact
						);

						for Name in [
							"local.notification.dispatched.degraded",
							"local.notification.ack.degraded",
						] {
							let Degraded_Stats = Notification_Stats(Name);

							assert_eq!(Degraded_Stats.degraded, 1, "{Name}");

							assert_eq!(Degraded_Stats.gaps, 0, "{Name}");

							assert_eq!(
								Degraded_Stats.best_fidelity,
								Fidelity::Degraded,
								"{Name}"
							);
						}

						assert_eq!(
							Notification_Stats(
								"local.notification.dispatched.failed"
							)
							.failed,
							1
						);

						assert_eq!(
							Notification_Stats(
								"local.notification.dispatched.failed"
							)
							.best_fidelity,
							Fidelity::Exact
						);

						let Unknown_Notification_Stats =
							Notification_Stats("local.notification.unknown");

						assert_eq!(Unknown_Notification_Stats.degraded, 1);

						assert_eq!(Unknown_Notification_Stats.gaps, 0);

						assert_eq!(
							Unknown_Notification_Stats.best_fidelity,
							Fidelity::Degraded
						);

						let Gap_Notification_Stats =
							Notification_Stats("local.notification.gap");

						assert_eq!(Gap_Notification_Stats.gaps, 1);

						assert_eq!(Gap_Notification_Stats.degraded, 0);

						assert_eq!(
							Gap_Notification_Stats.best_fidelity,
							Fidelity::Incompatible
						);

						// The gap ring now holds both directions' gap and
						// unknown entries; degraded notifications add none.
						assert_eq!(Snapshot.Body.gap_total.Value(), 4);

						assert_eq!(Snapshot.Body.gaps.len(), 4);

						assert_eq!(Snapshot.Body.gap_evicted.Value(), 0);

						assert_eq!(
							Snapshot.gap_count("local.notification.unknown"),
							1
						);

						assert_eq!(
							Snapshot.gap_count("local.notification.gap"),
							1
						);

						assert_eq!(
							Snapshot.gap_count(
								"local.notification.dispatched.degraded"
							),
							0
						);

						assert_eq!(
							Snapshot
								.gap_count("local.notification.ack.degraded"),
							0
						);

						let Unknown_Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| {
								Entry.method == "local.notification.unknown"
							})
							.expect("unknown notification gap entry");

						assert_eq!(
							Unknown_Entry.reason,
							"unknown-notification"
						);

						assert_eq!(
							Unknown_Entry.route,
							Reactor::Coverage::Decision::Decision::DiscardAck
						);

						let Gap_Entry = Snapshot
							.Body
							.gaps
							.iter()
							.find(|Entry| {
								Entry.method == "local.notification.gap"
							})
							.expect("generated notification gap entry");

						assert_eq!(Gap_Entry.reason, "generated-gap");

						assert_eq!(
							Gap_Entry.route,
							Reactor::Coverage::Decision::Decision::Unavailable
						);

						// Snapshotting does not mutate the local registries.
						assert_eq!(Registry.snapshot(), Snapshot);

						assert_eq!(Registry.requests().total(), 7);

						assert_eq!(Registry.notifications().total(), 7);

						assert_eq!(Registry.gaps().total(), 4);
					},
				),
				Verify(
					"observe-bounded-gap-ring-and-caps",
					GapRing_Endpoint,
					Family,
					|| {
						let Registry = Registry::New(4, 3);

						let Unknown =
							Classify::Fact("reactor-conformance-rpc.bounded");

						assert_eq!(Unknown.kind, Kind::Unknown);

						for Index in 0..10usize {
							let Method = format!(
								"reactor-conformance-rpc.bounded.request.{Index}"
							);

							Registry.RecordRequest(
								&Method,
								Unknown,
								Outcome::Unknown,
							);
						}

						let Snapshot = Registry.snapshot();

						assert_eq!(
							Snapshot.Body.request_capacity.Value() as usize,
							4
						);

						assert_eq!(
							Snapshot.Body.notification_capacity.Value()
								as usize,
							4
						);

						assert_eq!(
							Snapshot.Body.gap_capacity.Value() as usize,
							3
						);

						assert_eq!(Snapshot.Body.requests.total, 10);

						assert_eq!(Snapshot.Body.requests.len(), 4);

						assert_eq!(Snapshot.Body.requests.evicted, 6);

						assert_eq!(Snapshot.Body.requests.gaps, 10);

						assert_eq!(Snapshot.Body.gap_total.Value(), 10);

						assert_eq!(Snapshot.Body.gap_evicted.Value(), 7);

						assert_eq!(Snapshot.Body.gaps.len(), 3);

						assert_eq!(
							Snapshot.gap_count(
								"reactor-conformance-rpc.bounded.request.0"
							),
							0,
							"evicted gap method must lose its count"
						);

						assert_eq!(
							Snapshot.gap_count(
								"reactor-conformance-rpc.bounded.request.9"
							),
							1
						);

						assert_eq!(
							Snapshot
								.Body
								.gaps
								.iter()
								.map(|Entry| Entry.method.as_str())
								.collect::<Vec<_>>(),
							vec![
								"reactor-conformance-rpc.bounded.request.7",
								"reactor-conformance-rpc.bounded.request.8",
								"reactor-conformance-rpc.bounded.request.9"
							],
							"gap ring must retain the newest methods oldest-first"
						);

						assert!(
							Snapshot.Body.requests.len()
								<= Snapshot.Body.request_capacity.Value()
									as usize
						);

						assert!(
							Snapshot.Body.gaps.len()
								<= Snapshot.Body.gap_capacity.Value() as usize
						);

						for Index in 0..5usize {
							let Method = format!(
								"reactor-conformance-rpc.bounded.notification.{Index}"
							);

							Registry.RecordNotification(
								&Method,
								Unknown,
								Outcome::Unknown,
							);
						}

						let Snapshot = Registry.snapshot();

						assert_eq!(Snapshot.Body.notifications.total, 5);

						assert_eq!(Snapshot.Body.notifications.len(), 4);

						assert_eq!(Snapshot.Body.notifications.evicted, 1);

						assert_eq!(Snapshot.Body.notifications.degraded, 5);

						assert_eq!(Snapshot.Body.notifications.gaps, 0);

						assert_eq!(Snapshot.Body.gap_total.Value(), 15);

						assert_eq!(Snapshot.Body.gap_evicted.Value(), 12);

						assert_eq!(Snapshot.Body.gaps.len(), 3);

						assert_eq!(
							Snapshot.gap_count(
								"reactor-conformance-rpc.bounded.request.9"
							),
							0,
							"notification gaps must evict older request gaps"
						);

						assert_eq!(
							Snapshot
								.Body
								.gaps
								.iter()
								.map(|Entry| Entry.method.as_str())
								.collect::<Vec<_>>(),
							vec![
								"reactor-conformance-rpc.bounded.notification.2",
								"reactor-conformance-rpc.bounded.notification.3",
								"reactor-conformance-rpc.bounded.notification.4"
							]
						);

						assert!(
							Snapshot.Body.gap_total.Value()
								>= Snapshot.Body.gap_evicted.Value()
									+ Snapshot.Body.gaps.len() as u64
						);

						// Process-wide capacities are fixed and the shared
						// registry stays within them.
						assert_eq!(Capacity::GAP, 128);

						assert_eq!(Capacity::LEDGER, 256);

						assert!(std::ptr::eq(
							Observe::Shared(),
							Observe::Shared()
						));

						let Before = Snapshot::Fn();

						assert_eq!(
							Before.Body.gap_capacity.Value() as usize,
							Capacity::GAP
						);

						assert_eq!(
							Before.Body.request_capacity.Value() as usize,
							Capacity::LEDGER
						);

						assert_eq!(
							Before.Body.notification_capacity.Value() as usize,
							Capacity::LEDGER
						);

						assert!(
							Before.Body.gaps.len()
								<= Before.Body.gap_capacity.Value() as usize
						);

						assert!(
							Before.Body.requests.len()
								<= Before.Body.request_capacity.Value()
									as usize
						);

						assert!(
							Before.Body.notifications.len()
								<= Before.Body.notification_capacity.Value()
									as usize
						);

						// A unique shared notification is reflected in the
						// process-wide snapshot with monotonic totals.
						let Shared_Method = Unique("shared.notification");

						let Response = Notification::Unknown(&Shared_Method)
							.expect("acknowledged");

						// swallow-policy: justified: into_inner returns the
						// empty acknowledgement payload; not a failure
						let _: Empty = Response.into_inner();

						let After = Snapshot::Fn();

						assert_eq!(After.gap_count(&Shared_Method), 1);

						assert!(
							After.Body.gap_total.Value()
								>= Before.Body.gap_total.Value() + 1
						);

						assert!(
							After.Body.notifications.total
								>= Before.Body.notifications.total + 1
						);

						assert!(
							After.Body.notifications.degraded
								>= Before.Body.notifications.degraded + 1
						);

						assert_eq!(
							Stats(&After.Body.notifications, &Shared_Method)
								.degraded,
							1
						);

						// The local bounded registry stays independent.
						assert_eq!(Snapshot.Body.gap_total.Value(), 15);

						assert_eq!(Snapshot.Body.notifications.total, 5);
					},
				),
				Verify(
					"shared-registry-tracks-unique-methods",
					Observe_Endpoint,
					Family,
					|| {
						assert!(std::ptr::eq(
							Observe::Shared(),
							Observe::Shared()
						));

						let Before = Snapshot::Fn();

						let Request_Method = Unique("shared.request");

						let Response = Request::Finish(
							&Request_Method,
							false,
							Null_Response(51),
						);

						assert_eq!(
							Response
								.get_ref()
								.error
								.as_ref()
								.expect("error frame")
								.code,
							-32601
						);

						let After_Request = Snapshot::Fn();

						assert!(
							After_Request.Body.requests.total
								>= Before.Body.requests.total + 1
						);

						assert!(
							After_Request.Body.requests.gaps
								>= Before.Body.requests.gaps + 1
						);

						assert!(
							After_Request.Body.gap_total.Value()
								>= Before.Body.gap_total.Value() + 1
						);

						assert_eq!(After_Request.gap_count(&Request_Method), 1);

						let Request_Stats = Stats(
							&After_Request.Body.requests,
							&Request_Method,
						);

						assert_eq!(Request_Stats.gaps, 1);

						assert_eq!(Request_Stats.delivered, 0);

						assert_eq!(Request_Stats.failed, 0);

						let Notification_Method = Unique("shared.notification");

						let Response =
							Notification::Unknown(&Notification_Method)
								.expect("acknowledged");

						// swallow-policy: justified: into_inner returns the
						// empty acknowledgement payload; not a failure
						let _: Empty = Response.into_inner();

						let After_Notification = Snapshot::Fn();

						assert!(
							After_Notification.Body.notifications.total
								>= After_Request.Body.notifications.total + 1
						);

						assert!(
							After_Notification.Body.notifications.degraded
								>= After_Request.Body.notifications.degraded
									+ 1
						);

						assert!(
							After_Notification.Body.gap_total.Value()
								>= After_Request.Body.gap_total.Value() + 1
						);

						assert_eq!(
							After_Notification.gap_count(&Notification_Method),
							1
						);

						let Notification_Stats = Stats(
							&After_Notification.Body.notifications,
							&Notification_Method,
						);

						assert_eq!(Notification_Stats.degraded, 1);

						assert_eq!(Notification_Stats.gaps, 0);

						assert_eq!(Notification_Stats.delivered, 0);

						assert_eq!(
							After_Notification.Body.gap_capacity.Value()
								as usize,
							Capacity::GAP
						);

						assert_eq!(
							After_Notification.Body.request_capacity.Value()
								as usize,
							Capacity::LEDGER
						);

						assert_eq!(
							After_Notification
								.Body
								.notification_capacity
								.Value() as usize,
							Capacity::LEDGER
						);
					},
				),
			],
		)
	}
}

use Reactor::Conformance::Suite::Suite;
