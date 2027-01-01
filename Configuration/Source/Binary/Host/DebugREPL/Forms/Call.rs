//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Call: dispatch one renderer IPC method
//!
//! ## Contract
//!
//! - `Fn(<Request>) -> String`: accepts `call <method> [params-json]` or
//!   `{"form":"call","method":"...","params":<json>,"timeout_ms":N,
//!   "correlation_id":"..."}`.
//! - `MUST` dispatch through the same transport-neutral path as
//!   `MountainIPCInvoke`: a
//!   `TauriRendererTransport::TransportTauriRendererTransport` wrapping the
//!   captured `AppHandle`, then `DispatchRendererMethod::Fn` (mechanism:
//!   `TauriRendererTransport::TransportTauriRendererTransport::New` +
//!   `DispatchRendererMethod::Fn`).
//! - Runs the async dispatch on `tauri::async_runtime::spawn` off the REPL
//!   client thread and waits on a channel for at most `timeout_ms` (default
//!   30000). Success is `ok {"method","result"}`; a handler error is `err
//!   {"kind":"dispatch","error","method"}`; a timeout is `err
//!   {"kind":"timeout","error","method"}`.
//! - Refuses missing `method` (`usage`), invalid params JSON (`parse`) and a
//!   missing handle or unmanaged runtime (`not_ready`) before dispatching
//!   (mechanism: explicit `match` arms, no `unwrap` on request input).
//!
//! ## Limits
//!
//! - Does not validate the method name; unknown methods come back as the
//!   dispatcher's own error string (`kind` `dispatch`).
//! - Array params pass through as positional arguments; a non-array value wraps
//!   as one argument (the `DispatchRendererMethod` contract).
//! - A method that blocks (for example `nativeHost:showMessageBox`) holds this
//!   reply until it returns or the timeout fires; use `alert` for a
//!   non-blocking dialog.

/// Default bounded wait for one dispatch, in milliseconds, from the authored
/// `DebugREPL.Call` operation class.
pub const DefaultTimeout: u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds("DebugREPL.Call");

/// Dispatches one renderer IPC method and returns its JSON result.
pub fn Fn(Request: &Request::DebugREPLRequestRow) -> String {
	let (Method, Params, Timeout, Correlation) = match &Request.JSON {
		Some(JSON) => {
			let Params =
				JSON.get("params").cloned().unwrap_or_else(|| json!([]));

			let Timeout = JSON
				.get("timeout_ms")
				.and_then(Value::as_u64)
				.unwrap_or(DefaultTimeout);

			let Correlation = JSON
				.get("correlation_id")
				.and_then(Value::as_str)
				.map(str::to_string);

			(
				match JSON.get("method").and_then(Value::as_str) {
					Some(Each) if !Each.trim().is_empty() => {
						Each.trim().to_string()
					},

					_ => {
						return Reply::Err(Failure::New(
							"usage",
							"usage: {\"form\":\"call\",\"method\":\"<ipc-method>\",\
					 \"params\":<json>}",
						));
					},
				},
				Params,
				Timeout,
				Correlation,
			)
		},

		None => {
			let (Method, Remainder) = match Request
				.Rest
				.split_once(char::is_whitespace)
			{
				Some((Method, Remainder)) => (Method.trim(), Remainder.trim()),

				None => (Request.Rest.trim(), ""),
			};

			if Method.is_empty() {
				return Reply::Err(Failure::New(
					"usage",
					"usage: call <method> [params-json]",
				));
			}

			(
				Method.to_string(),
				if Remainder.is_empty() {
					json!([])
				} else {
					match serde_json::from_str::<Value>(Remainder) {
						Ok(Each) => Each,

						Err(Error) => {
							return Reply::Err(Failure::New(
								"parse",
								format!("invalid params JSON: {Error}"),
							));
						},
					}
				},
				DefaultTimeout,
				None,
			)
		},
	};

	let Handle = match super::super::Handles::Get::Fn() {
		Some(Each) => Each,

		None => {
			return Reply::Err(Failure::New(
				"not_ready",
				"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
			));
		},
	};

	{
		use tauri::Manager;

		if Handle.try_state::<Arc<ApplicationRunTime>>().is_none() {
			return Reply::Err(Failure::New(
				"not_ready",
				"not ready: ApplicationRunTime is not managed yet \
				 (Services::Fn runs right after the window is built; retry \
				 shortly)",
			));
		}
	}

	let Transport =
		TauriRendererTransport::TransportTauriRendererTransport::New(Handle);

	let (Sender, Receiver) = std::sync::mpsc::channel();

	let TaskMethod = Method.clone();

	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let _ = Sender.send(
				DispatchRendererMethod::Fn(
					&Transport,
					TaskMethod,
					Params,
					Correlation,
				)
				.await,
			);
		},
	);

	match Receiver.recv_timeout(std::time::Duration::from_millis(Timeout)) {
		Ok(Ok(Answer)) => {
			Reply::Ok(json!({ "method": Method, "result": Answer }))
		},

		Ok(Err(Error)) => {
			Reply::Err(Failure::With(
				"dispatch",
				Error,
				"method",
				json!(Method),
			))
		},

		Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
			Reply::Err(Failure::With(
				"timeout",
				format!(
					"timeout after {Timeout}ms waiting for `{Method}` to return"
				),
				"method",
				json!(Method),
			))
		},

		Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
			Reply::Err(Failure::With(
				"dispatch",
				format!(
					"`{Method}` terminated without a reply (handler panicked or \
					 the runtime shut down)"
				),
				"method",
				json!(Method),
			))
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Transport::RendererAdapter::{
		Operations::DispatchRendererMethod,
		Transport::TauriRendererTransport,
	},
};
use super::super::{Reply, Reply::Failure, Request};
