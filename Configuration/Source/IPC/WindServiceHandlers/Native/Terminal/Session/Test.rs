//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::Test: replay and layout helper tests


use serde_json::json;

use super::{
	ExpandTerminalLayout::Fn as ExpandTerminalLayout,
	TerminalProcessDetails::Fn as TerminalProcessDetails,
	TerminalReplayEvent::Fn as TerminalReplayEvent,
};

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO;

fn Terminal(Identifier:u64) -> TerminalStateDTO {

	let mut Terminal = TerminalStateDTO::Create(
		Identifier,

		"terminal".to_string(),

		&json!({
			"cols": 132,
			"cwd": "C:\\work",
			"rows": 40,
			"shellPath": "powershell.exe",
		}),

		"powershell.exe".to_string(),
	)
	.expect("terminal state");

	Terminal.OSProcessIdentifier = Some(4242);

	Terminal.Title = "pwsh".to_string();

	Terminal.ShellIntegrationNonce = "nonce".to_string();

	Terminal
}

#[test]
fn ReplayEventPreservesOrderedOutputAndDimensions() {

	let Terminal = Terminal(3);

	let Event = TerminalReplayEvent(
		&Terminal,

		b"PTY_REPLAY_SEQ:0\r\nPTY_REPLAY_SEQ:1\r\n",
	);

	let Events = Event["events"].as_array().expect("events");

	assert_eq!(Events.len(), 1);

	assert_eq!(Events[0]["cols"], 132);

	assert_eq!(Events[0]["rows"], 40);

	assert_eq!(
		Events[0]["data"].as_str().expect("data"),

		"PTY_REPLAY_SEQ:0\r\nPTY_REPLAY_SEQ:1\r\n"
	);

	assert_eq!(
		Event["commands"]["commands"].as_array().expect("commands").len(),

		0
	);
}

#[test]
fn ProcessDetailsCarriesLiveIdentityAndTrustNonce() {

	let Terminal = Terminal(3);

	let Details =
		TerminalProcessDetails(&Terminal, true, "workspace", "folder");

	assert_eq!(Details["id"], 3);

	assert_eq!(Details["pid"], 4242);

	assert_eq!(Details["title"], "pwsh");

	assert_eq!(Details["titleSource"], 2);

	assert_eq!(Details["isOrphan"], true);

	assert_eq!(Details["shellIntegrationNonce"], "nonce");

	assert_eq!(Details["workspaceId"], "workspace");

	assert_eq!(Details["workspaceName"], "folder");
}

#[test]
fn ExpandLayoutMapsRevivedIDsAndDropsMissingTerminals() {

	let mut Revived = Terminal(9);

	Revived.RestoredFromID = 7;

	let Terminals = BBTreeMap::from([(9, Revived)]);

	let Layout = json!({
		"background": [7],
		"tabs": [{
			"activePersistentProcessId": 7,
			"isActive": true,
			"terminals": [
				{ "relativeSize": 1.0, "terminal": 7 },
				{ "relativeSize": 0.5, "terminal": 99 }
			]
		}],
	});

	let Expanded =
		ExpandTerminalLayout(&Layout, &Terminals, "workspace", "folder");

	let Tabs = Expanded["tabs"].as_array().expect("tabs");

	assert_eq!(Tabs.len(), 1);

	assert_eq!(Tabs[0]["activePersistentProcessId"], 9);

	let Instances = Tabs[0]["terminals"].as_array().expect("instances");

	assert_eq!(Instances.len(), 1);

	assert_eq!(Instances[0]["relativeSize"], 1.0);

	assert_eq!(Instances[0]["terminal"]["id"], 9);

	assert_eq!(Instances[0]["terminal"]["isOrphan"], true);

	let Background = Expanded["background"].as_array().expect("background");

	assert_eq!(Background.len(), 1);

	assert_eq!(Background[0]["id"], 9);
}

#[test]
fn ExpandLayoutDropsEmptyTabsAndExpandsLiveIDs() {

	let Terminals = BBTreeMap::from([(4, Terminal(4))]);

	let Layout = json!({
		"background": null,
		"tabs": [
			{ "isActive": false, "terminals": [{ "relativeSize": 1.0, "terminal": 404 }] },
			{ "isActive": true, "terminals": [{ "relativeSize": 1.0, "terminal": 4 }] }
		],
	});

	let Expanded =
		ExpandTerminalLayout(&Layout, &Terminals, "workspace", "folder");

	let Tabs = Expanded["tabs"].as_array().expect("tabs");

	assert_eq!(Tabs.len(), 1);

	assert_eq!(Tabs[0]["isActive"], true);

	assert_eq!(Tabs[0]["terminals"][0]["terminal"]["id"], 4);

	assert_eq!(Expanded["background"].as_array().expect("background").len(), 0);
}

fn ReplaySequences(Data:&str) -> Vec<u32> {

	Data.split("\r\n")
		.filter_map(|Line| {
			Line.trim()
				.strip_prefix("PTY_REPLAY_SEQ:")
				.and_then(|Number| Number.parse::<u32>().ok())
		})
		.collect()
}

#[test]
fn ReplayEventRestoresPlainCompletedOutputExactlyOnce() {

	let Terminal = Terminal(5);

	let Original:String = (0..=100)
		.map(|Sequence| format!("PTY_REPLAY_SEQ:{Sequence}\r\n"))
		.collect();

	let Event = TerminalReplayEvent(&Terminal, Original.as_bytes());

	let Data = Event["events"][0]["data"].as_str().expect("data");

	assert_eq!(ReplaySequences(Data), (0..=100).collect::<Vec<u32>>());
}

#[test]
fn ReplayEventStripsCapturedConPTYRepaintBeforeRestoring() {

	let Terminal = Terminal(5);

	let Original:String = (0..=99)
		.map(|Sequence| format!("PTY_REPLAY_SEQ:{Sequence}\r\n"))
		.collect();

	// Captured ConPTY screen repaint: hides cursor, homes, redraws the
	// visible tail 69..99 with erase-line, then shows cursor at row 32.
	let mut Repaint = String::from("\x1b[?25l\x1b[H");

	for Sequence in 69..=99 {
		let _ = write!(Repaint, "PTY_REPLAY_SEQ:{Sequence}\x1b[K\r\n");
	}

	Repaint.push_str("\x1b[K\x1b[32;1H\x1b[?25h");

	let Contaminated = format!("{Original}{Repaint}");

	let Event = TerminalReplayEvent(&Terminal, Contaminated.as_bytes());

	let Data = Event["events"][0]["data"].as_str().expect("data");

	assert_eq!(ReplaySequences(Data), (0..=99).collect::<Vec<u32>>());
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
