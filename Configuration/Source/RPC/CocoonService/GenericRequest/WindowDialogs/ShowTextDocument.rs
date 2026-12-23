//! # WindowDialogs::ShowTextDocument: open a document in a view column
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   sends a round-trip UI request on `sky://window/showTextDocument` with
//!   `{preserveFocus, uri, viewColumn, selection?, pinned?}` and replies with
//!   Sky's reply (an object carrying the opened `uri`, `viewColumn` and the
//!   workbench `editorId` when available, or `null` when Sky could not open
//!   it). State machine: `OpenRequested` (request sent to Sky) -> `EditorShown`
//!   (Sky replied with the opened document) -> `EditorIdReturned`
//!   (`Protocol/Relay` maps the URI to the ext-host editor id).
//! - `MUST` accept the MainThread positional shape `[uri, options]` and the
//!   object shape `{uri, viewColumn, preserveFocus, selection, pinned,
//!   position, options}` (mechanism: `match` on `Params`).
//! - `MUST` map the ext-host 0-based `options.position` to the 1-based
//!   `viewColumn` (`>= 0` -> `position + 1`, `-2` stays `Beside`, active/absent
//!   -> `null`) and pass an explicit `viewColumn` through unchanged; the
//!   previous `+2` shift is gone (mechanism: `ViewColumnOf`).
//! - Refuses a failed UI request: returns `FileSystem::Err::Fn` with code
//!   `-32000` and `"editor.showTextDocument: <Error>"` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Selection and pin state are forwarded to Sky, which applies them through
//!   its `_workbench.open` command; Mountain does not itself move the cursor or
//!   pin the tab.
//! - A missing `uri` defaults to `null` (mechanism: `Params.get(0)` /
//!   `Params.get("uri")`).
//! - A missing or non-integer `viewColumn` stays `None` and is sent as JSON
//!   `null` (mechanism: `as_i64`).
//! - A missing or non-boolean `preserveFocus` defaults to `false` (mechanism:
//!   `as_bool` + `unwrap_or(false)`).
//! - A failed UI request is reported as `-32000`; Sky's
//!   `null`/`{success:false}` reply is returned unchanged so the ext host
//!   reports "Could NOT open editor".

use serde_json::{Value, json};
use tonic::Response;
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Maps the ext-host 0-based `EditorGroupColumn` to Mountain's 1-based view
/// column (`-2` = `Beside`, `-1` = active group).
fn ViewColumnFromPosition(Position:i64) -> Option<i64> {
	if Position >= 0 {
		Some(Position + 1)
	} else if Position == -2 {
		Some(-2)
	} else {
		None
	}
}

/// Reads the view column from the normalized object, its nested `options`, or
/// the positional options object. An explicit `viewColumn` wins over a 0-based
/// `position`.
fn ViewColumnOf(Options:&Value, Nested:&Value) -> Option<i64> {
	if let Some(Column) = Options.get("viewColumn").and_then(Value::as_i64) {
		return Some(Column);
	}

	if let Some(Position) = Options.get("position").and_then(Value::as_i64) {
		return ViewColumnFromPosition(Position);
	}

	if let Some(Column) = Nested.get("viewColumn").and_then(Value::as_i64) {
		return Some(Column);
	}

	if let Some(Position) = Nested.get("position").and_then(Value::as_i64) {
		return ViewColumnFromPosition(Position);
	}

	None
}

/// Emits the round-trip `sky://window/showTextDocument` request and returns
/// Sky's reply.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {
	let Positional = Params.is_array();

	let URI = match Positional {
		true => Params.get(0).cloned().unwrap_or(Value::Null),

		false => Params.get("uri").cloned().unwrap_or(Value::Null),
	};

	let Options = match Positional {
		true => Params.get(1).cloned().unwrap_or(Value::Null),

		false => Params.clone(),
	};

	let Nested = Options
		.get("options")
		.filter(|Each| Each.is_object())
		.cloned()
		.unwrap_or(Value::Null);

	let ViewColumn = ViewColumnOf(&Options, &Nested);

	let PreserveFocus = Options
		.get("preserveFocus")
		.and_then(Value::as_bool)
		.or_else(|| Nested.get("preserveFocus").and_then(Value::as_bool))
		.unwrap_or(false);

	let Selection = Options
		.get("selection")
		.cloned()
		.or_else(|| Nested.get("selection").cloned())
		.filter(|Each| !Each.is_null());

	let Pinned = Options
		.get("pinned")
		.and_then(Value::as_bool)
		.or_else(|| Nested.get("pinned").and_then(Value::as_bool));

	let mut Payload = json!({
		"preserveFocus": PreserveFocus,
		"uri": URI,
		"viewColumn": ViewColumn,
	});

	if let Some(Selection) = Selection {
		Payload["selection"] = Selection;
	}

	if let Some(Pinned) = Pinned {
		Payload["pinned"] = serde_json::Value::Bool(Pinned);
	}

	match crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
		Environment,
		"sky://window/showTextDocument",
		Payload,
	)
	.await
	{
		Ok(Reply) => super::super::FileSystem::Ok::Fn(RequestID, &Reply),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				format!("editor.showTextDocument: {}", Error),
			)
		},
	}
}
