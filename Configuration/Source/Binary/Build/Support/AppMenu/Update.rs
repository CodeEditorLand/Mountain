//! # LibraryMountain::Binary::Build::Support::AppMenu::Update: menubar:updateMenubar handler
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Arguments>) -> Result<(), String>`: handles the
//!   `menubar:updateMenubar(windowId, menuData)` wire the stock
//!   `NativeMenubarControl` sends through `IMenubarService`
//!   (`vs/workbench/electron-browser/parts/titlebar/menubarControl.ts:72-84`)
//!   and the `menubar` main-process channel route.
//! - Arguments must be exactly `(windowId: number, menuData: object)`; the
//!   template is parsed by `MenubarData::Parse::Fn` and the window id recorded.
//! - A third argument `{ nativeTabs?: boolean }` (optional) carries the
//!   upstream macOS `window.nativeTabs` preference; the state records it
//!   through `MenuState::Set_Native_Tabs` before `Record`, so the Window
//!   submenu draws the native tab rows on the following rebuild. Off macOS the
//!   flag stays false (upstream `currentEnableNativeTabs`).
//! - `Record` persists the template JSON through the installed `State::Cache`
//!   hook (the `lastKnownMenubarData` global memento value), so the next launch
//!   restores the rendered menu before the renderer sends its first update. The
//!   hook is installed by `SetAppMenu::Fn` over the managed `ApplicationState`;
//!   routes without that state keep the template in memory.
//! - Update-menu state rows (`Check for Updates`, `Restart to Update`, ...) are
//!   not synthesized host-side: the stock workbench's update menu contribution
//!   renders them in the template it sends (its `workbench.action.*` update
//!   commands are present in the template rows), so a click relays the
//!   workbench update command; the host does not rebuild the menu from its own
//!   update service state (the upstream `getUpdateMenuItems` is Electron-main
//!   only).
//! - Refuses malformed arguments or templates with `Err(String)`; refuses a
//!   call on an app handle where `SetAppMenu::Fn` never installed the native
//!   menu owner (no Tauri app setup ran) instead of acknowledging it silently.
//! - The first update starts one debounced installer (`Install::Schedule`);
//!   later updates only replace the stored template, so the renderer's
//!   high-frequency calls never rebuild the OS menu more than once per debounce
//!   window, and the newest template wins.
//!
//! ## Limits
//!
//! - `windowId` is validated and recorded but Land opens one workbench window,
//!   so there is no per-window auxiliary menubar to target.
//! - No contribution lookup is redone here: the stock workbench already
//!   resolved every label, enabled and checked state from the upstream menu
//!   contributions.

/// Handles one `menubar:updateMenubar` call.
///
/// # Errors
///
/// Returns a message for wrong arguments, a malformed template or a variant
/// without the native menu owner.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	Arguments: &[Value],
) -> Result<(), String> {
	let (Window_Value, Payload, Options) = match Arguments {
		[Window_Value, Payload] => (Window_Value, Payload, None),

		[Window_Value, Payload, Options] => {
			(Window_Value, Payload, Some(Options))
		},

		_ => {
			return Err(format!(
				"menubar:updateMenubar expects (windowId, menuData[, options]), got {} argument(s)",
				Arguments.len()
			));
		},
	};

	let Window_ID = Window_Value.as_i64().ok_or_else(|| {
		String::from("menubar:updateMenubar: windowId must be a number")
	})?;

	let Data = super::MenubarData::Parse::Fn(Payload)?;

	let Native_Tabs = match Options {
		None => None,

		Some(Options) => {
			let Object = Options.as_object().ok_or_else(|| {
				String::from("menubar:updateMenubar: options must be an object")
			})?;

			match Object.get("nativeTabs") {
				None | Some(Value::Null) => None,

				Some(Value::Bool(Flag)) => Some(*Flag),

				Some(_) => {
					return Err(String::from(
						"menubar:updateMenubar: `nativeTabs` must be a boolean",
					));
				},
			}
		},
	};

	let State = super::State::Of(ApplicationHandle).ok_or_else(|| {
		String::from(
			"menubar:updateMenubar: native application menu is unavailable in this \
			 variant (no Tauri window/menu owner installed)",
		)
	})?;

	if let Some(Native_Tabs) = Native_Tabs {
		State.Set_Native_Tabs(Native_Tabs);
	}

	if State.Record(Window_ID, Data) {
		super::Install::Schedule(ApplicationHandle.clone(), State);
	}

	Ok(())
}

use serde_json::Value;
use tauri::AppHandle;
