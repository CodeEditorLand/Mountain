//! # LibraryMountain::Binary::Build::Support::AppMenu::HandleEvent: menu click to workbench command
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <MenuEvent>)`: a Tauri menu event looks up the item's
//!   `MenuInvocationRow` in the menu state; an unknown id (a native role item or
//!   an item from a replaced menu) is ignored.
//! - A command invocation relays the command id with no arguments through the
//!   composed `Command::Relay::SkyCommandRelay` (`sky://command/execute`), the
//!   same relay every Mountain-initiated workbench command uses; a relay error is
//!   logged because a click has no reply channel.
//! - A recent invocation relays `_workbench.open` with the stored URI components
//!   and upstream's active-group options `[-1, { preserveFocus: false }]` for
//!   `openRecentFile`, and `vscode.openFolder` with `{ forceReuseWindow: true }`
//!   for `openRecentFolder` and `openRecentWorkspace`; any other recent id runs
//!   the recorded command id.
//! - `MUST NOT` implement any command itself: the stock workbench executes it.
//!   A variant without `Capability/CommandRelay` logs the click as unrelayed.
//!
//! ## Limits
//!
//! - Fire-and-forget: a menu click cannot await a command result.
//! - A Tauri menu event carries only the item id, so an accelerator-triggered
//!   click runs the command id (the row's `User_Settings_Label` is not replayed).
//! - Opening a recent item in the only workbench window reuses that window;
//!   remote authorities are logged and the local URI is relayed, because this
//!   variant has no remote window host.

/// Handles one Tauri application-menu event.
pub fn Fn(ApplicationHandle:&AppHandle, Event:&MenuEvent) {
	let State = match super::State::Of(ApplicationHandle) {
		Some(State) => State,

		None => return,
	};

	let Invocation = match State.Invocation_Of(Event.id.as_ref()) {
		Some(Invocation) => Invocation,

		None => return,
	};

	match Invocation {
		MenuInvocationRow::Command { ID, User_Settings_Label: _ } => {
			Relay_Command(ApplicationHandle, &ID, json!([]));
		},

		MenuInvocationRow::Recent { ID, URI, Remote_Authority } => {
			Relay_Recent(ApplicationHandle, &ID, URI, Remote_Authority);
		},
	}
}

/// Relays a recent item through the stock open command for its kind.
fn Relay_Recent(
	ApplicationHandle:&AppHandle,

	ID:&str,

	URI:Value,

	Remote_Authority:Option<String>,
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
		"openRecentFile" => Relay_Command(
			ApplicationHandle,
			"_workbench.open",
			json!([URI, [-1, { "preserveFocus": false }]]),
		),

		"openRecentFolder" | "openRecentWorkspace" => Relay_Command(
			ApplicationHandle,
			"vscode.openFolder",
			json!([URI, { "forceReuseWindow": true }]),
		),

		_ => Relay_Command(ApplicationHandle, ID, json!([])),
	}
}

/// Emits one `sky://command/execute` through the composed workbench relay.
#[Rail::when("Capability/CommandRelay")]
fn Relay_Command(ApplicationHandle:&AppHandle, ID:&str, Args:Value) {
	let Relay = crate::Command::Relay::SkyCommandRelay::RelaySkyCommandRelay::New(
		ApplicationHandle.clone(),
	);

	if let Err(Error) =
		crate::Command::Relay::CommandRelay::RelayCommandRelay::Execute(&Relay, ID, Args)
	{
		dev_log!("menubar", "warn: menu command `{}` not relayed: {}", ID, Error);
	}
}

/// Logs a click in a variant that composes no workbench command relay.
#[Rail::unless("Capability/CommandRelay")]
fn Relay_Command(_ApplicationHandle:&AppHandle, ID:&str, _Args:Value) {
	dev_log!(
		"menubar",
		"warn: menu command `{}` not relayed: this variant composes no workbench command relay",
		ID
	);
}

use serde_json::{Value, json};

use tauri::{AppHandle, menu::MenuEvent};

use super::State::Invocation::MenuInvocationRow;
use crate::dev_log;
