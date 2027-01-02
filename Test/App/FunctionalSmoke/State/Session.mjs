/**
 * # Mountain/Test/App/FunctionalSmoke/State/Session.mjs: Shared mutable suite state (tracked URIs, terminals, temp files, gates and run metadata).
 *
 * @module Test/App/FunctionalSmoke/State/Session
 */

export default {
	alertTitle: null,
	createdTerminalIDs: new Set(),
	createdTerminalPIDs: new Set(),
	dialogScript: null,
	gates: null,
	initialSidebar: null,
	panelVisibleBefore: null,
	readyState: null,
	replPID: null,
	scratchDir: null,
	scratchLabel: null,
	settingsOpened: false,
	tempFiles: new Set(),
	trackedURIs: new Map(), // uri -> basename
};
