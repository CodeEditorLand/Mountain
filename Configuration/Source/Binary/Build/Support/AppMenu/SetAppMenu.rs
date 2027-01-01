//! # LibraryMountain::Binary::Build::Support::AppMenu::SetAppMenu: install the native application menu owner
//!
//! ## Contract
//!
//! - `Fn(<App>)`: installs the native application menu owner once on every
//!   Tauri route: manages the shared `MenuState` on the Tauri app handle,
//!   registers the application menu-event handler (`HandleEvent::Fn`) and sets
//!   the startup menu. On macOS
//!   the startup menu is the application submenu plus an Edit submenu with Cut,
//!   Copy, Paste, Separator and Select All (the clipboard roles); on Windows and
//!   Linux it removes any startup menu so the stock workbench DOM menubar owns
//!   the titlebar until the renderer sends its template through
//!   `menubar:updateMenubar`.
//! - `MUST NOT` include a native Undo or Redo role, or browser-like items (Print,
//!   Reload, Find, View Source, Inspect) in the startup Edit submenu: undo and
//!   redo entries come from the workbench template and their clicks relay the
//!   workbench commands, so Cmd+Z and Cmd+Shift+Z reach Monaco; the startup Edit
//!   submenu only carries the four clipboard roles.
//! - A startup install failure is non-fatal: it is logged and the operating
//!   system default menu stays in place; the first template update still
//!   replaces the menu through `Install::Fn`.
//! - `MUST` install the owner once and register the menu-event handler after
//!   managing the state; called from `AppLifecycle::Window::Fn` right after the
//!   main window is built.
//! - The macOS startup menu uses upstream `IMenubarNativeMenuItem` labels
//!   (`Hide Land`, `Hide Others`, `Show All`, `Quit Land`) through the Tauri
//!   `hide_with_text`/`hide_others_with_text`/`show_all_with_text`/
//!   `quit_with_text` builders; `about(None)` and `services()` keep Tauri's
//!   default macOS labels.
//! - `SetAppMenu::Fn` installs the `Cache::Global_Memento` hooks over the
//!   managed `ApplicationState` (`GetGlobalMementoValue`/`SetGlobalMementoValue`
//!   under the `ConfigurationState::Last_Known_Menubar_Data::Key`
//!   `lastKnownMenubarData`), restores a stored template
//!   (`MenubarData::Parse::Labeled`) and schedules one
//!   debounced install so the cached menu shows before the renderer's first
//!   `menubar:updateMenubar`; a missing state or malformed stored value is
//!   logged and the refresh falls back to the startup menu.
//!
//! ## Limits
//!
//! - The startup menu is a placeholder until the stock renderer sends its first
//!   `menubar:updateMenubar`; it does not resolve menu contributions itself.
//! - Windows/Linux only show a native menu when the stock workbench's
//!   `window.menuStyle`/titlebar configuration selects the native menu and it
//!   sends the template; otherwise the stock DOM menubar stays visible.
//! - The cached template (`lastKnownMenubarData`) is restored after the state is
//!   managed and schedules one debounced install, so the restored menu replaces
//!   the startup placeholder as soon as the timer fires; the renderer's first
//!   `menubar:updateMenubar` then supersedes it.

/// Installs the native application menu owner and the startup menu.
pub fn Fn(App:&tauri::App) {

	let ApplicationHandle = App.handle().clone();

	Install_Owner(App, &ApplicationHandle);

	#[cfg(target_os = "macos")]
	{
		match (|| -> Result<(), Box<dyn std::error::Error>> {
			// The macOS Edit submenu carries only the clipboard roles. Undo and
			// redo entries come from the workbench template and relay the
			// workbench commands, so the stock editor keeps its history.
			let EditSubmenu = SubmenuBuilder::new(App, "Edit")
				.cut()
				.copy()
				.paste()
				.separator()
				.select_all()
				.build()?;

			let ApplicationSubmenu = SubmenuBuilder::new(App, "Land")
				.about(None)
				.separator()
				.services()
				.separator()
				.hide_with_text(Some("Hide Land"))
				.hide_others_with_text(Some("Hide Others"))
				.show_all_with_text(Some("Show All"))
				.separator()
				.quit_with_text(Some("Quit Land"))
				.build()?;

			let Menu = MenuBuilder::new(App)
				.item(&ApplicationSubmenu)
				.item(&EditSubmenu)
				.build()?;

			ApplicationHandle.set_menu(Menu)?;

			dev_log!(
				"lifecycle",

				"[UI] [Menu] macOS startup application menu set (application \
				 submenu and clipboard Edit submenu; the workbench template \
				 replaces it on menubar:updateMenubar)."
			);

			Ok(())
		})() {
			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [UI] [Menu] Failed to set the macOS startup \
					 application menu ({}); the default menu stays until the \
					 workbench template arrives.",
					Error
				);
			},

			Ok(_) => {},
		}
	}

	#[cfg(not(target_os = "macos"))]
	{
		match ApplicationHandle.remove_menu() {
			Ok(_) => {
				dev_log!(
					"lifecycle",

					"[UI] [Menu] No startup native window menu on this \
					 platform; the stock workbench menubar owns the titlebar \
					 until menubar:updateMenubar sends the template."
				);
			},

			Err(Error) => {
				dev_log!(
					"lifecycle",

					"warn: [UI] [Menu] Failed to remove the startup native \
					 menu ({}); the workbench template still replaces it.",
					Error
				);
			},
		}
	}
}

/// Manages the menu state and registers the menu-event handler once.
fn Install_Owner(App:&tauri::App, ApplicationHandle:&tauri::AppHandle) {

	if ApplicationHandle
		.try_state::<std::sync::Arc<MenuState>>()
		.is_some()

	{
		return;
	}

	let State = std::sync::Arc::new(MenuState::New());

	Install_Cache(ApplicationHandle, &State);

	App.manage(State);

	ApplicationHandle.on_menu_event(|Handle, Event| {
		HandleEvent::Fn(Handle, &Event);
	});

	Restore_Cache(ApplicationHandle);
}

/// Installs the `lastKnownMenubarData` global memento persistence hooks when
/// the application state is managed; without it the cache stays in memory.
fn Install_Cache(
	ApplicationHandle:&tauri::AppHandle,

	State:&std::sync::Arc<MenuState>,
) {

	let Some(ApplicationState) = ApplicationHandle
		.try_state::<std::sync::Arc<ApplicationState>>()
		.map(|Managed| Managed.inner().clone())

	else {
		return;
	};

	State.Set_ApplicationState(Some(ApplicationState));
}

/// Reads the cached native menubar template JSON from the global memento.
pub fn Cache_Load(ApplicationState:&ApplicationState) -> Option<Value> {

	Menubar_Cache::Value(&ApplicationState.Configuration)
}

/// Writes the native menubar template JSON into the global memento.
#[cfg(not(feature = "ReactorMementos"))]
pub fn Cache_Store(ApplicationState:&ApplicationState, Stored:Value) {

	Menubar_Cache::Store(&ApplicationState.Configuration, Stored);
}

/// Writes the native menubar template JSON through the global memento reactor.
///
/// The synchronous menu-update path cannot await the actor: under
/// `ReactorMementos` the cache write is skipped and the renderer's next update
/// retries; the restored value then comes from the last synchronous write.
#[cfg(feature = "ReactorMementos")]
pub fn Cache_Store(_ApplicationState:&ApplicationState, _Stored:Value) {

	dev_log!(
		"menubar",

		"cache store skipped: global memento reactor requires an async writer"
	);
}

/// Restores a stored template and schedules one debounced install.
fn Restore_Cache(ApplicationHandle:&tauri::AppHandle) {

	let Some(State) = super::State::Of(ApplicationHandle) else {
		return;
	};

	let Some(Stored) = State.Load_Cached() else {
		return;
	};

	match super::MenubarData::Parse::Labeled(
		"menubar:restore: lastKnownMenubarData",

		&Stored,
	) {
		Ok(Data) => {
			if State.Restore(Data, false) {
				dev_log!(
					"lifecycle",

					"[UI] [Menu] restored the cached menubar template from the \
					 global memento"
				);

				super::Install::Schedule(ApplicationHandle.clone(), State);
			}
		},

		Err(Why) => {
			dev_log!(
				"lifecycle",

				"warn: [UI] [Menu] cached menubar template ignored: {}",

				Why
			);
		},
	}
}

#[cfg(target_os = "macos")]
use tauri::menu::{MenuBuilder, SubmenuBuilder};

use serde_json::Value;

use tauri::Manager;

use super::{HandleEvent, State::MenuState};

use crate::dev_log;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;

use crate::ApplicationState::State::ConfigurationState::Last_Known_Menubar_Data as Menubar_Cache;
