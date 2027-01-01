//! # LibraryMountain::Binary::Build::Support::AppMenu::HandleEvent: menu click to workbench command
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <MenuEvent>)`: a Tauri menu event looks up the item's
//!   `MenuInvocationRow` in the menu state; an unknown id (a native role item
//!   or an item from a replaced menu) is ignored.
//! - A command invocation relays the command id with no arguments through the
//!   composed `Command::Relay::SkyCommandRelay` (`sky://command/execute`), the
//!   same relay every Mountain-initiated workbench command uses; a relay error
//!   is logged because a click has no reply channel.
//! - A `Native_Tabs_Role` command row (the macOS native window-tab rows) first
//!   logs its native window-tab role and then relays its workbench command.
//!   Tauri 2 exposes no native window-tab role API, so the row behaves like the
//!   upstream workbench fallback: the command relay that follows moves between,
//!   detaches or merges the workbench window tabs
//!   (`workbench.action.{showPreviousWindowTab,showNextWindowTab,
//!   moveWindowTabToNewWindow,mergeAllWindowTabs}`), and the native tab strip
//!   itself is outside this owner.
//! - A recent invocation relays `_workbench.open` with the stored URI
//!   components and upstream's active-group options `[-1, { preserveFocus:
//!   false }]` for `openRecentFile`, and `vscode.openFolder` with `{
//!   forceReuseWindow: true }` for `openRecentFolder` and
//!   `openRecentWorkspace`; any other recent id runs the recorded command id.
//! - `MUST NOT` implement any command itself: the stock workbench executes it.
//!   A variant without `Capability/CommandRelay` logs the click as unrelayed.
//!
//! ## Limits
//!
//! - Fire-and-forget: a menu click cannot await a command result.
//! - A Tauri menu event carries only the item id, so an accelerator-triggered
//!   click runs the command id (the row's `User_Settings_Label` is not
//!   replayed).
//! - A native window-tab role row (`selectPreviousTab`, `selectNextTab`,
//!   `moveTabToNewWindow`, `mergeAllWindows`) has no OS tab role call: it logs
//!   the role and relies on its workbench command.
//! - Opening a recent item in the only workbench window reuses that window;
//!   remote authorities are logged and the local URI is relayed, because this
//!   variant has no remote window host.

/// Handles one Tauri application-menu event.
pub fn Fn(ApplicationHandle: &AppHandle, Event: &MenuEvent) {
	let State = match super::State::Of(ApplicationHandle) {
		Some(State) => State,

		None => return,
	};

	let Invocation = match State.Invocation_Of(Event.id.as_ref()) {
		Some(Invocation) => Invocation,

		None => return,
	};

	match Invocation {
		MenuInvocationRow::Command {
			ID,

			Native_Tabs_Role,

			User_Settings_Label: _,
		} => {
			if let Some(Role) = Native_Tabs_Role {
				Apply_Native_Tabs_Role(ApplicationHandle, Role);
			}

			Relay_Command(ApplicationHandle, &ID, json!([]));
		},

		MenuInvocationRow::Recent { ID, URI, Remote_Authority } => {
			Relay_Recent(ApplicationHandle, &ID, URI, Remote_Authority);
		},
	}
}

/// Relays a recent item through the stock open command for its kind.
fn Relay_Recent(
	ApplicationHandle: &AppHandle,

	ID: &str,

	URI: Value,

	Remote_Authority: Option<String>,
) {
	if let Some(Authority) = Remote_Authority.as_deref() {
		if !Authority.is_empty() {
			dev_log!(
				"menubar",
				"warn: recent item `{}` names remoteAuthority `{}`; remote windows \
				 are unavailable in this variant, opening the local URI",
				ID,
				Authority
			);
		}
	}

	match ID {
		"openRecentFile" => {
			Relay_Command(
				ApplicationHandle,
				"_workbench.open",
				json!([URI, [-1, { "preserveFocus": false }]]),
			)
		},

		"openRecentFolder" | "openRecentWorkspace" => {
			Relay_Command(
				ApplicationHandle,
				"vscode.openFolder",
				json!([URI, { "forceReuseWindow": true }]),
			)
		},

		_ => Relay_Command(ApplicationHandle, ID, json!([])),
	}
}

/// Emits one `sky://command/execute` through the composed workbench relay.
#[Rail::when("Capability/CommandRelay")]
fn Relay_Command(ApplicationHandle: &AppHandle, ID: &str, Args: Value) {
	let Relay =
		crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
			ApplicationHandle.clone(),
		);

	if let Err(Error) =
		crate::Command::Relay::CommandRelay::RelayCommandRelay::Execute(
			&Relay, ID, Args,
		) {
		dev_log!(
			"menubar",
			"warn: menu command `{}` not relayed: {}",
			ID,
			Error
		);
	}
}

/// Logs a click in a variant that composes no workbench command relay.
#[Rail::unless("Capability/CommandRelay")]
fn Relay_Command(_ApplicationHandle: &AppHandle, ID: &str, _Args: Value) {
	dev_log!(
		"menubar",
		"warn: menu command `{}` not relayed: this variant composes no workbench command relay",
		ID
	);
}

/// Logs the native window-tab role of one native tab row; the row's workbench
/// command relayed right after applies the tab action.
fn Apply_Native_Tabs_Role(
	ApplicationHandle: &AppHandle,

	Role: Native_Tabs_Role,
) {
	dev_log!(
		"menubar",
		"[UI] [Menu] native window tab role `{}` delegated to its workbench command",
		Role.AsStr()
	);

	let _ = ApplicationHandle;
}

use serde_json::{Value, json};
use tauri::{AppHandle, menu::MenuEvent};

use super::State::Invocation::{MenuInvocationRow, Native_Tabs_Role};
use crate::dev_log;
