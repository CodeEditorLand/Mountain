//! # LibraryMountain::Binary::Build::Support::AppMenu::State::Invocation: one menu item's invocation row
//!
//! ## Contract
//!
//! - `MenuInvocationRow::Command { ID, User_Settings_Label }`: run the workbench
//!   command `ID`; the row keeps the template's keybinding settings label
//!   unchanged even though a Tauri menu event carries only the item id.
//! - `MenuInvocationRow::Recent { ID, URI, Remote_Authority }`: open the recent
//!   entry's `URI`; the click handler maps `openRecentFile` to `_workbench.open`
//!   and `openRecentFolder`/`openRecentWorkspace` to `vscode.openFolder`, and runs
//!   the command `ID` itself for any other recent id.
//! - `MUST` carry the URI JSON verbatim so the stock workbench revives every
//!   URI component.
//!
//! ## Limits
//!
//! - Keyed by the built Tauri item id (`menubar:<sequence>:<command-id>`): a
//!   rebuilt menu replaces the whole table, so an event for a replaced item finds
//!   no row.

/// One native menu item's recorded invocation.
#[derive(Clone, Debug)]
pub enum MenuInvocationRow {
	/// Run a workbench command with no arguments.
	Command {
		/// The workbench command id.
		ID:String,

		/// The template keybinding's user settings label, carried unchanged.
		User_Settings_Label:Option<String>,
	},

	/// Open a recent item's URI.
	Recent {
		/// The recent action id (`openRecentFile`, ...).
		ID:String,

		/// The upstream `UriComponents` JSON, carried verbatim.
		URI:Value,

		/// The optional remote authority of the recent entry.
		Remote_Authority:Option<String>,
	},
}

use serde_json::Value;
