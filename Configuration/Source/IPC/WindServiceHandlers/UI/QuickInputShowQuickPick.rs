//! # Mountain::IPC::WindServiceHandlers::UI::QuickInputShowQuickPick
//!
//! ## What this is
//!
//! Wire method `quickInput:showQuickPick`: maps `[{label, description, detail,
//! picked}]` plus `{placeholder, canPickMany, title}` to the provider's
//! `QuickPick` DTO; returns the label array when `canPickMany`, else the first
//! label or `null`.
//!
//! ## What it refuses
//!
//! - Provider failures: `"quickInput:showQuickPick failed: …"`; no selection:
//!   `null`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::UserInterface::{
		DTO::{QuickPick, QuickPickItem},
		Provider::Trait as _,
	};

	let Items:Vec<QuickPickItem::Struct> = M!(Arguments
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

					Some(QuickPickItem::Struct {
						Label,
						Description,
						Detail,
						Picked:Some(Picked),
						AlwaysShow:Some(false),
					})
				})
				.collect()
		})
		|> Default);

	let Options = QuickPick::Struct {
		PlaceHolder:M!(
			Arguments
				|> Key(1)
				|> Child("placeholder")
				|> Texted
				|> Map(|S| S.to_string())
		),

		CanPickMany:Some(M!(
			Arguments
				|> Key(1)
				|> Child("canPickMany")
				|> Flagged
				|> Default
		)),

		Title:M!(
			Arguments
				|> Key(1)
				|> Child("title")
				|> Texted
				|> Map(|S| S.to_string())
		),
		..Default::default()
	};

	// Extract before move into ShowQuickPick.
	let CanPickMany = Options.CanPickMany == Some(true);

	let Result =
		RunTime.Environment.ShowQuickPick(Items, Some(Options)).await.map_err(
			|Error| format!("quickInput:showQuickPick failed: {}", Error),
		)?;

	match Result {
		// When canPickMany is true, VS Code expects an array; otherwise a
		// single string. .next() was always returning only the first item
		// even for multi-select, silently discarding all other selections.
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

		None => Ok(Value::Null),
	}
}
