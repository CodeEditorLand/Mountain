//! # Mountain::IPC::WindServiceHandlers::Themes
//!
//! ## What this is
//!
//! Theme command router: dispatches `themes:getActive`, `themes:list`,
//! `themes:set` and `themes:getColorTheme` (alias of getActive) via
//! `Connective::Lookup!`.
//!
//! ## What it refuses
//!
//! - Any other command: fallback `None`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::UI::{
		ThemesGetActive::Fn as ThemesGetActive,
		ThemesList::Fn as ThemesList,
		ThemesSet::Fn as ThemesSet,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Routes theme commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	_ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Connective::Lookup! {
		Match: command,

		Rows: {
			Store::Vocabulary::IPC::Themes_Get_Active => {
				dev_log!("themes", "{}", command);

				Some(ThemesGetActive(RunTime.clone()).await)
			},

			Store::Vocabulary::IPC::Themes_List => {
				dev_log!("themes", "{}", command);

				Some(ThemesList(RunTime.clone()).await)
			},

			Store::Vocabulary::IPC::Themes_Set => {
				dev_log!("themes", "{}", command);

				Some(ThemesSet(RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Themes_Get_Color_Theme => {
				dev_log!("themes", "themes:getColorTheme (→ getActive)");

				Some(ThemesGetActive(RunTime.clone()).await)
			},
		},

		Fallback: None,
	}
}
