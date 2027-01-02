/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Keybinding/Labels.mjs: Scenario body for keybindings.labels: Windows keybinding labels resolve for core commands (Ctrl+P/F/S/Z etc.).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Keybinding/Labels
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	const r = await cdp.evalFn(
		(ids) => {
			const kb =
				globalThis.__CEL_SERVICES__ &&
				globalThis.__CEL_SERVICES__.Keybinding;
			const labels = {};
			const missing = [];
			for (const id of ids) {
				let v = null;
				try {
					v =
						kb && kb.lookupKeybinding
							? kb.lookupKeybinding(id)
							: null;
				} catch (e) {
					labels[id] = "ERR:" + e.message;
					continue;
				}
				if (!v) {
					labels[id] = null;
					missing.push(id);
					continue;
				}
				let label = null;
				try {
					label =
						typeof v.getLabel === "function"
							? v.getLabel()
							: String(v);
				} catch (e) {
					label = "ERR:" + e.message;
				}
				labels[id] = label;
			}
			let content = "";
			try {
				content = kb.getDefaultKeybindingsContent
					? kb.getDefaultKeybindingsContent()
					: "";
			} catch (e) {
				content = "";
			}
			const mentions = {};
			for (const id of [
				"workbench.action.showCommands",
				"workbench.action.quickOpen",
				"actions.find",
				"workbench.action.files.save",
				"workbench.action.openSettings",
				"undo",
			])
				mentions[id] = content.includes('"' + id + '"');
			return {
				defaultContentLength: content.length,
				labels,
				mentions,
				missing,
			};
		},
		[
			"workbench.action.showCommands",
			"workbench.action.quickOpen",
			"actions.find",
			"workbench.action.files.save",
			"workbench.action.openSettings",
			"workbench.action.togglePanel",
			"undo",
			"redo",
			"workbench.action.files.newUntitledFile",
			"workbench.action.terminal.toggleTerminal",
			"workbench.action.findInFiles",
		],
	);
	const expected = {
		"actions.find": /^Ctrl\+F$/,
		"redo": /^(Ctrl\+Y|Ctrl\+Shift\+Z)$/,
		"undo": /^Ctrl\+Z$/,
		"workbench.action.files.newUntitledFile": /^Ctrl\+N$/,
		"workbench.action.files.save": /^Ctrl\+S$/,
		"workbench.action.findInFiles": /^Ctrl\+Shift\+F$/,
		"workbench.action.openSettings": /^Ctrl\+,$/,
		"workbench.action.quickOpen": /^Ctrl\+P$/,
		"workbench.action.showCommands": /^(F1|Ctrl\+Shift\+P)$/,
		"workbench.action.terminal.toggleTerminal": /^Ctrl\+`$/,
		"workbench.action.togglePanel": /^Ctrl\+J$/,
	};
	const mismatched = Object.entries(expected)
		.filter(([id, re]) => !r.labels[id] || !re.test(r.labels[id]))
		.map(([id]) => ({
			actual: r.labels[id],
			expected: String(expected[id]),
			id,
		}));
	const macLabels = Object.entries(r.labels).filter(
		([, v]) => v && /[⌘⌥⇧⌃]|Cmd|Command|Option/.test(v),
	);
	return {
		dependsOn: [
			"platform keybinding contributions (Windows default keybindings) loaded into KeybindingService",
		],
		evidence: {
			defaultContentLength: r.defaultContentLength,
			defaultContentMentions: r.mentions,
			labels: r.labels,
			macLabels,
			mismatched,
			missing: r.missing,
		},
		owner: "keybinding platform / default keybindings",
		pass:
			r.missing.length === 0 &&
			mismatched.length === 0 &&
			macLabels.length === 0,
	};
};
