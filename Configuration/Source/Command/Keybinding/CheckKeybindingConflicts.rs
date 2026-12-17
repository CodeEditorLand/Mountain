//! # Mountain::Command::Keybinding::CheckKeybindingConflicts
//!
//! ## What this is
//!
//! Tauri command `CheckKeybindingConflicts`: reports every resolved keybinding
//! whose normalised key expression collides with the candidate (modifier
//! aliases collapsed, canonical order, chord stroke-for-stroke), with a
//! `guarded` flag marking bindings that carry a `when` clause.
//!
//! ## What it refuses
//!
//! - Nothing locally: an empty rule list yields an empty `conflicts` array.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Keybinding,
	Keybinding::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	Environment::Utility::WhenClause,
	RunTime::ApplicationRunTime::ApplicationRunTime as Runtime,
	dev_log,
};

#[command]
/// Checks keybinding conflicts.
pub async fn CheckKeybindingConflicts(
	ApplicationHandle:AppHandle<Wry>,

	Keybinding:String,
) -> Result<Value, String> {
	dev_log!("keybinding", "checking conflicts for keybinding: {}", Keybinding);

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let Provider:Arc<dyn Keybinding::Provider::Trait> =
		RunTime.Environment.Require();

	let Rules = M!(Provider
		.GetResolvedKeybinding()
		.await
		|> Text)?;

	let Normalized = WhenClause::NormalizeKeyExpression(&Keybinding);

	let Conflicts:Vec<Value> = M!(Rules
		|> Arrayed
		|> Map(|All| {
			All.iter()
				.filter(|Rule| {
					M!(Rule
						|> Key("key")
						|> Texted
						|> Map(|Key| WhenClause::NormalizeKeyExpression(Key)
							== Normalized)
						|> Default)
				})
				.map(|Rule| {
					json!({
						"key": M!(Rule |> Key("key") |> Clone |> Null),
						"command": M!(Rule |> Key("command") |> Clone |> Null),
						"when": M!(Rule |> Key("when") |> Clone |> Null),
						"source": M!(Rule |> Key("source") |> Clone |> Null),
						"guarded": M!(Rule |> Key("when") |> Texted).is_some(),
					})
				})
				.collect()
		})
		|> Default);

	Ok(json!({ "conflicts": Conflicts }))
}
