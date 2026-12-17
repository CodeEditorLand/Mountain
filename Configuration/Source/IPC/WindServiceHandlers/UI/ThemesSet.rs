//! # Mountain::IPC::WindServiceHandlers::UI::ThemesSet
//!
//! ## What this is
//!
//! Wire method `themes:set`: writes `workbench.colorTheme` (user target), emits
//! Sky `ThemeChange` with `{themeId}` and notifies Cocoon
//! `$acceptActiveColorTheme` with `{id, kind}` (1=Light, 2=Dark,
//! 3=HighContrast, 4=HighContrastLight) so Node extensions' theme listeners
//! fire.
//!
//! ## What it refuses
//!
//! - A missing theme id: `"themes:set requires themeId as first argument"`;
//!   update failures: `"themes:set failed: …"`; emit/notify failures ignored.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::{
		Configuration,
		Configuration::{
			DTO::{Overrides, Target},
			Provider::Trait as _,
		},
		IPC::SkyEvent,
	};
	use tauri::Emitter;

	let ThemeID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or("themes:set requires themeId as first argument".to_string())?
		.to_string();

	RunTime
		.Environment
		.UpdateConfigurationValue(
			"workbench.colorTheme".to_string(),
			json!(ThemeID),
			Target::Enum::User,
			Overrides::Struct::default(),
			None,
		)
		.await
		.map_err(|Error| format!("themes:set failed: {}", Error))?;

	let _ = RunTime.Environment.ApplicationHandle.emit(
		SkyEvent::Enum::ThemeChange.AsStr(),
		json!({ "themeId": ThemeID }),
	);

	// Dual-emit to Cocoon so `vscode.window.onDidChangeActiveColorTheme`
	// subscribers fire inside the Node extension host. Without this, the
	// `sky://theme/change` Tauri emit above only reaches the renderer;
	// Node-resident extensions (GitLens, Roo, rust-analyzer) that adapt
	// their UI based on theme.kind never see the change. Cocoon's
	// `Services/Handler/Notification/Handler.ts` maps
	// `$acceptActiveColorTheme` →
	// `Emitter.emit("window.didChangeActiveColorTheme", ...)` which
	// `Window/Namespace.ts:1041` subscribers attach to via
	// `MakeEventSubscriber`. Payload includes the workbench's theme kind
	// (1=Light, 2=Dark, 3=HighContrast, 4=HighContrastLight) when
	// discoverable from the theme id, otherwise just the id.
	let ThemeKind = if ThemeID.to_ascii_lowercase().contains("light") {
		if ThemeID.to_ascii_lowercase().contains("high") { 4i32 } else { 1i32 }
	} else if ThemeID.to_ascii_lowercase().contains("high") {
		3i32
	} else {
		2i32
	};

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$acceptActiveColorTheme".to_string(),
		json!({ "id": ThemeID, "kind": ThemeKind }),
	)
	.await;

	Ok(Value::Null)
}
