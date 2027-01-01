//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::QuickInput::QuickInputShowQuickPick: show a quick pick list
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `quickInput:showQuickPick`; maps the item array in argument 0 (`label`,
//!   `description`, `detail`, `picked`, `type`, `iconPath`/`iconPathDTO`,
//!   `buttons`, `tooltip`, `resourceUri`, `handle`) and the options object in
//!   argument 1 (`placeholder`, `canPickMany`, `title`, `ignoreFocusOut`,
//!   `matchOnDescription`, `matchOnDetail`) to the provider DTOs, calls
//!   `ShowQuickPick` and returns the selected labels as an array when
//!   `canPickMany` is true, otherwise the first label or `null`.
//! - `MUST` return `null` when the provider returns `None` (mechanism: `match`
//!   on the provider result).
//! - Refuses a provider failure by returning `"quickInput:showQuickPick failed:
//!   <error>"` (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - A missing or non-array item argument becomes an empty item list; a missing
//!   or non-string `label` becomes `""`, and `picked` defaults to `false`.
//! - Each item sets `AlwaysShow` to `Some(false)`; absent extended item fields
//!   stay `None`, malformed extended fields are omitted rather than rejected,
//!   and a `handle` above `u32::MAX` is ignored.
//! - `canPickMany` is read from argument 1 and defaults to `false`.

/// Shows a quick pick list built from arguments 0 and 1 and returns the
/// selection.
///
/// # Errors
///
/// Returns `quickInput:showQuickPick failed: <error>` when the provider fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Items: Vec<QuickPickItem::DTOQuickPickItem> = M!(Arguments
		.first()
		.and_then(|V| V.as_array())
		.map(|Arr| {
			Arr.iter()
				.filter_map(|Item| {
					let Label = M!(Item |> Key("label") |> Texted |> Or("") |> Genic);

					let Description = M!(Item
						|> Key("description")
						|> Texted
						|> Map(|S| S.to_string()));

					let Detail = M!(Item
						|> Key("detail")
						|> Texted
						|> Map(|S| S.to_string()));

					let Picked = M!(Item |> Key("picked") |> Flagged |> Or(false));

					let Kind = Item
						.get("type")
						.and_then(Value::as_str)
						.map(str::to_string);

					let IconPath = Item
						.get("iconPath")
						.or_else(|| Item.get("iconPathDTO"))
						.cloned();

					let Buttons = Item
						.get("buttons")
						.and_then(Value::as_array)
						.cloned();

					let Tooltip = Item.get("tooltip").cloned();

					let ResourceURI = Item.get("resourceUri").cloned();

					let Handle = Item
						.get("handle")
						.and_then(Value::as_u64)
						.and_then(|Each| u32::try_from(Each).ok());

					Some(QuickPickItem::DTOQuickPickItem {
						Label,
						Description,
						Detail,
						Picked:Some(Picked),
						AlwaysShow:Some(false),
						Kind,
						IconPath,
						Buttons,
						Tooltip,
						ResourceURI,
						Handle,
					})
				})
				.collect()
		})
		|> Default);

	let Options = QuickPick::DTOQuickPick {
		CanPickMany: Some(M!(
			Arguments
				|> Key(1)
				|> Child("canPickMany")
				|> Flagged
				|> Default
		)),

		PlaceHolder: M!(
			Arguments
				|> Key(1)
				|> Child("placeholder")
				|> Texted
				|> Map(|S| S.to_string())
		),

		Title: M!(
			Arguments
				|> Key(1)
				|> Child("title")
				|> Texted
				|> Map(|S| S.to_string())
		),

		IgnoreFocusOut: Some(M!(
			Arguments
				|> Key(1)
				|> Child("ignoreFocusOut")
				|> Flagged
				|> Default
		)),

		MatchOnDescription: Some(M!(
			Arguments
				|> Key(1)
				|> Child("matchOnDescription")
				|> Flagged
				|> Default
		)),

		MatchOnDetail: Some(M!(
			Arguments
				|> Key(1)
				|> Child("matchOnDetail")
				|> Flagged
				|> Default
		)),
		..Default::default()
	};

	// Capture canPickMany before Options moves into ShowQuickPick.
	let CanPickMany = Options.CanPickMany == Some(true);

	use Common::UserInterface::{
		DTO::{QuickPick, QuickPickItem},
		Provider::UserInterfaceProviderTrait as _,
	};

	match RunTime
		.Environment
		.ShowQuickPick(Items, Some(Options))
		.await
		.map_err(|Error| {
			format!("quickInput:showQuickPick failed: {}", Error)
		})? {
		// VS Code expects an array of labels when canPickMany is true, and a
		// single label string otherwise.
		Some(Labels) => {
			if CanPickMany {
				Ok(json!(Labels))
			} else {
				Ok(Labels
					.into_iter()
					.next()
					.map(|S| json!(S))
					.unwrap_or(Value::Null))
			}
		},

		None => {
			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UI:QuickInputShowQuickPick",
				),
			)
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
