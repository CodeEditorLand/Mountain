//! # LibraryMountain::RPC::ReactorRPC::Request: request observation and structured errors
//!
//! ## Contract
//!
//! - `Finish(method, explicit_route, response)` MUST observe one finished
//!   generic request and return a structured JSON-RPC error frame instead of a
//!   silent success in these cases:
//!   - `response.error` is `Some`: preserve the existing frame (including
//!     `-32601` and `-32000` semantics) and record `Unknown`/`Gap` for `-32601`
//!     or `Failed` for every other code;
//!   - `response.error` is `None` and `result` is empty: record `Failed` and
//!     answer `-32000` with an explicit empty-response message;
//!   - `response.error` is `None` and `result` is JSON `null` for a method
//!     classified `Unknown` or `Gap`: record `Unknown`/`Gap` and answer
//!     `-32601` with `"Method '<method>' not found"`.
//! - A non-null success, or a `null` success for a `Dispatched`/`Handler`/
//!   `Known` method, MUST be preserved and recorded as `Delivered`.
//! - `FinishResult(method, explicit_route, result)` MUST apply `Finish` to an
//!   `Ok` response and record `Failed` for an `Err(Status)` without changing
//!   the status.
//! - `MUST NOT` change the `-32601`/`-32000` code or message of an existing
//!   structured error frame.
//!
//! ## Limits
//!
//! - Only observes; it never executes a handler or retries a failed request.
//! - `null` is a legitimate success for void methods, so it is rewritten only
//!   for methods classified `Unknown` or `Gap`.
//! - The result bytes are inspected through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; non-UTF-8, malformed, oversized or
//!   boundary-rejected results are treated as non-null (the previous
//!   `unwrap_or(false)` fallback).

use tonic::{Response, Status};

use Vine::Generated::GenericResponse;

use super::{
	Classify::{Classification, Kind},
	Observe::Outcome,
};

use crate::RPC::CocoonService::Protocol::GenericRequest::FileSystem::Err as ErrResponse;

/// Classify one inbound request for callers that want the facts before
/// dispatch.
pub fn Classify(method:&str, explicit_route:bool) -> Classification {

	super::Classify::Request(method, explicit_route)
}

/// Observe one finished request and guarantee a structured error instead of a
/// silent null/empty success for unknown or generated-gap methods.
pub fn Finish(
	method:&str,

	explicit_route:bool,

	response:Response<GenericResponse>,
) -> Response<GenericResponse> {

	let classification = super::Classify::Request(method, explicit_route);

	let inner = response.get_ref();

	let request_id = inner.request_identifier;

	if let Some(error) = &inner.error {
		let outcome = if error.code == -32601 {
			if classification.kind == Kind::Gap {
				Outcome::Gap
			} else {
				Outcome::Unknown
			}
		} else {
			Outcome::Failed
		};

		super::Observe::Shared().RecordRequest(method, classification, outcome);

		return response;
	}

	if inner.result.is_empty() {
		super::Observe::Shared().RecordRequest(
			method,

			classification,

			Outcome::Failed,
		);

		return ErrResponse::Fn(
			request_id,

			-32000,

			format!("Method '{}' produced an empty response", method),
		);
	}

	let Is_Null = std::str::from_utf8(&inner.result)
		.ok()
		.and_then(|Text| {
			let Limit = Hosted::Boundary::Limit::Default::Fn();

			Hosted::Boundary::Decode::Fn(Text, &Limit).ok()
		})
		.is_some_and(|value| value.is_null());

	if Is_Null && matches!(classification.kind, Kind::Unknown | Kind::Gap) {
		let outcome = if classification.kind == Kind::Gap {
			Outcome::Gap
		} else {
			Outcome::Unknown
		};

		super::Observe::Shared().RecordRequest(method, classification, outcome);

		return ErrResponse::Fn(
			request_id,

			-32601,

			format!("Method '{}' not found", method),
		);
	}

	super::Observe::Shared().RecordRequest(
		method,

		classification,

		Outcome::Delivered,
	);

	response
}

/// Observe a request result that may already be a gRPC `Status` error.
pub fn FinishResult(
	method:&str,

	explicit_route:bool,

	result:Result<Response<GenericResponse>, Status>,
) -> Result<Response<GenericResponse>, Status> {

	match result {
		Ok(response) => Ok(Finish(method, explicit_route, response)),

		Err(status) => {
			let classification =
				super::Classify::Request(method, explicit_route);

			super::Observe::Shared().RecordRequest(
				method,

				classification,

				Outcome::Failed,
			);

			Err(status)
		},
	}
}

/// Build the crate's existing structured `-32000` error frame.
pub fn Failure(request_id:u64, message:String) -> Response<GenericResponse> {

	ErrResponse::Fn(request_id, -32000, message)
}
