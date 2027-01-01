//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Themes::ThemesSet: set the active color theme
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `themes:set`; writes `workbench.colorTheme` for the user target, emits Sky
//!   `ThemeChange` (`sky://theme/change`) with `{ themeID }`, notifies Cocoon
//!   `$acceptActiveColorTheme` with `{ id, kind }` and returns `null`.
//! - `MUST` map the theme id to kind `1` Light, `2` Dark, `3` HighContrast or
//!   `4` HighContrastLight (mechanism: substring checks on the lowercased id,
//!   defaulting to 2).
//! - Refuses a missing or non-string theme id by returning `"themes:set
//!   requires themeID as first argument"` (mechanism: `Option`/`ok_or`).
//! - Refuses an update failure by returning `"themes:set failed: <error>"`
//!   (mechanism: `M!`/`Context` and `Result`).
//!
//! ## Limits
//!
//! - Emit and Cocoon notification failures are ignored; the handler still
//!   returns `null`. The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`,
//!   which logs the outcome and counts a failed emit as a bounded gap under
//!   `ReactorBestEffort`. Under `ReactorBestEffort` the Cocoon notification is
//!   submitted to the bounded best-effort proactor through
//!   `Shared::Utilities::ReactorNotify::Notify` (non-accepted outcomes logged
//!   with their bounded detail and kind); with the feature off the original
//!   awaited `SendNotification::Fn` call is preserved.
//! - The kind is inferred from the id's substrings, not from theme metadata; an
//!   id containing neither `light` nor `high` is reported as Dark (2).
//! - Does not verify that the Cocoon host consumes `$acceptActiveColorTheme`.

/// Persists the theme id, emits the theme-change event and notifies Cocoon.
///
/// # Errors
///
/// Returns `themes:set requires themeID as first argument` when argument 0 is
/// missing or not a string, and `themes:set failed: <error>` when the
/// configuration update fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let ThemeID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("themes:set requires themeID as first argument".to_string())?
		.to_string();

	M!(RunTime
		.Environment
		.UpdateConfigurationValue(
			"workbench.colorTheme".to_string(),

			json!(ThemeID),

			Target::Enum::User,

			Overrides::DTOOverrides::default(),

			None,
		)
		.await
		|> Context("themes:set failed"))?;

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&RunTime.Environment.ApplicationHandle,
		SkyEvent::Enum::ThemeChange.AsStr(),
		json!({ "themeID": ThemeID }),
	);

	// Dual-emit to Cocoon so `vscode.window.onDidChangeActiveColorTheme`
	// subscribers fire inside the Node extension host: the Tauri emit above
	// reaches only the renderer. The payload carries the inferred theme kind
	// (1=Light, 2=Dark, 3=HighContrast, 4=HighContrastLight).
	let ThemeKind = if ThemeID.to_ascii_lowercase().contains("light") {
		if ThemeID.to_ascii_lowercase().contains("high") { 4i32 } else { 1i32 }
	} else if ThemeID.to_ascii_lowercase().contains("high") {
		3i32
	} else {
		2i32
	};

	#[cfg(feature = "ReactorBestEffort")]
	crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
		"cocoon-main",
		"$acceptActiveColorTheme",
		json!({ "id": ThemeID, "kind": ThemeKind }),
	);

	#[cfg(not(feature = "ReactorBestEffort"))]
	let _ = Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$acceptActiveColorTheme".to_string(),
		json!({ "id": ThemeID, "kind": ThemeKind }),
	)
	.await;

	use Common::{
		Configuration,
		Configuration::{
			DTO::{Overrides, Target},
			Provider::ConfigurationProvider as _,
		},
		IPC::SkyEvent,
	};

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:ThemesSet",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
