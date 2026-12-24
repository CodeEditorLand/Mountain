//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::Parameters::EntryFromParameters: status-bar entry builder
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Result<Struct, String>`: builds the status-bar entry from
//!   either the object shape used by `$statusBar:set` or the positional
//!   MainThreadStatusBarShape.$setEntry arguments.
//! - Refuses a missing `id` with `Err("$statusBar:set-entry: missing 'id'
//!   field")`.
//!
//! ## Limits
//!
//! - Does not validate `text` or optional fields; missing values become empty
//!   strings, `false` or `None`.

/// Builds the status-bar entry from either the object shape used by
/// `$statusBar:set` or the positional MainThreadStatusBarShape.$setEntry
/// arguments.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Interface::StatusBar) fn Fn(
	Parameters:&Value,
) -> Result<Struct, String> {
	if let Some(Object) = Parameters.as_object() {
		let EntryID = M!(Object |> Key("id") |> Texted |> Or(""));

		if EntryID.is_empty() {
			return Err("$statusBar:set-entry: missing 'id' field".to_string());
		}

		let ItemID = M!(Object |> Key("itemId") |> Texted |> Or(EntryID));

		let ExtensionID = ObjStr(Parameters, "extensionId");

		let Text = ObjStr(Parameters, "text").to_string();

		let Tooltip = Object.get("tooltip").cloned();

		let Command = Object.get("command").cloned();

		let Color = Object.get("color").cloned();

		let BackgroundColor = Object.get("backgroundColor").cloned();

		let IsAlignedLeft = ObjBool(Parameters, "alignLeft");

		let Priority = ObjF64(Parameters, "priority");

		let Accessibility = Object.get("accessibilityInformation").cloned();

		return Ok(Struct {
			EntryIdentifier:EntryID.to_string(),
			ItemIdentifier:ItemID.to_string(),
			ExtensionIdentifier:ExtensionID.to_string(),
			Name:None,
			Text,
			Tooltip,
			HasTooltipProvider:false,
			Command,
			Color,
			BackgroundColor,
			IsAlignedLeft,
			Priority,
			AccessibilityInformation:Accessibility,
		});
	}

	let EntryID =
		Parameters.get(0).and_then(Value::as_str).unwrap_or("").to_string();

	if EntryID.is_empty() {
		return Err("$statusBar:set-entry: missing 'id' field".to_string());
	}

	let ItemID = Parameters
		.get(1)
		.and_then(Value::as_str)
		.unwrap_or(EntryID.as_str())
		.to_string();

	let ExtensionID =
		Parameters.get(2).and_then(Value::as_str).unwrap_or("").to_string();

	let Name = Parameters.get(3).and_then(Value::as_str).map(str::to_string);

	let Text =
		Parameters.get(4).and_then(Value::as_str).unwrap_or("").to_string();

	let Tooltip = Parameters.get(5).cloned().filter(|Value_| !Value_.is_null());

	let HasTooltipProvider =
		Parameters.get(6).and_then(Value::as_bool).unwrap_or(false);

	let Command = Parameters.get(7).cloned().filter(|Value_| !Value_.is_null());

	let Color = Parameters.get(8).cloned().filter(|Value_| !Value_.is_null());

	let BackgroundColor =
		Parameters.get(9).cloned().filter(|Value_| !Value_.is_null());

	let IsAlignedLeft =
		Parameters.get(10).and_then(Value::as_bool).unwrap_or(true);

	let Priority = Parameters.get(11).and_then(Value::as_f64);

	let Accessibility =
		Parameters.get(12).cloned().filter(|Value_| !Value_.is_null());

	Ok(Struct {
		EntryIdentifier:EntryID,
		ItemIdentifier:ItemID,
		ExtensionIdentifier:ExtensionID,
		Name,
		Text,
		Tooltip,
		HasTooltipProvider,
		Command,
		Color,
		BackgroundColor,
		IsAlignedLeft,
		Priority,
		AccessibilityInformation:Accessibility,
	})
}

use Common::StatusBar::DTO::Struct;
use serde_json::Value;

use crate::Track::Effect::CreateEffectForRequest::Utilities::Params::{
	Object::ObjBool::Fn as ObjBool,
	Object::ObjF64::Fn as ObjF64,
	Object::ObjStr::Fn as ObjStr,
};
