//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::Themes: theme command dispatch
//!
//! ## Contract
//!
//! - `route(<ApplicationHandle>, <RunTime>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: dispatches `themes:getActive`,
//!   `themes:list`, `themes:set` and `themes:getColorTheme` (alias of
//!   `getActive`) to the `UI` theme handlers.
//! - `MUST` return `None` for an unhandled command (mechanism: `Fallback: None`
//!   in `Compositional::Lookup!`).
//!
//! ## Limits
//!
//! - Does not validate payloads; `ThemesSet` owns argument handling.
//! - `route` returns `Option`, so an unknown command is not an error here.

/// Routes theme commands. Returns Some(result) for handled commands,
/// None otherwise.
pub(crate) async fn route(
	_ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			Store::Foundation::Vocabulary::IPC::Themes::Get_Active::Const => {
				dev_log!("themes", "{}", command);

				Some(ThemesGetActive(RunTime.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Themes::List::Const => {
				dev_log!("themes", "{}", command);

				Some(ThemesList(RunTime.clone()).await)
			},

			Store::Foundation::Vocabulary::IPC::Themes::Set::Const => {
				dev_log!("themes", "{}", command);

				Some(ThemesSet(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Themes::Get_Color_Theme::Const => {
				dev_log!("themes", "themes:getColorTheme (→ getActive)");

				Some(ThemesGetActive(RunTime.clone()).await)
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Editor::UI::Themes::{
		ThemesGetActive::Fn as ThemesGetActive,
		ThemesList::Fn as ThemesList,
		ThemesSet::Fn as ThemesSet,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
