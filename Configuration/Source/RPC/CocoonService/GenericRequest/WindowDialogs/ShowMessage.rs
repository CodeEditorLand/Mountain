//! # WindowDialogs::ShowMessage: show a message and return the choice
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>, <Severity>) ->
//!   Response<GenericResponse>`: delegates `message`/`items` extraction to the
//!   `VSCodeAPI/window/showInformationMessage` tile
//!   (`VSCodeAPI::window::showInformationMessage::Resolve(&params_json)`),
//!   forwards the message and optional items plus the ext-host
//!   `MainThreadMessageOptions` fields (`detail`, `modal`, `title`, `source`,
//!   `useCustom`, `notificationId`) to `Environment.ShowMessage` with
//!   `<Severity>`, and returns the selected action's numeric command handle
//!   (its `handle` field when present, otherwise its position in `items`) or
//!   `null` when dismissed or unmatched. The actions reach the provider as `{
//!   "actions": [{ "title": ... }, ...], "detail": ..., "modal": ... }` in the
//!   offered order.
//! - `MUST` treat `items` as absent unless it is a non-empty array (mechanism:
//!   `Filtered`).
//! - `MUST` resolve a selected title to a number, not a title string: the ext
//!   host's `$showMessage` reply is `number | undefined` and indexes the
//!   original `items` array with it (mechanism: `ActionHandle`).
//! - `MUST` find the options object in the wrapper `{ "options": {...} }` or in
//!   the positional item list (a `{ modal | detail | source | ... }` object)
//!   and forward its non-null fields unchanged.
//! - State machine: `Requested` -> `OptionsMapped` -> `Shown` ->
//!   `Selected`/`Cancelled`; a dismissed/cancelled message skips `Selected` and
//!   answers `null`.
//! - Refuses a failed dialog: returns `FileSystem::Err::Fn` with code `-32000`
//!   and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `message` defaults to `""` (tile `Resolve` returns the empty
//!   string for a non-string/absent message).
//! - Severity is chosen by the caller and not read from `Params`.
//! - A selected title that matches no action resolves to `null`; duplicate
//!   titles resolve to the first matching action.
//! - Options fields other than `detail`, `modal`, `title`, `source`,
//!   `useCustom` and `notificationId` are not forwarded.

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{DTO::Severity, Provider::Trait as _};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Maps a selected action title to the numeric handle the extension host
/// expects.
///
/// The ext host sends `handle` numbers on object actions; plain string actions
/// use their position in `Items` (the order the buttons were offered). Returns
/// `None` when `Selected` matches no action, which callers answer with `null`
/// (the ext host turns that into `undefined`).
pub(crate) fn ActionHandle(Items:&[Value], Selected:&str) -> Option<u64> {
	let Index = Items.iter().position(|Item| {
		match Item {
			Value::String(Title) => Title == Selected,

			Value::Object(Object) => {
				Object.get("title").and_then(Value::as_str) == Some(Selected)
			},

			_ => false,
		}
	})?;

	Some(
		Items[Index]
			.get("handle")
			.and_then(Value::as_u64)
			.unwrap_or(Index as u64),
	)
}

/// Normalizes action entries to `{ "title": ... }` objects, keeping the
/// offered order, so Sky always has a title to resolve back.
pub(crate) fn ActionTitles(Items:&[Value]) -> Vec<Value> {
	Items
		.iter()
		.map(|Item| {
			match Item {
				Value::String(Title) => json!({ "title": Title }),

				_ => Item.clone(),
			}
		})
		.collect()
}

/// Finds the ext-host `MainThreadMessageOptions` object in `<Params>`.
fn OptionsSource_Of(Params:&Value) -> Option<&Value> {
	match Params {
		Value::Object(Map) => {
			Map.get("options").filter(|Each| Each.is_object()).or_else(|| {
				Params
					.get("modal")
					.or_else(|| Params.get("detail"))
					.and(Some(Params))
			})
		},

		Value::Array(Items) => {
			Items.iter().find(|Each| {
				Each.is_object()
					&& (Each.get("modal").is_some()
						|| Each.get("detail").is_some()
						|| Each.get("source").is_some()
						|| Each.get("useCustom").is_some()
						|| Each.get("notificationId").is_some())
			})
		},

		_ => None,
	}
}

/// Builds the provider options object from the offered actions and the
/// ext-host message options.
///
/// Returns `None` when neither actions nor options are present.
pub(crate) fn MessageOptions(
	Items:&[Value],

	Source:Option<&Value>,
) -> Option<Value> {
	let mut Map = serde_json::Map::new();

	if !Items.is_empty() {
		Map.insert("actions".to_string(), json!(ActionTitles(Items)));
	}

	if let Some(Source) = Source.and_then(Value::as_object) {
		for Key in [
			"detail",
			"modal",
			"title",
			"source",
			"useCustom",
			"notificationId",
		] {
			if let Some(Value) = Source.get(Key) {
				if !Value.is_null() {
					Map.insert(Key.to_string(), Value.clone());
				}
			}
		}
	}

	match Map.is_empty() {
		true => None,

		false => Some(Value::Object(Map)),
	}
}

/// Forward the message and optional pick list and return the selection.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,

	Severity:Severity::Enum,
) -> Response<GenericResponse> {
	// The `VSCodeAPI/window/showInformationMessage` tile owns message/items
	// extraction; this arm keeps the caller's severity and the dialog result.
	let Params_JSON =
		serde_json::to_string(&Params).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Dispatch(
		crate::VSCodeAPI::window::showInformationMessage::SURFACE,
		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Parsed:Value =
		serde_json::from_str(&Instruction).unwrap_or(Value::Null);

	let Message =
		Parsed.get("message").and_then(Value::as_str).unwrap_or("").to_string();

	let Item:Option<Value> = Parsed
		.get("items")
		.cloned()
		.filter(|Value| Value.as_array().is_some_and(|Item| !Item.is_empty()));

	let Options = MessageOptions(
		Item.as_ref()
			.and_then(Value::as_array)
			.map(Vec::as_slice)
			.unwrap_or(&[]),
		OptionsSource_Of(&Params),
	);

	match Environment.ShowMessage(Severity, Message, Options).await {
		Ok(Some(Selected)) => {
			let Handle = Item
				.as_ref()
				.and_then(Value::as_array)
				.and_then(|Items| ActionHandle(Items, &Selected))
				.map_or(Value::Null, |Handle| json!(Handle));

			super::super::FileSystem::Ok::Fn(RequestID, &Handle)
		},

		Ok(None) => super::super::FileSystem::Ok::Fn(RequestID, &Value::Null),

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}
