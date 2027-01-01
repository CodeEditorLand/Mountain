//! # WindowDialogs::Dialog::ShowMessage: show a message and return the choice
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>, <Severity>) ->
//!   Response<GenericResponse>`: delegates `message`/`items` extraction to the
//!   `VSCodeAPI/window/showInformationMessage` tile
//!   (`VSCodeAPI::window::showInformationMessage::Effect::Resolve::Fn(&
//!   params_json)`), forwards the message and optional items plus the ext-host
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
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a malformed, empty or boundary-rejected
//!   instruction becomes `null` (explicit typed default policy), preserving the
//!   previous `unwrap_or(Value::Null)` fallback.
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

/// Maps a selected action title to the numeric handle the extension host
/// expects.
pub(crate) mod ActionHandle;

/// Normalizes action entries to `{ "title": ... }` objects.
pub(crate) mod ActionTitles;

/// Finds the ext-host `MainThreadMessageOptions` object in `<Params>`.
mod OptionsSource_Of;

/// Builds the provider options object from the offered actions and options.
pub(crate) mod MessageOptions;

/// Forward the message and optional pick list and return the selection.
pub async fn Fn(
	RequestID: u64,

	Params: Value,

	Environment: &MountainEnvironment,

	Severity: Severity::DTOSeverityEnum,
) -> Response<GenericResponse> {
	// The `VSCodeAPI/window/showInformationMessage` tile owns message/items
	// extraction; this arm keeps the caller's severity and the dialog result.
	let Params_JSON =
		serde_json::to_string(&Params).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::window::showInformationMessage::Contract::SURFACE::Const,

		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Limit = Hosted::Boundary::Limit::Default();

	let Parsed: Value = Hosted::Boundary::Decode::Fn(&Instruction, &Limit)
		.unwrap_or(Value::Null);

	let Message = M!(Owned(Parsed, "message", ""));

	let Item: Option<Value> = M!(Parsed |> Key("items") |> Clone)
		.filter(|Value| Value.as_array().is_some_and(|Item| !Item.is_empty()));

	match Environment
		.ShowMessage(
			Severity,
			Message,
			MessageOptions::Fn(
				Item.as_ref()
					.and_then(Value::as_array)
					.map(Vec::as_slice)
					.unwrap_or(&[]),
				OptionsSource_Of::Fn(&Params),
			),
		)
		.await
	{
		Ok(Some(Selected)) => {
			let Handle = Item
				.as_ref()
				.and_then(Value::as_array)
				.and_then(|Items| ActionHandle::Fn(Items, &Selected))
				.map_or(Value::Null, |Handle| json!(Handle));

			super::super::super::FileSystem::Ok::Fn(RequestID, &Handle)
		},

		Ok(None) => {
			super::super::super::FileSystem::Ok::Fn(RequestID, &Value::Null)
		},

		Err(Error) => {
			super::super::super::FileSystem::Err::Fn(
				RequestID,
				-32000,
				Error.to_string(),
			)
		},
	}
}

use serde_json::{Value, json};
use tonic::Response;
use Common::UserInterface::{
	DTO::Severity,
	Provider::UserInterfaceProviderTrait as _,
};
use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
