//! # Mountain::IPC::WindServiceHandlers::Diagnostic::BootMarks
//!
//! ## What this is
//!
//! `diagnostic:getBootMarks`: asks the webview for its `performance.mark`
//! entries (boot-phase timings such as `land:*`, TTFB, DOMContentLoaded) and
//! waits for the answer. `Get` emits `sky://diagnostic/get-boot-marks` with a
//! fresh request id, parks a oneshot sender in the pending table and awaits it
//! up to 1500 ms; `Respond` (the `diagnostic:bootMarksResponse` wire command)
//! resolves the sender with the marks array.
//!
//! ## What it refuses
//!
//! - No answer within 1500 ms: the pending entry is dropped and an empty array
//!   is returned (never a hung promise).
//! - A response with no matching request id: `Ok(Value::Null)`, nothing
//!   resolved.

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

fn Table() -> &'static Pending {
	static PendingTable:OnceLock<Pending> = OnceLock::new();

	PendingTable.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Waits up to 1500 ms for the webview to answer with its performance marks.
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

/// Resolves the parked request with `[requestId, marks]`.
pub async fn Respond(Arguments:Vec<Value>) -> Result<Value, String> {
	let RequestID = match Arguments.first().and_then(Value::as_str) {
		Some(ID) => ID.to_string(),

		None => {
			return Ok(Value::Null);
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

	Ok(Value::Null)
}
