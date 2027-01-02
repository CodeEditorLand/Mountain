/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlP.mjs: Scenario body for keybindings.ctrl-p: Ctrl+P reaches VS Code and opens Quick Open.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlP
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
	await keyChord("p", "KeyP", 80, 2);
	await sleep(1100);
	const q = await quickState();
	const keys = await readKeydown();
	const pass =
		q.visible &&
		(String(q.placeholder || "").includes("Search files") ||
			q.count > 0 ||
			String(q.input || "") === "");
	if (q.visible) {
		await pressEscape();
		await sleep(300);
	}
	return {
		dependsOn: [
			"Windows keybinding contribution for workbench.action.quickOpen",
		],
		evidence: { focus, keysObserved: keys, quick: q },
		owner: "keybinding platform / default keybindings",
		pass,
	};
};
