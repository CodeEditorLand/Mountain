/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlShiftP.mjs: Scenario body for keybindings.ctrl-shift-p: Ctrl+Shift+P reaches VS Code and opens the Command Palette.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlShiftP
 */

import ensureTextEditorFocused from "../../Helper/Editor/EnsureTextEditorFocused.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import keyChord from "../../Helper/Input/KeyChord.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import quickState from "../../Helper/Input/QuickState.mjs";
import readKeydown from "../../Helper/Input/ReadKeydown.mjs";
import recordKeydown from "../../Helper/Input/RecordKeydown.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const focus = await ensureTextEditorFocused();
	await recordKeydown();
	await keyChord("P", "KeyP", 80, 10);
	await sleep(1000);
	const q = await quickState();
	const keys = await readKeydown();
	const pass =
		q.visible && (String(q.input || "").startsWith(">") || q.count > 0);
	if (q.visible) {
		await pressEscape();
		await sleep(300);
	}
	return {
		dependsOn: [
			"Windows keybinding contribution for workbench.action.showCommands / quickOpen",
			"WebView2 browser accelerator keys disabled (WindowBuild browser_accelerator_keys(false))",
		],
		evidence: {
			focus,
			keysObserved: keys,
			note: "Dispatched via CDP Input.dispatchKeyEvent (renderer-level); OS-level WebView2 accelerator interception is not exercised here",
			quick: q,
		},
		owner: "keybinding platform / Mountain WindowBuild",
		pass,
	};
};
