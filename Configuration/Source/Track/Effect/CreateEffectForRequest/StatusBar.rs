//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar: status-bar methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `$statusBar:` prefix,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage`.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$statusBar:set`, `$statusBar:dispose`,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage`; returns `None`
//!   otherwise.
//! - `$statusBar:set` refuses a missing `id` and `$statusBar:dispose`,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage` refuse a missing or
//!   empty id (mechanism: `Require`/`filter` mapped into `Err(String)`).
//! - `MUST` treat disposal as an explicit request: `$disposeStatusBarMessage`
//!   is a separate matched method, not inferred from the next message.
//!
//! ## Limits
//!
//! - Does not claim `setStatusBarText`: `Matches` rejects it, so its
//!   `CreateEffect` arm is unreachable through the `Try!` dispatcher.
//! - Does not validate `text` or optional fields; missing values become empty
//!   strings, `false` or `None`.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a status-bar method.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Matches("StatusBar", MethodName)
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	StatusBar::{DTO::Struct, Provider::Trait},
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{
		ObjBool,
		ObjF64,
		ObjStr,
		StringAt,
	},
	MappedEffectType::MappedEffect,
};

/// Builds the status-bar entry from either the object shape used by
/// `$statusBar:set` or the positional MainThreadStatusBarShape.$setEntry
/// arguments.
fn EntryFromParameters(Parameters:&Value) -> Result<Struct, String> {

	if let Some(Object) = Parameters.as_object() {
		let EntryID = M!(Object |> Key("id") |> Texted |> Or(""));

		if EntryID.is_empty() {
			return Err(
				"$statusBar:set-entry: missing 'id' field".to_string()
			);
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

	let EntryID = Parameters
		.get(0)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	if EntryID.is_empty() {
		return Err("$statusBar:set-entry: missing 'id' field".to_string());
	}

	let ItemID = Parameters
		.get(1)
		.and_then(Value::as_str)
		.unwrap_or(EntryID.as_str())
		.to_string();

	let ExtensionID = Parameters
		.get(2)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Name = Parameters
		.get(3)
		.and_then(Value::as_str)
		.map(str::to_string);

	let Text = Parameters
		.get(4)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Tooltip = Parameters
		.get(5)
		.cloned()
		.filter(|Value_| !Value_.is_null());

	let HasTooltipProvider = Parameters
		.get(6)
		.and_then(Value::as_bool)
		.unwrap_or(false);

	let Command = Parameters
		.get(7)
		.cloned()
		.filter(|Value_| !Value_.is_null());

	let Color = Parameters
		.get(8)
		.cloned()
		.filter(|Value_| !Value_.is_null());

	let BackgroundColor = Parameters
		.get(9)
		.cloned()
		.filter(|Value_| !Value_.is_null());

	let IsAlignedLeft = Parameters
		.get(10)
		.and_then(Value::as_bool)
		.unwrap_or(true);

	let Priority = Parameters.get(11).and_then(Value::as_f64);

	let Accessibility = Parameters
		.get(12)
		.cloned()
		.filter(|Value_| !Value_.is_null());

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

/// Builds the effect for a status-bar method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to `null` or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"$statusBar:set" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				// The extension host serialises this as an object with named
				// fields, matching the shape used by the RPC
				// layer (EntryIdentifier = id).
				let Parameters = Parameters.clone();

				let entry_id = M!(Parameters
					|> Key("id")
					|> Texted
					|> Require("$statusBar:set: missing 'id' field"))?;

				let item_id =
					M!(Parameters |> Key("itemId") |> Texted |> Or(entry_id));

				let ext_id = ObjStr(&Parameters, "extensionId");

				let text = ObjStr(&Parameters, "text").to_string();

				let tooltip = M!(Parameters |> Key("tooltip") |> Clone);

				let command = M!(Parameters |> Key("command") |> Clone);

				let color = M!(Parameters |> Key("color") |> Clone);

				let background_color =
					M!(Parameters |> Key("backgroundColor") |> Clone);

				let is_aligned_left = ObjBool(&Parameters, "alignLeft");

				let priority = ObjF64(&Parameters, "priority");

				let accessibility =
					M!(Parameters |> Key("accessibilityInformation") |> Clone);

				let entry = Struct {
					EntryIdentifier:entry_id.to_string(),
					ItemIdentifier:item_id.to_string(),
					ExtensionIdentifier:ext_id.to_string(),
					Name:None,
					Text:text,
					Tooltip:tooltip,
					HasTooltipProvider:false,
					Command:command,
					Color:color,
					BackgroundColor:background_color,
					IsAlignedLeft:is_aligned_left,
					Priority:priority,
					AccessibilityInformation:accessibility,
				};

				M!(provider
					.SetStatusBarEntry(entry)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$statusBar:dispose" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				// Require a non-empty id so a missing id cannot silently
				// target the wrong entry.
				let id = M!(Parameters
					|> Key(0)
					|> Texted
					|> Filtered(|s| !s.is_empty())
					|> Require("$statusBar:dispose: missing or empty entry id"))?;

				M!(provider
					.DisposeStatusBarEntry(id.to_string())
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStatusBarShape.$setEntry and the canonical
		// `$statusBar:set-entry` / `$statusBar:update` spellings. The
		// positional argument order follows the extension protocol.
		"$statusBar:set-entry" | "$statusBar:setEntry" | "$statusBar:update" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let entry = EntryFromParameters(&Parameters)?;

				M!(provider
					.SetStatusBarEntry(entry)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadStatusBarShape.$disposeEntry and the canonical
		// `$statusBar:dispose-entry` spelling (the legacy `$statusBar:dispose`
		// arm above handles the positional Cocoon shape).
		"$statusBar:dispose-entry" | "$statusBar:disposeEntry" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let id = match &Parameters {
					Value::Array(Items) => Items
						.first()
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					Value::Object(Object) => Object
						.get("id")
						.or_else(|| Object.get("entryId"))
						.or_else(|| Object.get("handle"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => String::new(),
				};

				if id.is_empty() {
					return Err(
						"$statusBar:dispose-entry: missing or empty entry \
						 id"
							.to_string(),
					);
				}

				M!(provider
					.DisposeStatusBarEntry(id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// Temporary status-bar messages from the canonical channel family.
		"$statusBar:set-message" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let (id, text) = match &Parameters {
					Value::Object(Object) => {
						let ID = Object
							.get("id")
							.or_else(|| Object.get("messageId"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						let Text = Object
							.get("text")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string();

						(ID, Text)
					},

					_ => (
						StringAt(&Parameters, 0),

						StringAt(&Parameters, 1),
					),
				};

				if id.is_empty() {
					return Err(
						"$statusBar:set-message: missing or empty message \
						 id"
							.to_string(),
					);
				}

				M!(provider
					.SetStatusBarMessage(id, text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$statusBar:dispose-message" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let id = match &Parameters {
					Value::Object(Object) => Object
						.get("id")
						.or_else(|| Object.get("messageId"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => StringAt(&Parameters, 0),
				};

				if id.is_empty() {
					return Err(
						"$statusBar:dispose-message: missing or empty \
						 message id"
							.to_string(),
					);
				}

				M!(provider
					.DisposeStatusBarMessage(id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// Cocoon's `Window/Status/Bar.ts` sends `setStatusBarText` when an
		// extension's StatusBarItem text mutates (`set text(...)`). It carries
		// `{ itemID, text }` only - the rest of the entry (id, alignment,
		// priority, etc.) was set when the item was first created. Forward to
		// the StatusBarProvider's text-only mutation path. `Matches` does not
		// claim `setStatusBarText`, so this arm is unreachable through the
		// `Try!` dispatcher.
		"setStatusBarText" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let item_id = ObjStr(&Parameters, "itemId");

				if item_id.is_empty() {
					return Err(
						"setStatusBarText: missing 'itemId' field".to_string()
					);
				}

				let text = ObjStr(&Parameters, "text").to_string();

				// Re-use the text-only message path (same semantics as
				// `$setStatusBarMessage`). The item lives under itemID
				// from the prior `$statusBar:set` registration.
				M!(provider
					.SetStatusBarMessage(item_id.to_string(), text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$setStatusBarMessage" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let message_id = Parameters
					.get(0)
					.and_then(Value::as_str)
					.filter(|s| !s.is_empty())
					.ok_or_else(|| {
						"$setStatusBarMessage: missing or empty message id"
							.to_string()
					})?;

				let text = StringAt(&Parameters, 1);

				M!(provider
					.SetStatusBarMessage(message_id.to_string(), text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$disposeStatusBarMessage" => {
			effect!(run_time, {
				let provider:Arc<dyn Trait> = run_time.Environment.Require();

				let message_id = Parameters
					.get(0)
					.and_then(Value::as_str)
					.filter(|s| !s.is_empty())
					.ok_or_else(|| {
						"$disposeStatusBarMessage: missing or empty message id"
							.to_string()
					})?;

				M!(provider
					.DisposeStatusBarMessage(message_id.to_string())
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}
