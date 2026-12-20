//! # Mountain::IPC::WindServiceHandlers::Diagnostic::BootMarks: boot performance-mark round-trip
//!
//! ## Contract
//!
//! - `Get(ApplicationHandle) -> Result<Value, String>`: emits
//!   `sky://diagnostic/get-boot-marks` with a fresh request id, parks a oneshot
//!   sender and waits up to 1500 ms for the webview's marks array.
//! - `Respond(Arguments) -> Result<Value, String>`: resolves the parked request
//!   named by `Arguments[0]` with `Arguments[1]` (default empty array) and
//!   answers `null`.
//! - `MUST` drop the pending entry and answer an empty array when the wait
//!   times out, the emit fails or the response channel closes.
//! - Refuses a response with no matching request id by logging and resolving
//!   nothing (mechanism: `Option` from `HashMap::remove`).
//!
//! ## Limits
//!
//! - Never returns `Err`; failure paths answer an empty array or `null`.
//! - One pending table per process; responses are matched by request id only.
//!
//! Cohesive mechanism: RequestChannel, Pending, Table, Get and Respond share
//! the process-wide pending-request table.

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
};

use serde_json::{Value, json};

use tauri::Emitter;

use tokio::sync::oneshot;

use uuid::Uuid;

use crate::dev_log;

/// Channel the webview listens on; it answers through
/// `diagnostic:bootMarksResponse`.
const RequestChannel:&str = "sky://diagnostic/get-boot-marks";

/// Request id -> the oneshot that receives the webview's marks array.
type Pending = Mutex<HashMap<String, oneshot::Sender<Value>>>;

/// Returns the process-wide pending-request table, initialising it on first
/// use.
fn Table() -> &'static Pending {

	static PendingTable:OnceLock<Pending> = OnceLock::new();

	PendingTable.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Waits up to 1500 ms for the webview to answer with its performance marks.
///
/// Answers an empty array when the pending table is poisoned, the emit fails,
/// the response channel closes or the timeout expires.
pub async fn Get(ApplicationHandle:tauri::AppHandle) -> Result<Value, String> {

	let RequestID = Uuid::new_v4().to_string();

	let (Sender, Receiver) = oneshot::channel::<Value>();

	match Table().lock() {
		Ok(mut Guard) => {
			Guard.insert(RequestID.clone(), Sender);
		},

		Err(_) => {
			return Ok(Value::Array(vec![]));
		},
	}

	match ApplicationHandle
		.emit::<Value>(RequestChannel, json!({ "requestId": RequestID }))

	{
		Ok(_) => {},

		Err(Error) => {
			match Table().lock() {
				Ok(mut Guard) => {
					Guard.remove(&RequestID);
				},

				Err(_) => {},
			}

			dev_log!("diagnostic", "getBootMarks: emit failed: {}", Error);

			return Ok(Value::Array(vec![]));
		},
	}

	match tokio::time::timeout(std::time::Duration::from_millis(1500), Receiver)
		.await
	{
		Ok(Ok(Marks)) => Ok(Marks),

		Ok(Err(_)) => {
			dev_log!("diagnostic", "getBootMarks: response channel closed");

			Ok(Value::Array(vec![]))
		},

		Err(_) => {
			match Table().lock() {
				Ok(mut Guard) => {
					Guard.remove(&RequestID);
				},

				Err(_) => {},
			}

			dev_log!(
				"diagnostic",

				"getBootMarks: timed out waiting for webview"
			);

			Ok(Value::Array(vec![]))
		},
	}
}

/// Resolves the parked request named by `Arguments[0]` with `Arguments[1]`.
///
/// Answers `Value::Null` when the request id is missing or unknown.
pub async fn Respond(Arguments:Vec<Value>) -> Result<Value, String> {

	let RequestID = match Arguments.first().and_then(Value::as_str) {
		Some(ID) => ID.to_string(),

		None => {
			return Store::Discard::Ack(Store::Discard::Reason::New(
				"Diagnostic:BootMarks",
			));
		},
	};

	let Marks = Arguments.get(1).cloned().unwrap_or(Value::Array(vec![]));

	let Sender = match Table().lock() {
		Ok(mut Guard) => Guard.remove(&RequestID),

		Err(_) => None,
	};

	match Sender {
		Some(Sender) => {
			let _ = Sender.send(Marks);
		},

		None => {
			dev_log!(
				"diagnostic",

				"getBootMarks: response for unknown request {}",

				RequestID
			);
		},
	}

	Store::Discard::Ack(Store::Discard::Reason::New("Diagnostic:BootMarks"))
}
