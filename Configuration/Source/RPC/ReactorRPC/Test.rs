//! # LibraryMountain::RPC::ReactorRPC::Test: inbound RPC/notification safety tests
//!
//! Pure classification, bounded-registry and hook tests: no Tauri application,
//! Cocoon sidecar or live gRPC connection is required.
//!
//! ## Contract
//!
//! - `ExplicitDispatchClassifiesAsDispatched` proves explicit routes/handlers
//!   win over fact classification.
//! - `EffectClaimsDomainClassifiesAsHandler` proves a generated claim
//!   classifies as `Handler` with `effect-claims` evidence.
//! - `UnknownMethodClassifiesAsUnknown` proves an unmatched method is
//!   `Unknown`.
//! - `GeneratedRPCRowsClassify` (`Surface_Generated`) proves dispatch, method,
//!   handler and gap rows classify as `Handler`, `Known`, `Known` and `Gap`.
//! - `CanonicalSchemaClassifiesAsKnown` (`ReactorSchema`) proves a descriptor
//!   not claimed by higher-precedence facts classifies as `Known` with
//!   `canonical-schema` evidence.
//! - `UnknownRequestNullBecomesStructuredError` proves a silent null success
//!   for an unknown method becomes `-32601`, keeps the request id and records
//!   one gap.
//! - `UnknownRequestEmptyResultBecomesStructuredError` proves an empty result
//!   becomes `-32000` and records one failure.
//! - `ExistingStructuredErrorsArePreserved` proves existing `-32601`/`-32000`
//!   error frames keep their code/message and record gap/failed outcomes.
//! - `NullSuccessForDispatchedOrKnownMethodIsPreserved` proves void success is
//!   not rewritten for explicit or fact-known methods.
//! - `UnknownNotificationIsDegradedAndCounted` proves an unknown notification
//!   acknowledges with `Ok(Empty)` while recording a degraded ledger outcome
//!   and a gap-ring entry.
//! - `StateChangingNotificationFailurePropagates` proves a failed
//!   state-changing notification returns an internal `Status` error, records
//!   `Failed`, and a later success records `Delivered`.
//! - `DegradedNotificationIsRecordedWithoutGap` proves unverifiable known
//!   handlers are recorded degraded without claiming a gap.
//! - `BoundedRegistryKeepsCapsAndCountsEvictions` proves both ledgers and the
//!   gap ring stay within capacity while cumulative counters keep counting.
//!
//! ## Limits
//!
//! - Shared-registry assertions use unique method names and per-method
//!   statistics so parallel tests do not interfere.
//! - Dispatcher functions require a live `CocoonService` environment; these
//!   tests cover the same hook functions the dispatchers call.

/// Per-method statistics from a ledger report, or zeroed defaults.
fn Stats(
	report: &Reactor::Routing::ObservationReport::ObservationReport,

	method: &str,
) -> Reactor::Routing::EndpointStats::EndpointStats {
	report
		.endpoints
		.iter()
		.find(|(name, _)| name == method)
		.map(|(_, stats)| stats.clone())
		.unwrap_or_default()
}

/// A successful generic response whose JSON result is `null`.
fn NullResponse(request_id: u64) -> Response<GenericResponse> {
	Response::new(GenericResponse {
		error: None,

		request_identifier: request_id,

		result: serde_json::to_vec(&Value::Null).expect("serialise null"),
	})
}

/// A generic response carrying one structured error.
fn ErrorResponse(
	request_id: u64,

	code: i32,

	message: &str,
) -> Response<GenericResponse> {
	Response::new(GenericResponse {
		error: Some(RPCError {
			code,

			data: Vec::new(),

			message: message.to_string(),
		}),

		request_identifier: request_id,

		result: Vec::new(),
	})
}

#[test]
fn ExplicitDispatchClassifiesAsDispatched() {
	let request = Classify::Request("fs.readFile", true);

	assert_eq!(request.kind, Kind::Dispatched);

	assert_eq!(request.evidence, "explicit-route");

	let notification = Classify::Notification("storeSecret", true);

	assert_eq!(notification.kind, Kind::Dispatched);

	assert_eq!(notification.evidence, "explicit-handler");
}

#[test]
fn EffectClaimsDomainClassifiesAsHandler() {
	let classification = Classify::Fact("FileSystem.ReadFile");

	assert_eq!(classification.kind, Kind::Handler);

	assert_eq!(classification.evidence, "effect-claims");
}

#[test]
fn UnknownMethodClassifiesAsUnknown() {
	let classification =
		Classify::Fact("reactor-rpc-test.definitely-unknown.method");

	assert_eq!(classification.kind, Kind::Unknown);

	assert_eq!(classification.evidence, "unknown");

	assert!(classification.is_unknown());
}

#[cfg(feature = "Surface_Generated")]
#[test]
fn GeneratedRPCRowsClassify() {
	use crate::Generated::RPC;

	let dispatch = RPC::DISPATCH.first().expect("generated dispatch rows");

	let classification = Classify::Fact(dispatch.Surface);

	assert_eq!(classification.kind, Kind::Handler);

	assert_eq!(classification.evidence, "generated:dispatch");

	let classification = Classify::Fact(
		dispatch.Method.strip_prefix('$').unwrap_or(dispatch.Method),
	);

	assert_eq!(classification.kind, Kind::Handler);

	assert_eq!(classification.evidence, "generated:dispatch");

	let gap = RPC::GAPS.first().expect("generated gap rows");

	let classification = Classify::Fact(gap.Surface);

	assert_eq!(classification.kind, Kind::Gap);

	assert_eq!(classification.evidence, "generated:gaps");

	assert_eq!(Classify::Fact(gap.Shape).kind, Kind::Gap);

	let method = RPC::METHODS
		.iter()
		.find(|row| {
			row.Side == "ExtHost" && RPC::Find_Dispatch(row.Surface).is_none()
		})
		.expect("generated ExtHost method row");

	let classification = Classify::Fact(method.Surface);

	assert_eq!(classification.kind, Kind::Known);

	assert_eq!(classification.evidence, "generated:methods");

	let handler = RPC::HANDLERS.first().expect("generated handler rows");

	let classification = Classify::Fact(handler.Surface);

	assert_eq!(classification.kind, Kind::Known);

	assert_eq!(classification.evidence, "generated:handlers");

	assert_eq!(
		Classify::Fact(
			"ExtHostRPC/MainThreadCommandsShape/$reactorRPCTestMissing",
		)
		.kind,
		Kind::Unknown
	);
}

#[cfg(feature = "ReactorSchema")]
#[test]
fn CanonicalSchemaClassifiesAsKnown() {
	let descriptor = crate::IPC::ReactorSchema::Canonical::Canonical::Current()
		.iter()
		.find(|descriptor| {
			Classify::Fact(&descriptor.id).evidence == "canonical-schema"
		});

	let descriptor = descriptor.expect(
		"a canonical schema descriptor not claimed by higher-precedence facts",
	);

	let classification = Classify::Fact(&descriptor.id);

	assert_eq!(classification.kind, Kind::Known);

	assert_eq!(classification.evidence, "canonical-schema");
}

#[test]
fn UnknownRequestNullBecomesStructuredError() {
	let method = "reactor-rpc-test.unknown.request.null";

	let response = Request::Finish(method, false, NullResponse(77));

	let inner = response.get_ref();

	let error = inner.error.as_ref().expect("structured error frame");

	assert_eq!(error.code, -32601);

	assert_eq!(error.message, format!("Method '{}' not found", method));

	assert_eq!(inner.request_identifier, 77);

	assert!(inner.result.is_empty());

	let snapshot = Snapshot::Fn();

	assert_eq!(snapshot.gap_count(method), 1);

	let stats = Stats(&snapshot.Body.requests, method);

	assert_eq!(stats.gaps, 1);

	assert_eq!(stats.delivered, 0);

	assert_eq!(stats.failed, 0);
}

#[test]
fn UnknownRequestEmptyResultBecomesStructuredError() {
	let method = "reactor-rpc-test.unknown.request.empty";

	let response = Request::Finish(
		method,
		false,
		Response::new(GenericResponse {
			error: None,

			request_identifier: 88,

			result: Vec::new(),
		}),
	);

	let inner = response.get_ref();

	let error = inner.error.as_ref().expect("structured error frame");

	assert_eq!(error.code, -32000);

	assert!(error.message.contains(method));

	assert!(error.message.contains("empty response"));

	assert_eq!(inner.request_identifier, 88);

	let snapshot = Snapshot::Fn();

	assert_eq!(Stats(&snapshot.Body.requests, method).failed, 1);

	assert_eq!(snapshot.gap_count(method), 0);
}

#[test]
fn ExistingStructuredErrorsArePreserved() {
	let unknown_method = "reactor-rpc-test.unknown.request.existing";

	let unknown_response = Request::Finish(
		unknown_method,
		false,
		ErrorResponse(
			11,
			-32601,
			&format!("Method '{}' not found", unknown_method),
		),
	);

	let unknown_inner = unknown_response.get_ref();

	let unknown_error = unknown_inner.error.as_ref().expect("error preserved");

	assert_eq!(unknown_error.code, -32601);

	assert_eq!(
		unknown_error.message,
		format!("Method '{}' not found", unknown_method)
	);

	assert_eq!(unknown_inner.request_identifier, 11);

	let failed_method = "reactor-rpc-test.failed.request.existing";

	let failed_response = Request::Finish(
		failed_method,
		true,
		ErrorResponse(12, -32000, "downstream failure"),
	);

	let failed_inner = failed_response.get_ref();

	let failed_error = failed_inner.error.as_ref().expect("error preserved");

	assert_eq!(failed_error.code, -32000);

	assert_eq!(failed_error.message, "downstream failure");

	assert_eq!(failed_inner.request_identifier, 12);

	let snapshot = Snapshot::Fn();

	assert_eq!(Stats(&snapshot.Body.requests, unknown_method).gaps, 1);

	assert_eq!(snapshot.gap_count(unknown_method), 1);

	let failed_stats = Stats(&snapshot.Body.requests, failed_method);

	assert_eq!(failed_stats.failed, 1);

	assert_eq!(failed_stats.delivered, 0);

	assert_eq!(snapshot.gap_count(failed_method), 0);
}

#[test]
fn NullSuccessForDispatchedOrKnownMethodIsPreserved() {
	let dispatched_method = "reactor-rpc-test.dispatched.null";

	let response = Request::Finish(dispatched_method, true, NullResponse(21));

	let inner = response.get_ref();

	assert!(inner.error.is_none());

	assert_eq!(inner.request_identifier, 21);

	assert_eq!(
		serde_json::from_slice::<Value>(&inner.result).expect("json result"),
		Value::Null
	);

	let known_method = "FileSystem.ReadFile";

	assert!(
		Request::Finish(known_method, false, NullResponse(22))
			.get_ref()
			.error
			.is_none()
	);

	let snapshot = Snapshot::Fn();

	assert_eq!(Stats(&snapshot.Body.requests, dispatched_method).delivered, 1);

	assert_eq!(Stats(&snapshot.Body.requests, known_method).delivered, 1);
}

#[test]
fn UnknownNotificationIsDegradedAndCounted() {
	let method = "reactor-rpc-test.unknown.notification";

	let response = Notification::Unknown(method).expect("acknowledged");

	let _: Vine::Generated::Empty = response.into_inner();

	let snapshot = Snapshot::Fn();

	let stats = Stats(&snapshot.Body.notifications, method);

	assert_eq!(stats.degraded, 1);

	assert_eq!(stats.delivered, 0);

	assert_eq!(stats.gaps, 0);

	assert_eq!(snapshot.gap_count(method), 1);

	let entry = snapshot
		.Body
		.gaps
		.iter()
		.find(|entry| entry.method == method)
		.expect("retained gap entry");

	assert_eq!(entry.reason, "unknown-notification");

	assert_eq!(entry.route, Reactor::Coverage::Decision::Decision::DiscardAck);
}

#[test]
fn StateChangingNotificationFailurePropagates() {
	let method = "reactor-rpc-test.state-changing.notification";

	let error =
		match Notification::StateChanging(method, Err("keyring unavailable")) {
			Err(status) => status,

			Ok(_) => panic!("failure must propagate"),
		};

	assert_eq!(error.code(), tonic::Code::Internal);

	assert!(error.message().contains(method));

	assert!(error.message().contains("keyring unavailable"));

	let snapshot = Snapshot::Fn();

	let stats = Stats(&snapshot.Body.notifications, method);

	assert_eq!(stats.failed, 1);

	assert_eq!(stats.delivered, 0);

	assert_eq!(snapshot.gap_count(method), 0);

	let response = Notification::StateChanging(method, Ok::<(), &str>(()))
		.expect("success acknowledged");

	let _: Vine::Generated::Empty = response.into_inner();

	let snapshot = Snapshot::Fn();

	let stats = Stats(&snapshot.Body.notifications, method);

	assert_eq!(stats.failed, 1);

	assert_eq!(stats.delivered, 1);
}

#[test]
fn DegradedNotificationIsRecordedWithoutGap() {
	let method = "reactor-rpc-test.degraded.notification";

	Notification::Degraded(method);

	let snapshot = Snapshot::Fn();

	let stats = Stats(&snapshot.Body.notifications, method);

	assert_eq!(stats.degraded, 1);

	assert_eq!(stats.gaps, 0);

	assert_eq!(snapshot.gap_count(method), 0);

	assert!(Notification::IsStateChanging("storeSecret"));

	assert!(Notification::IsStateChanging("deleteSecret"));

	assert!(Notification::IsStateChanging("writeFile"));

	assert!(!Notification::IsStateChanging(
		"reactor-rpc-test.not-state-changing"
	));

	// Negative control: read-only secret/file notifications and unknown names
	// are never state-changing, and the set is the generated table.
	for Read_Only in ["getPassword", "secrets.get", "getKeys", "readFile", ""] {
		assert!(
			!Notification::IsStateChanging(Read_Only),
			"{Read_Only} must not be state-changing"
		);
	}

	assert_eq!(
		Notification::STATE_CHANGING,
		crate::IPC::Generated::HandlerRegistry::STATE_CHANGING_NOTIFICATIONS,
		"state-changing set must be the generated table"
	);
}

#[cfg(feature = "Surface_Generated")]
#[test]
fn GeneratedGapNotificationIsAcknowledgedAsGap() {
	let gap = crate::Generated::RPC::GAPS.first().expect("generated gap rows");

	let response = Notification::Unknown(gap.Surface).expect("gap ack");

	let _: Vine::Generated::Empty = response.into_inner();

	let snapshot = Snapshot::Fn();

	let stats = Stats(&snapshot.Body.notifications, gap.Surface);

	assert_eq!(stats.gaps, 1);

	assert_eq!(stats.degraded, 0);

	assert_eq!(snapshot.gap_count(gap.Surface), 1);

	let entry = snapshot
		.Body
		.gaps
		.iter()
		.find(|entry| entry.method == gap.Surface)
		.expect("retained gap entry");

	assert_eq!(entry.reason, "generated-gap");

	assert_eq!(entry.route, Reactor::Coverage::Decision::Decision::Unavailable);
}

#[test]
fn BoundedRegistryKeepsCapsAndCountsEvictions() {
	let registry = Registry::New(4, 3);

	let request_classification = Classify::Fact("reactor-rpc-test.bounded");

	for index in 0..10 {
		registry.RecordRequest(
			&format!("reactor-rpc-test.bounded.request.{}", index),
			request_classification,
			Outcome::Unknown,
		);
	}

	let snapshot = registry.snapshot();

	assert_eq!(snapshot.Body.request_capacity.Value() as usize, 4);

	assert_eq!(snapshot.Body.notification_capacity.Value() as usize, 4);

	assert_eq!(snapshot.Body.gap_capacity.Value() as usize, 3);

	assert_eq!(snapshot.Body.requests.total, 10);

	assert_eq!(snapshot.Body.requests.len(), 4);

	assert_eq!(snapshot.Body.requests.evicted, 6);

	assert_eq!(snapshot.Body.requests.gaps, 10);

	assert_eq!(snapshot.Body.gap_total.Value(), 10);

	assert_eq!(snapshot.Body.gap_evicted.Value(), 7);

	assert_eq!(snapshot.Body.gaps.len(), 3);

	assert!(
		snapshot.Body.requests.len()
			<= snapshot.Body.request_capacity.Value() as usize
	);

	assert!(
		snapshot.Body.gaps.len() <= snapshot.Body.gap_capacity.Value() as usize
	);

	for index in 0..5 {
		let method = format!("reactor-rpc-test.bounded.notification.{}", index);

		let notification_classification =
			Classify::Notification(&method, false);

		registry.RecordNotification(
			&method,
			notification_classification,
			Outcome::Unknown,
		);
	}

	let snapshot = registry.snapshot();

	assert_eq!(snapshot.Body.notifications.total, 5);

	assert_eq!(snapshot.Body.notifications.len(), 4);

	assert_eq!(snapshot.Body.notifications.evicted, 1);

	assert_eq!(snapshot.Body.notifications.degraded, 5);

	assert_eq!(snapshot.Body.gap_total.Value(), 15);

	assert_eq!(snapshot.Body.gap_evicted.Value(), 12);

	assert_eq!(snapshot.Body.gaps.len(), 3);

	assert_eq!(snapshot.Body.gap_capacity.Value() as usize, 3);
}

#[test]
fn DefaultCapacitiesAreBounded() {
	assert_eq!(Capacity::GAP, 128);

	assert_eq!(Capacity::LEDGER, 256);

	let snapshot = Snapshot::Fn();

	assert_eq!(snapshot.Body.gap_capacity.Value() as usize, Capacity::GAP);

	assert_eq!(
		snapshot.Body.request_capacity.Value() as usize,
		Capacity::LEDGER
	);

	assert_eq!(
		snapshot.Body.notification_capacity.Value() as usize,
		Capacity::LEDGER
	);
}

use serde_json::Value;
use tonic::Response;
use Vine::Generated::{GenericResponse, RPCError};

use super::{
	Capacity,
	Classify::{self, Kind},
	Notification,
	Observe::{Outcome, Registry},
	Request,
	Snapshot::{self, DiagnosticsSnapshotQuery},
};
