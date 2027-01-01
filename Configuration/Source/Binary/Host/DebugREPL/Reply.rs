//! # LibraryMountain::Binary::Host::DebugREPL::Reply: wire reply formatting
//!
//! ## Contract
//!
//! - `Ok(<Value>) -> String`: renders `ok <compact JSON>` for one structured
//!   form result.
//! - `Err(<Failure>) -> String`: renders `err <compact JSON>` carrying `error`,
//!   `kind` and any extra fields of the failure.
//! - `Refused(<Message>) -> String`: renders the legacy `refused: <message>`
//!   line used for unknown forms and unknown `source` names.
//! - `Failure::New(<Kind>, <Message>)` / `Failure::With(<Kind>, <Message>,
//!   <Key>, <Value>)`: build a structured failure without panicking.
//! - `MUST` keep every reply on one line: JSON is compact and any newline in a
//!   message is escaped by the JSON encoder (mechanism:
//!   `serde_json::to_string`).
//!
//! ## Limits
//!
//! - Never panics: a value that cannot be serialised degrades to a constant
//!   `err` line with `kind` `serialize`.
//! - `kind` is a stable machine tag (`parse`, `usage`, `unavailable`,
//!   `not_ready`, `timeout`, `dispatch`, `eval_error`, `command_error`,
//!   `limit`, `serialize`).

/// A structured error reply: `kind` is a stable machine tag, `message` is
/// human-readable, `fields` carries optional extras such as `id` or `method`.
#[derive(Debug)]
pub struct Failure {
	/// Stable machine tag (`parse`, `usage`, `not_ready`, `timeout`, ...).
	pub kind: &'static str,

	/// Human-readable explanation.
	pub message: String,

	/// Extra fields merged into the `err` JSON object.
	pub fields: Vec<(&'static str, Value)>,
}

impl Failure {
	/// Builds a failure with no extra fields.
	pub fn New(kind: &'static str, message: impl Into<String>) -> Self {
		Self { kind, message: message.into(), fields: Vec::new() }
	}

	/// Builds a failure carrying one extra JSON field.
	pub fn With(
		kind: &'static str,

		message: impl Into<String>,

		key: &'static str,

		value: Value,
	) -> Self {
		Self { kind, message: message.into(), fields: vec![(key, value)] }
	}
}

/// Renders a success reply: `ok <compact JSON>`.
pub fn Ok(Value: Value) -> String {
	match serde_json::to_string(&Value) {
		std::result::Result::Ok(Text) => format!("ok {Text}"),

		std::result::Result::Err(_) => {
			String::from(
				"err {\"error\":\"reply value is not JSON-serializable\",\"kind\":\"serialize\"}",
			)
		},
	}
}

/// Renders an error reply: `err <compact JSON>`.
pub fn Err(Failure: Failure) -> String {
	let mut Object = serde_json::Map::new();

	Object.insert(String::from("error"), Value::String(Failure.message));

	Object
		.insert(String::from("kind"), Value::String(Failure.kind.to_string()));

	for (Key, Value) in Failure.fields {
		Object.insert(Key.to_string(), Value);
	}

	match serde_json::to_string(&Value::Object(Object)) {
		std::result::Result::Ok(Text) => format!("err {Text}"),

		std::result::Result::Err(_) => {
			String::from(
				"err {\"error\":\"reply value is not JSON-serializable\",\"kind\":\"serialize\"}",
			)
		},
	}
}

/// Renders the legacy refusal line for unknown forms and sources.
pub fn Refused(Message: impl Into<String>) -> String {
	format!("refused: {}", Message.into())
}

use serde_json::Value;
