//! # LibraryMountain::Environment::Interface::WindowProvider::QuickPick::QuickPickFromStored: rebuilds a quick-pick session DTO from its stored snapshot
//!
//! ## Contract
//!
//! - `Fn(<SessionID>, <Stored>) -> QuickPickSession::SessionQuickPickSession`:
//!   rebuilds the DTO from the stored snapshot, copying `id` (falling back to
//!   `<SessionID>`), `items`, `activeItems`, `selectedItems`, `value`, `title`,
//!   `placeHolder` (or `placeholder`), `canSelectMany` (or `canPickMany`),
//!   `validationMessage`, `severity`, plus the optional live-controller fields
//!   `valueSelection` and `busy`.
//! - `valueSelection` is copied only when it is a two-element array of
//!   non-negative integers representable as `u32`; any other shape yields
//!   `None` rather than an error or coercion (mechanism: `as_array` length
//!   check and `u32::try_from`).
//! - `busy` is copied only when it is a JSON boolean; any other shape yields
//!   `None` (mechanism: `Value::as_bool`).
//!
//! ## Limits
//!
//! - Missing or malformed optional fields fall back to `None`/defaults so a
//!   historic or partially populated snapshot still reconstructs a session.
//! - Does not clamp `valueSelection` to `value`: the controller owns the filter
//!   text and decides how an out-of-range selection is presented.

/// Rebuilds a quick-pick session DTO from its stored snapshot.
pub(crate) fn Fn(
	SessionID: u32,

	Stored: &Value,
) -> Window::DTO::Session::QuickPickSession::SessionQuickPickSession {
	Window::DTO::Session::QuickPickSession::SessionQuickPickSession {
		ID: Stored.get("id").and_then(Value::as_u64).unwrap_or(SessionID as u64)
			as u32,

		Items: Stored
			.get("items")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default(),

		ActiveItems: IdentifierList(Stored.get("activeItems")),

		SelectedItems: IdentifierList(Stored.get("selectedItems")),

		Value: Stored
			.get("value")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Title: Stored.get("title").and_then(Value::as_str).map(str::to_string),

		PlaceHolder: Stored
			.get("placeHolder")
			.or_else(|| Stored.get("placeholder"))
			.and_then(Value::as_str)
			.map(str::to_string),

		CanSelectMany: Stored
			.get("canSelectMany")
			.or_else(|| Stored.get("canPickMany"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		ValidationMessage: Stored
			.get("validationMessage")
			.and_then(Value::as_str)
			.map(str::to_string),

		Severity: Stored
			.get("severity")
			.and_then(Value::as_u64)
			.map(|Number| Number as u8),

		ValueSelection: Stored.get("valueSelection").and_then(|Pair| {
			let Pair = Pair.as_array()?;

			if Pair.len() != 2 {
				return None;
			}

			let Start = u32::try_from(Pair[0].as_u64()?).ok()?;

			Some((Start, u32::try_from(Pair[1].as_u64()?).ok()?))
		}),

		Busy: Stored.get("busy").and_then(Value::as_bool),
	}
}

/// Snapshot-copy tests for the live quick-pick session fields.
#[cfg(test)]
mod Tests {
	use super::Fn as QuickPickFromStored;

	/// The live-controller fields are copied from the stored snapshot along
	/// with the historic quick-pick fields.
	#[test]
	fn CopiesLiveControllerFieldsFromStored() {
		let Stored = serde_json::json!({
			"activeItems": ["one"],
			"busy": true,
			"canSelectMany": true,
			"id": 11,
			"items": [{"label": "One"}],
			"placeHolder": "Pick an item",
			"selectedItems": ["two"],
			"severity": 2,
			"title": "Choose",
			"validationMessage": "Required",
			"value": "o",
			"valueSelection": [2, 5]
		});

		let Session = QuickPickFromStored(7, &Stored);

		assert_eq!(Session.ID, 11);

		assert_eq!(Session.Items, vec![serde_json::json!({"label": "One"})]);

		assert_eq!(Session.ActiveItems, vec!["one".to_string()]);

		assert_eq!(Session.SelectedItems, vec!["two".to_string()]);

		assert_eq!(Session.Value, "o");

		assert_eq!(Session.Title.as_deref(), Some("Choose"));

		assert_eq!(Session.PlaceHolder.as_deref(), Some("Pick an item"));

		assert_eq!(Session.CanSelectMany, true);

		assert_eq!(Session.ValidationMessage.as_deref(), Some("Required"));

		assert_eq!(Session.Severity, Some(2));

		assert_eq!(Session.ValueSelection, Some((2, 5)));

		assert_eq!(Session.Busy, Some(true));
	}

	/// `busy: false`, a zero-length selection and the full `u32` bound are
	/// values rather than absences; the alternate stored key aliases still
	/// resolve.
	#[test]
	fn CopiesFalseBusyAndBoundarySelection() {
		let Stored = serde_json::json!({
			"busy": false,
			"canPickMany": true,
			"placeholder": "Pick",
			"valueSelection": [0, 4294967295u64]
		});

		let Session = QuickPickFromStored(4, &Stored);

		assert_eq!(Session.ID, 4);

		assert_eq!(Session.PlaceHolder.as_deref(), Some("Pick"));

		assert_eq!(Session.CanSelectMany, true);

		assert_eq!(Session.ValueSelection, Some((0, u32::MAX)));

		assert_eq!(Session.Busy, Some(false));
	}

	/// A historic snapshot without the new keys decodes with both fields
	/// `None`, and the historic defaults are preserved.
	#[test]
	fn AbsentLiveControllerFieldsStayNone() {
		let Stored = serde_json::json!({"value": "typed"});

		let Session = QuickPickFromStored(5, &Stored);

		assert_eq!(Session.ID, 5);

		assert_eq!(Session.Value, "typed");

		assert_eq!(Session.ValueSelection, None);

		assert_eq!(Session.Busy, None);
	}

	/// Wrong shapes, negative/fractional/out-of-range offsets and non-boolean
	/// busy flags yield `None` instead of being coerced or failing the copy.
	#[test]
	fn MalformedLiveControllerFieldsYieldNone() {
		for Bad in [
			serde_json::json!("2,5"),
			serde_json::json!([2]),
			serde_json::json!([2, 5, 7]),
			serde_json::json!([-1, 5]),
			serde_json::json!([2, 5.5]),
			serde_json::json!([2, 4294967296u64]),
			serde_json::json!(null),
		] {
			let Description = Bad.to_string();

			assert_eq!(
				QuickPickFromStored(
					1,
					&serde_json::json!({"valueSelection": Bad})
				)
				.ValueSelection,
				None,
				"expected None for valueSelection {Description}"
			);
		}

		for Bad in [
			serde_json::json!("yes"),
			serde_json::json!(1),
			serde_json::json!(null),
		] {
			let Description = Bad.to_string();

			assert_eq!(
				QuickPickFromStored(1, &serde_json::json!({"busy": Bad})).Busy,
				None,
				"expected None for busy {Description}"
			);
		}
	}
}

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::super::{
	super::super::MountainEnvironment::{
		MountainEnvironment,
		SubscriptionProvider,
	},
	IdentifierList::Fn as IdentifierList,
};
