//! # LibraryMountain::Binary::Build::Support::AppMenu: native application menu owner
//!
//! ## Contract
//!
//! - `SetAppMenu::Fn(<App>)`: installs the native application menu owner once
//!   on a Tauri desktop route: manages the shared `State::MenuState`, registers
//!   the application menu-event handler and sets the startup menu (macOS:
//!   application submenu plus clipboard Edit submenu; Windows/Linux: no startup
//!   window menu, the stock DOM workbench menubar owns the titlebar).
//! - `MenubarData::Parse::Fn(<Value>)`: lossless typed projection of VS Code's
//!   `IMenubarData` (`vs/platform/menubar/common/menubar.ts`).
//!   `MenubarData::Value::Fn` is its inverse (the persisted wire JSON).
//! - `Build::Fn(<AppHandle>, <MenubarData>)`: builds the Tauri menu from the
//!   template with upstream's platform layout (macOS application menu, File,
//!   Edit, Selection, View, Go, Run, Terminal, Window, Help; Windows/Linux
//!   File, Edit, Selection, View, Go, Run, Terminal, Help), accelerators from
//!   the template keybindings, checkbox rows from `checked`, disabled rows from
//!   `enabled`, separators and nested submenus recursively.
//!   `Build::With_Options` adds the macOS `window.nativeTabs` Window submenu
//!   rows through `Build::Options::Native_Tabs` (false off macOS).
//! - `Update::Fn(<AppHandle>, <Arguments>)`: the `menubar:updateMenubar` wire
//!   handler: reads `(windowId, menuData)`, parses the template, records it and
//!   starts one debounced installer; refuses malformed input and a variant with
//!   no installed menu owner instead of acknowledging silently. An optional
//!   third `{ nativeTabs?: boolean }` argument records the macOS
//!   `window.nativeTabs` preference for the next build. `Record` persists the
//!   template JSON as the `lastKnownMenubarData` global memento value
//!   (`ApplicationState::State::ConfigurationState::Last_Known_Menubar_Data`).
//! - `Install::Fn` / `Install::Schedule`: installs the newest template on the
//!   Tauri main thread (`AppHandle::set_menu`) after the upstream 10 ms
//!   debounce, coalescing concurrent renderer updates.
//! - `HandleEvent::Fn(<AppHandle>, <MenuEvent>)`: a menu click runs the item's
//!   workbench command through `Command::Relay::SkyCommandRelay`
//!   (`sky://command/execute`), the same relay every Mountain-initiated
//!   workbench command uses; recent items run `_workbench.open` (files) or
//!   `vscode.openFolder` (folders and workspaces).
//! - `MUST NOT` add native browser items or a native Undo/Redo role: the
//!   startup Edit submenu carries the clipboard roles, and the workbench
//!   template's own edit entries relay the workbench commands so the stock
//!   editor keeps undo history.
//! - The menu owner is installed at app setup on every Tauri route; routes with
//!   no workbench window (headless/Node server) never send
//!   `menubar:updateMenubar` and web workbench variants keep the stock browser
//!   DOM menubar. An update call that arrives where no owner was installed is
//!   refused, not acknowledged silently.
//!
//! ## Limits
//!
//! - One application menu for the single main window: Land opens one workbench
//!   window, so `windowId` is validated and recorded but not used to target a
//!   window.
//! - A Tauri `MenuEvent` exposes only the item id, so an accelerator-triggered
//!   click always runs the command id (upstream may replay
//!   `userSettingsLabel`); the settings label stays in the typed row. A
//!   `Native_Tabs_Role` Window submenu row (macOS native tabs) logs its role
//!   and relays its workbench command; Tauri exposes no OS window-tab role
//!   call.
//! - The template is persisted in the `lastKnownMenubarData` global memento
//!   value when the managed `ApplicationState` exists
//!   (`SetAppMenu::Cache_Load`/ `Cache_Store`); routes without it keep the
//!   in-memory state and the stock renderer sends the template on boot.
//! - Update-menu state rows are not synthesized host-side; the template's
//!   update commands drive them.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Builds the Tauri application menu from the typed workbench template.
pub mod Build;

/// Menu click to workbench command through the shared command relay.
pub mod HandleEvent;

/// Debounced main-thread installation of the built menu.
pub mod Install;

/// Typed workbench menubar template rows, parsing and label/accelerator
/// helpers.
pub mod MenubarData;

/// Startup native menu install and menu-event handler registration.
pub mod SetAppMenu;

/// The one native menu state owner: template, invocation table and installer
/// flag.
pub mod State;

/// The `menubar:updateMenubar` wire handler.
pub mod Update;
