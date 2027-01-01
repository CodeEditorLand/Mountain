//! # LibraryMountain::Command::Keybinding::CheckKeybindingConflicts: conflict check
//!
//! ## Contract
//!
//! - `CheckKeybindingConflicts(<ApplicationHandle>, <Keybinding>) ->
//!   Result<Value, String>`: returns `{ "conflicts": [...] }` for every
//!   resolved keybinding whose normalised key expression equals the normalised
//!   candidate (modifier aliases collapsed, canonical order, chord
//!   stroke-for-stroke), each entry carrying `key`, `command`, `when`, `source`
//!   and `guarded`.
//! - `guarded` is `true` when the rule carries a textual `when` clause.
//! - Refuses a keybinding-provider failure: the error propagates as `Err`
//!   (mechanism: `Result`/`?`).
//!
//! ## Limits
//!
//! - An empty rule list yields an empty `conflicts` array.
//! - Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.

#[command]
/// Reports resolved keybindings that conflict with the candidate key.
///
/// # Errors
///
/// Returns the provider's error as a string.
///
/// # Panics
///
/// Panics when no `Arc<ApplicationRunTime>` was managed into Tauri state.
pub async fn CheckKeybindingConflicts(
	ApplicationHandle: AppHandle<Wry>,

	Keybinding: String,
) -> Result<Value, String> {
	dev_log!("keybinding", "checking conflicts for keybinding: {}", Keybinding);

	let RunTime = ApplicationHandle.state::<Arc<Runtime>>().inner().clone();

	let Provider: Arc<dyn Keybinding::WorkbenchKeybinding> =
		RunTime.Environment.Require();

	let Rules = M!(Provider
		.GetResolvedKeybinding()
		.await
		|> Text)?;

	let Normalized = deserialize::Key::NormalizeKeyExpression::Fn(&Keybinding);

	let Conflicts: Vec<Value> = M!(Rules
		|> Arrayed
		|> Map(|All| {
			All.iter()
				.filter(|Rule| {
					M!(Rule
						|> Key("key")
						|> Texted
						|> Map(|Key| deserialize::Key::NormalizeKeyExpression::Fn(Key)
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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager, Wry, command};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as Runtime,
	VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize,
	dev_log,
};
