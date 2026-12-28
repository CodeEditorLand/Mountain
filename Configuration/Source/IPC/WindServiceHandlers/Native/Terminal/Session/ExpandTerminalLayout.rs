//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::ExpandTerminalLayout: expand persisted layout ids
//!
//! ## Contract
//!
//! - `Fn(<Layout>, <ActiveTerminals>, <WorkspaceID>, <WorkspaceName>) -> Value`:
//!   turns the stored `{ tabs, background }` layout of terminal ids into the
//!   `ITerminalsLayoutInfo` shape VS Code's `TerminalService` expects, with
//!   one full `IProcessDetails` per live terminal and `isOrphan: true`.
//! - Resolves a stored id through the active terminal's `Identifier` or its
//!   `RestoredFromID` (a revived terminal keeps the old layout id).
//! - Drops terminals that no longer exist and tabs left empty, matching
//!   upstream `PtyService.getTerminalLayoutInfo`.

/// Expands a stored terminal layout into process details for live terminals.
pub(crate) fn Fn(
	Layout:&Value,

	Terminals:&HashMap<u64, TerminalStateDTO>,

	WorkspaceID:&str,

	WorkspaceName:&str,
) -> Value {
	let mut ByLayoutID:HashMap<u64, &TerminalStateDTO> =
		HashMap::with_capacity(Terminals.len());

	for Terminal in Terminals.values() {
		ByLayoutID.insert(Terminal.Identifier, Terminal);

		if Terminal.RestoredFromID != 0 {
			ByLayoutID.insert(Terminal.RestoredFromID, Terminal);
		}
	}

	let Resolve = |Entry:&Value| -> Option<Value> {
		let ID = match Entry {
			Value::Number(Number) => Number.as_u64(),

			Value::Object(Object) => match Object.get("terminal") {
				Some(Value::Number(Number)) => Number.as_u64(),

				// Already-expanded layout: keep its process details as-is.
				Some(Value::Object(_)) => {
					return Object.get("terminal").cloned();
				},

				_ => None,
			},

			_ => None,
		}?;

		ByLayoutID.get(&ID).map(|Terminal| {
			TerminalProcessDetails(
				Terminal,
				true,
				WorkspaceID,
				WorkspaceName,
			)
		})
	};

	let mut ExpandedTabs:Vec<Value> = Vec::new();

	if let Some(Tabs) = Layout.get("tabs").and_then(Value::as_array) {
		for Tab in Tabs {
			let mut ExpandedTerminals:Vec<Value> = Vec::new();

			if let Some(Entries) =
				Tab.get("terminals").and_then(Value::as_array)
			{
				for Entry in Entries {
					let RelativeSize = Entry
						.get("relativeSize")
						.and_then(Value::as_f64)
						.unwrap_or(0.0);

					if let Some(Details) = Resolve(Entry) {
						ExpandedTerminals.push(json!({
							"relativeSize": RelativeSize,
							"terminal": Details,
						}));
					}
				}
			}

			if ExpandedTerminals.is_empty() {
				continue;
			}

			let ActivePersistentProcessID = Tab
				.get("activePersistentProcessId")
				.and_then(Value::as_u64)
				.and_then(|OldID| {
					ByLayoutID
						.get(&OldID)
						.map(|Terminal| Terminal.Identifier)
				});

			ExpandedTabs.push(json!({
				"isActive": Tab.get("isActive").and_then(Value::as_bool).unwrap_or(false),
				"activePersistentProcessId": ActivePersistentProcessID,
				"terminals": ExpandedTerminals,
			}));
		}
	}

	let mut ExpandedBackground:Vec<Value> = Vec::new();

	if let Some(Background) = Layout.get("background").and_then(Value::as_array)
	{
		for Entry in Background {
			if let Some(Details) = Resolve(Entry) {
				ExpandedBackground.push(Details);
			}
		}
	}

	json!({
		"tabs": ExpandedTabs,
		"background": ExpandedBackground,
	})
}

use std::collections::HashMap;

use serde_json::{Value, json};

use super::TerminalProcessDetails::Fn as TerminalProcessDetails;

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO;
