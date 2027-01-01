//! # LibraryMountain::Binary::Build::Support::AppMenu::State::Invocation: one menu item's invocation row
//!
//! ## Contract
//!
//! - `MenuInvocationRow::Command { ID, User_Settings_Label }`: run the
//!   workbench command `ID`; the row keeps the template's keybinding settings
//!   label unchanged even though a Tauri menu event carries only the item id.
//! - `MenuInvocationRow::Command { ID, Native_Tabs_Role, User_Settings_Label
//!   }`: `Native_Tabs_Role` is the upstream native window-tab role of a Window
//!   submenu row (`selectPreviousTab`, `selectNextTab`, `moveTabToNewWindow`,
//!   `mergeAllWindows`), or `None` for every other command row. The click
//!   handler logs the role and runs the row's workbench command
//!   (`Native_Tabs_Role` gives the role name); Tauri exposes no OS window-tab
//!   role call.
//! - `MenuInvocationRow::Recent { ID, URI, Remote_Authority }`: open the recent
//!   entry's `URI`; the click handler maps `openRecentFile` to
//!   `_workbench.open` and `openRecentFolder`/`openRecentWorkspace` to
//!   `vscode.openFolder`, and runs the command `ID` itself for any other recent
//!   id.
//! - `MUST` carry the URI JSON verbatim so the stock workbench revives every
//!   URI component.
//!
//! ## Limits
//!
//! - Keyed by the built Tauri item id (`menubar:<sequence>:<command-id>`): a
//!   rebuilt menu replaces the whole table, so an event for a replaced item
//!   finds no row.

/// One native menu item's recorded invocation.
#[derive(Clone, Debug)]
pub enum MenuInvocationRow {
	/// Run a workbench command with no arguments.
	Command {
		/// The workbench command id.
		ID: String,

		/// Upstream native window-tab role of this row, when it has one.
		Native_Tabs_Role: Option<Native_Tabs_Role>,

		/// The template keybinding's user settings label, carried unchanged.
		User_Settings_Label: Option<String>,
	},

	/// Open a recent item's URI.
	Recent {
		/// The recent action id (`openRecentFile`, ...).
		ID: String,

		/// The upstream `UriComponents` JSON, carried verbatim.
		URI: Value,

		/// The optional remote authority of the recent entry.
		Remote_Authority: Option<String>,
	},
}

/// Upstream native window-tab role of one Window submenu row
/// (`vs/platform/menubar/electron-main/menubar.ts` `createRoleMenuItem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Native_Tabs_Role {
	/// `selectPreviousTab`: show the previous native tab.
	Select_Previous_Tab,

	/// `selectNextTab`: show the next native tab.
	Select_Next_Tab,

	/// `moveTabToNewWindow`: move the current tab into a new window.
	Move_Tab_To_New_Window,

	/// `mergeAllWindows`: merge all windows into tabs of one window.
	Merge_All_Windows,
}

impl Native_Tabs_Role {
	/// The upstream role name used in logs and diagnostics.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Native_Tabs_Role::Select_Previous_Tab => "selectPreviousTab",

			Native_Tabs_Role::Select_Next_Tab => "selectNextTab",

			Native_Tabs_Role::Move_Tab_To_New_Window => "moveTabToNewWindow",

			Native_Tabs_Role::Merge_All_Windows => "mergeAllWindows",
		}
	}
}

use serde_json::Value;
