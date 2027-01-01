//! # LibraryMountain::Binary::Build::Support::AppMenu::Update: menubar:updateMenubar handler
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Arguments>) -> Result<(), String>`: handles the
//!   `menubar:updateMenubar(windowId, menuData)` wire the stock
//!   `NativeMenubarControl` sends through `IMenubarService`
//!   (`vs/workbench/electron-browser/parts/titlebar/menubarControl.ts:72-84`) and
//!   the `menubar` main-process channel route.
//! - Arguments must be exactly `(windowId: number, menuData: object)`; the
//!   template is parsed by `MenubarData::Parse::Fn` and the window id recorded.
//! - Refuses malformed arguments or templates with `Err(String)`; refuses a call
//!   on an app handle where `SetAppMenu::Fn` never installed the native menu owner
//!   (no Tauri app setup ran) instead of acknowledging it silently.
//! - The first update starts one debounced installer (`Install::Schedule`); later
//!   updates only replace the stored template, so the renderer's high-frequency
//!   calls never rebuild the OS menu more than once per debounce window, and the
//!   newest template wins.
//!
//! ## Limits
//!
//! - `windowId` is validated and recorded but Land opens one workbench window, so
//!   there is no per-window auxiliary menubar to target.
//! - No contribution lookup is redone here: the stock workbench already resolved
//!   every label, enabled and checked state from the upstream menu contributions.

/// Handles one `menubar:updateMenubar` call.
///
/// # Errors
///
/// Returns a message for wrong arguments, a malformed template or a variant
/// without the native menu owner.
pub fn Fn(ApplicationHandle:&AppHandle, Arguments:&[Value]) -> Result<(), String> {
	let (Window_Value, Payload) = match Arguments {
		[Window_Value, Payload] => (Window_Value, Payload),

		_ => {
			return Err(format!(
				"menubar:updateMenubar expects (windowId, menuData), got {} argument(s)",
				Arguments.len()
			));
		},
	};

	let Window_ID = Window_Value.as_i64().ok_or_else(|| {
		String::from("menubar:updateMenubar: windowId must be a number")
	})?;

	let Data = super::MenubarData::Parse::Fn(Payload)?;

	let State = super::State::Of(ApplicationHandle).ok_or_else(|| {
		String::from(
			"menubar:updateMenubar: native application menu is unavailable in this \
			 variant (no Tauri window/menu owner installed)",
		)
	})?;

	if State.Record(Window_ID, Data) {
		super::Install::Schedule(ApplicationHandle.clone(), State);
	}

	Ok(())
}

use serde_json::Value;

use tauri::AppHandle;
