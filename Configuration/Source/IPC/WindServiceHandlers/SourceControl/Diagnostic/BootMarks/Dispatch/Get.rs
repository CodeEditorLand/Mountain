//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Dispatch::Get: get boot marks

/// Waits up to 1500 ms for the webview to answer with its performance marks.
///
/// Answers an empty array when the pending table is poisoned, the emit fails,
/// the response channel closes or the timeout expires.
pub async fn Fn(ApplicationHandle:tauri::AppHandle) -> Result<Value, String> {

	let RequestID = Uuid::new_v4().to_string();

	let (Sender, Receiver) = oneshot::channel::<Value>();

	match super::super::State::Table::Fn().lock() {
		Ok(mut Guard) => {
			Guard.insert(RequestID.clone(), Sender);
		},

		Err(_) => {
			return Ok(Value::Array(vec![]));
		},
	}

	match ApplicationHandle.emit::<Value>(
		super::super::Contract::RequestChannel::Const,

		json!({ "requestId": RequestID }),
	) {
		Ok(_) => {},

		Err(Error) => {
			match super::super::State::Table::Fn().lock() {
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
			match super::super::State::Table::Fn().lock() {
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

use serde_json::{Value, json};

use tauri::Emitter;

use tokio::sync::oneshot;

use uuid::Uuid;

use crate::dev_log;
