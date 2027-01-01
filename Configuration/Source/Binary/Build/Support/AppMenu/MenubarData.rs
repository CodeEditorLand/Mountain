//! # LibraryMountain::Binary::Build::Support::AppMenu::MenubarData: typed workbench menubar template
//!
//! ## Contract
//!
//! - Typed projection of upstream `IMenubarData`
//!   (`vs/platform/menubar/common/menubar.ts`): `Menus` maps a top-level menu
//!   id (`File`, `Edit`, `Selection`, `View`, `Go`, `Run`, `Terminal`,
//!   `Preferences`, `Help`) to one `MenubarMenu`; `Keybindings` maps a command
//!   id to one `MenubarKeybinding`.
//! - `MenubarItem` is the closed four-variant union upstream discriminates with
//!   `isMenubarMenuItemSubmenu` / `isMenubarMenuItemSeparator` /
//!   `isMenubarMenuItemRecentAction` / `isMenubarMenuItemAction`: action,
//!   submenu, separator, recent item. The recent item's `URI` is the upstream
//!   `UriComponents` JSON carried verbatim, so no field is dropped.
//! - `Parse::Fn(Value)` reads the wire JSON; `Accelerator::Fn` translates the
//!   upstream Electron menu accelerator label to Tauri's accelerator syntax;
//!   `Label::Menu` applies upstream `mnemonicMenuLabel` semantics and the
//!   non-native `[binding]` suffix.
//! - `Default` is the empty template: the state before the renderer's first
//!   `menubar:updateMenubar`.
//! - `Value::Fn(&MenubarData) -> Value` is the inverse of `Parse::Fn`: the
//!   template's wire JSON, used to persist the cached template in the global
//!   memento and to restore it on the next launch without changing a field.
//!
//! ## Limits
//!
//! - Upstream field names appear only at the JSON boundary
//!   (`userSettingsLabel`, `remoteAuthority`, `isNative`); the typed fields are
//!   PascalCase.
//! - `User_Settings_Label` is kept for lossless rows even though a Tauri menu
//!   event carries only the item id.

/// The whole menubar template one renderer sends per update.
#[derive(Clone, Debug, Default)]
pub struct MenubarData {
	/// Top-level menu id (`File`, `Edit`, ...) to its menu rows.
	pub Menus: BBTreeMap<String, MenubarMenu>,

	/// Command id to the keybinding row used for accelerators and labels.
	pub Keybindings: BBTreeMap<String, MenubarKeybinding>,
}

/// One menu's item rows, in render order.
#[derive(Clone, Debug, Default)]
pub struct MenubarMenu {
	/// The menu's items in order.
	pub Items: Vec<MenubarItem>,
}

/// One item of a menubar menu (upstream `MenubarMenuItem`).
#[derive(Clone, Debug)]
pub enum MenubarItem {
	/// A command action (`IMenubarMenuItemAction`).
	Action {
		/// The command id (`workbench.action...`).
		ID: String,

		/// The mnemonic label the workbench rendered.
		Label: String,

		/// Checkbox state; upstream treats a missing `checked` as false.
		Checked: bool,

		/// Whether the item is enabled; upstream treats a missing `enabled` as
		/// true.
		Enabled: bool,
	},

	/// A submenu (`IMenubarMenuItemSubmenu`).
	Submenu {
		/// The submenu id.
		ID: String,

		/// The mnemonic label the workbench rendered.
		Label: String,

		/// The nested menu rows.
		Submenu: MenubarMenu,
	},

	/// A separator (`vscode.menubar.separator`).
	Separator,

	/// An open-recent item (`IMenubarMenuRecentItemAction`).
	Recent {
		/// The recent action id (`openRecentFile`, `openRecentFolder`, ...).
		ID: String,

		/// The label the workbench rendered.
		Label: String,

		/// The upstream `UriComponents` JSON, carried verbatim.
		URI: Value,

		/// The optional remote authority of the recent entry.
		Remote_Authority: Option<String>,

		/// Whether the item is enabled; upstream treats a missing `enabled` as
		/// true.
		Enabled: bool,
	},
}

/// One keybinding row (upstream `IMenubarKeybinding`).
#[derive(Clone, Debug)]
pub struct MenubarKeybinding {
	/// Electron menu accelerator or display label.
	pub Label: String,

	/// The user-settings label the workbench carries alongside the label.
	pub User_Settings_Label: Option<String>,

	/// Whether the label is a native accelerator; upstream assumes true if
	/// missing.
	pub Is_Native: bool,
}

/// The separator sentinel id upstream uses for every separator row.
pub const Separator_ID: &str = "vscode.menubar.separator";

/// Parses the wire JSON menubar template.
pub mod Parse;

/// Translates a keybinding row to Tauri's native accelerator syntax.
pub mod Accelerator;

/// Formats a menu label: mnemonics and the non-native keybinding suffix.
pub mod Label;

/// Renders the typed template back to its wire JSON for the memento cache.
pub mod Value;

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
