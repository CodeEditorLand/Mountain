/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlF.mjs: Scenario body for keybindings.ctrl-f: Ctrl+F with an open, focused editor opens the editor Find widget (.find-widget).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Keybinding/CtrlF
 */

import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import keyChord from "../../Helper/Input/KeyChord.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import readKeydown from "../../Helper/Input/ReadKeydown.mjs";
import recordKeydown from "../../Helper/Input/RecordKeydown.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfEditorInputInfo from "../../Page/Editor/EditorInputInfo.mjs";
import pfFocusEditor from "../../Page/Editor/FocusEditor.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	// Ctrl+F legitimately does nothing when no editor is open, so always open the scratch README first
	// and focus its text editor before dispatching the key chord.
	const readme = path.join(S.scratchDir, "README.md");
	const opened = await openFileViaCommand(readme, true);
	await sleep(400);
	const focus = await cdp.evalFn(pfFocusEditor);
	await sleep(250);
	const focusInfo = await cdp.evalFn(pfEditorInputInfo);
	await recordKeydown();
	await keyChord("f", "KeyF", 70, 2);
	await sleep(1200);
	const find = await cdp.evalFn(() => {
		// Only the editor's own find widget counts. `.simple-find-part` belongs to Chat's find widget and is
		// always present in the DOM (hidden) even when no editor is open. Editor Find lives at
		// `.editor-group-container .monaco-editor .editor-widget.find-widget` (class list includes `find-widget`
		// and `visible` only while Find is open).
		const roots = [
			...document.querySelectorAll(
				".editor-group-container .monaco-editor .find-widget",
			),
		];
		const candidates = roots.map((e) => {
			const b = e.getBoundingClientRect();
			const cs = getComputedStyle(e);
			return {
				cls: String(e.className),
				display: cs.display,
				h: Math.round(b.height),
				hasVisibleClass: e.classList.contains("visible"),
				visibility: cs.visibility,
				visible:
					e.classList.contains("visible") &&
					cs.display !== "none" &&
					cs.visibility !== "hidden" &&
					b.width > 0 &&
					b.height > 0,
				w: Math.round(b.width),
			};
		});
		const chatSimple = [
			...document.querySelectorAll(".simple-find-part"),
		].map((e) => {
			const b = e.getBoundingClientRect();
			return {
				cls: String(e.className),
				display: getComputedStyle(e).display,
				h: Math.round(b.height),
				hasVisibleClass: e.classList.contains("visible"),
				w: Math.round(b.width),
			};
		});
		const activeEditor = !!document.querySelector(
			".editor-group-container .monaco-editor .view-lines",
		);
		return {
			activeEditor,
			activeElement: document.activeElement
				? String(
						document.activeElement.className ||
							document.activeElement.tagName,
					)
				: null,
			candidates,
			chatSimpleFindWidgets: chatSimple,
			rootSelector:
				".editor-group-container .monaco-editor .find-widget",
			visible: candidates.some((c) => c.visible),
		};
	});
	const keys = await readKeydown();
	const pass =
		opened.waited.ok &&
		focusInfo.hasTextFocus === true &&
		find.activeEditor === true &&
		find.visible === true;
	if (find.visible) {
		await pressEscape();
		await sleep(300);
	}
	return {
		dependsOn: [
			"Windows keybinding contribution for actions.find",
			"editor find controller contribution (editor.contrib.findController) registered in the editor widget",
		],
		evidence: {
			find,
			focus,
			focusInfo: focusInfo
				? {
						activeClass: focusInfo.activeClass,
						activeTag: focusInfo.activeTag,
						docHasFocus: focusInfo.docHasFocus,
						editContext: focusInfo.editContext,
						hasTextFocus: focusInfo.hasTextFocus,
						hasWidgetFocus: focusInfo.hasWidgetFocus,
						position: focusInfo.position,
					}
				: null,
			keysObserved: keys,
			openedFile: {
				ok: opened.waited.ok,
				title: opened.state.title,
				uri: opened.state.uri,
			},
		},
		owner: "keybinding platform / default keybindings; editor contributions (fix-editor-contributions) for the find widget itself",
		pass,
	};
};
