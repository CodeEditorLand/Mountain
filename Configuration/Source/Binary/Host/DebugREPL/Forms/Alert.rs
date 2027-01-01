//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Alert: open a native message dialog
//!
//! ## Contract
//!
//! - `Build(<Request>) -> Result<Options, Failure>`: turns `alert <message...>
//!   [--title <t>] [--type info|warning|error] [--detail <d>] [--wait]
//!   [--timeout <ms>]` or `{"form":"alert","message":"...","title":"...",
//!   "type":"...","detail":"...","buttons":[...],"cancelId":N,"wait":true,
//!   "timeout_ms":N}` into the options object plus ledger metadata. Pure: no
//!   handle, no I/O.
//! - `Fn(<Request>) -> String`: records a `pending` alert in `Alerts`, spawns
//!   the real `NativeHost::Shell::Dialog::ShowMessageBox::Fn` handler on
//!   `tauri::async_runtime` with `[options]`, and answers at once with the
//!   alert record. With `wait`/`--wait` it blocks until the dialog is dismissed
//!   (`ok <record>`) or `timeout_ms` (default 30000) elapses (`err
//!   {"kind":"timeout","id":N}`).
//! - `MUST` delegate to the real handler so the dialog type, button labels and
//!   response index match Electron's `showMessageBox` (mechanism:
//!   `ShowMessageBox::Fn`).
//! - Refuses a missing handle with `not_ready` (mechanism: `match` on
//!   `Handles::Get::Fn`).
//!
//! ## Limits
//!
//! - The dialog is modal to the app window; a test that does not dismiss it
//!   leaves it pending in the ledger (`alerts` shows `status: pending`).
//! - Effective message/title mirror the handler's fallbacks (`FIDDEE needs your
//!   attention.` / `FIDDEE`) so the ledger matches what is shown.
//! - JS `alert()`/`confirm()`/`prompt()` dialogs are WebView-native and are not
//!   raised here; use `eval` (for example `window.alert("x")`) or CDP
//!   `Page.javascriptDialogOpening` to observe them.

/// Default bounded wait for `--wait`, in milliseconds, from the authored
/// `DebugREPL.Call` operation class.
pub const DefaultTimeout: u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds("DebugREPL.Call");

/// The message the handler shows when no message or detail is supplied.
pub const FallbackMessage: &str = "FIDDEE needs your attention.";

/// The title the handler shows when no title is supplied.
pub const FallbackTitle: &str = "FIDDEE";

/// The options object handed to `ShowMessageBox` plus ledger metadata.
pub struct Options {
	/// The positional options object: `{message?, title?, detail?, type,
	/// buttons?, cancelId?}`.
	pub Value: Value,

	/// Effective message shown in the dialog (fallback applied).
	pub Message: String,

	/// Effective title shown in the dialog (fallback applied).
	pub Title: String,

	/// Normalised dialog kind: `info`, `warning` or `error`.
	pub Kind: String,

	/// Whether the caller asked to wait for the dialog outcome.
	pub Wait: bool,

	/// Bounded wait in milliseconds.
	pub Timeout: u64,
}

/// Builds the `ShowMessageBox` options from a plain or JSON `alert` request.
pub fn Build(
	Request: &Request::DebugREPLRequestRow,
) -> Result<Options, Failure> {
	let (Message, Title, Kind, Detail, Buttons, CancelID, Wait, Timeout) =
		match &Request.JSON {
			Some(JSON) => {
				let Title = JSON
					.get("title")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Kind = JSON
					.get("type")
					.and_then(Value::as_str)
					.unwrap_or("info")
					.to_lowercase();

				let Detail = JSON
					.get("detail")
					.and_then(Value::as_str)
					.map(str::to_string);

				let Buttons = JSON
					.get("buttons")
					.and_then(Value::as_array)
					.cloned()
					.filter(|Each| !Each.is_empty());

				let CancelID = JSON.get("cancelId").and_then(Value::as_i64);

				let Wait =
					JSON.get("wait").and_then(Value::as_bool).unwrap_or(false);

				let Timeout = JSON
					.get("timeout_ms")
					.and_then(Value::as_u64)
					.unwrap_or(DefaultTimeout);

				(
					JSON.get("message")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),
					Title,
					Kind,
					Detail,
					Buttons,
					CancelID,
					Wait,
					Timeout,
				)
			},

			None => {
				let mut MessageWords: Vec<String> = Vec::new();

				let mut Title = String::new();

				let mut Kind = String::from("info");

				let mut Detail: Option<String> = None;

				let mut Wait = false;

				let mut Timeout = DefaultTimeout;

				let mut Index = 0;

				while Index < Request.Args.len() {
					match Request.Args[Index].as_str() {
						"--title" => {
							Index += 1;

							Title = Request
								.Args
								.get(Index)
								.cloned()
								.unwrap_or_default();
						},

						"--type" => {
							Index += 1;

							Kind = Request
								.Args
								.get(Index)
								.cloned()
								.unwrap_or_else(|| String::from("info"))
								.to_lowercase();
						},

						"--detail" => {
							Index += 1;

							Detail = Request.Args.get(Index).cloned();
						},

						"--wait" => Wait = true,

						"--timeout" => {
							Index += 1;

							Timeout = Request
								.Args
								.get(Index)
								.and_then(|Each| Each.parse().ok())
								.unwrap_or(DefaultTimeout);
						},

						Other => MessageWords.push(Other.to_string()),
					}

					Index += 1;
				}

				(
					MessageWords.join(" "),
					Title,
					Kind,
					Detail,
					None,
					None,
					Wait,
					Timeout,
				)
			},
		};

	let Kind = match Kind.as_str() {
		"warning" | "warn" => "warning",

		"error" => "error",

		_ => "info",
	}
	.to_string();

	let CleanDetail = Detail.filter(|Each| !Each.trim().is_empty());

	let EffectiveMessage = match Message.trim().is_empty() {
		true => {
			match CleanDetail.as_deref() {
				Some(Text) => Text.to_string(),

				None => FallbackMessage.to_string(),
			}
		},

		false => Message.clone(),
	};

	let EffectiveTitle = match Title.trim().is_empty() {
		true => FallbackTitle.to_string(),

		false => Title.clone(),
	};

	let mut Object = serde_json::Map::new();

	if !Message.trim().is_empty() {
		Object.insert(String::from("message"), Value::String(Message));
	}

	if !Title.trim().is_empty() {
		Object.insert(String::from("title"), Value::String(Title));
	}

	if let Some(Text) = CleanDetail {
		Object.insert(String::from("detail"), Value::String(Text));
	}

	Object.insert(String::from("type"), Value::String(Kind.clone()));

	if let Some(Items) = Buttons {
		Object.insert(String::from("buttons"), Value::Array(Items));
	}

	if let Some(Index) = CancelID {
		Object.insert(String::from("cancelId"), json!(Index));
	}

	Ok(Options {
		Value: Value::Object(Object),
		Message: EffectiveMessage,
		Title: EffectiveTitle,
		Kind,
		Wait,
		Timeout,
	})
}

/// Opens a native message dialog and answers with the alert record.
pub fn Fn(Request: &Request::DebugREPLRequestRow) -> String {
	let Options = match Build(Request) {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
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

	let ID = super::super::Alerts::Begin(
		Options.Message.clone(),
		Options.Title.clone(),
		Options.Kind.clone(),
	);

	let DialogOptions = Options.Value.clone();

	Hosted::Execution::Spawn::Tauri(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			super::super::Alerts::Finish(ID, crate::IPC::WindServiceHandlers::Native::NativeHost::Shell::Dialog::ShowMessageBox::Fn(
			Handle,

			vec![DialogOptions],
		)
		.await);
		},
	);

	if Options.Wait {
		match super::super::Alerts::Wait(ID, Options.Timeout) {
			Some(Entry) if Entry.Status == "pending" => {
				return Reply::Err(Failure::With(
					"timeout",
					format!(
						"timeout after {}ms waiting for alert {ID} to be dismissed",
						Options.Timeout
					),
					"id",
					json!(ID),
				));
			},

			Some(Entry) => return Reply::Ok(Entry.JSON()),

			None => {
				return Reply::Err(Failure::With(
					"dispatch",
					format!(
						"alert {ID} vanished from the ledger before it was answered"
					),
					"id",
					json!(ID),
				));
			},
		}
	}

	match super::super::Alerts::Find(ID) {
		Some(Entry) => Reply::Ok(Entry.JSON()),

		None => {
			Reply::Err(Failure::With(
				"dispatch",
				format!("alert {ID} vanished from the ledger"),
				"id",
				json!(ID),
			))
		},
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
