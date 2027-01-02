/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/FocusEditorForTyping.mjs: Clicks into the editor, moves the cursor to the end and polls text focus.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/FocusEditorForTyping
 */

import cdp from "../../Connection/CdpState.mjs";
import pfEditorInputInfo from "../../Page/Editor/EditorInputInfo.mjs";
import poll from "../Timing/Poll.mjs";
import sleep from "../Timing/Sleep.mjs";
import clickAt from "./ClickAt.mjs";

export default async () => {
	// Real-user focus path first: click inside the editor text area, then move the cursor to the end.
	// The service focus() alone can leave hasTextFocus false if another widget currently owns focus.
	const rect = await cdp.evalFn(() => {
		const el =
			document.querySelector(
				".editor-group-container .monaco-editor .view-lines",
			) || document.querySelector(".monaco-editor .view-lines");
		if (!el) return null;
		const b = el.getBoundingClientRect();
		if (b.width < 10 || b.height < 10) return null;
		return {
			rect: [b.left, b.top, b.width, b.height].map(Math.round),
			x: Math.round(b.left + Math.min(160, Math.max(20, b.width / 2))),
			y: Math.round(b.top + 18),
		};
	});
	let clicked = false;
	if (rect) {
		await clickAt(rect.x, rect.y);
		clicked = true;
		await sleep(250);
	}
	const position = await cdp.evalFn(() => {
		const c =
			globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
		if (!c) return null;
		c.focus();
		const m = c.getModel();
		c.setPosition({
			column: m.getLineMaxColumn(m.getLineCount()),
			lineNumber: m.getLineCount(),
		});
		return c.getPosition();
	});
	const focused = await poll(
		() => cdp.evalFn(pfEditorInputInfo),
		(v) => v.hasTextFocus === true && !!v.uri,
		2500,
		150,
	);
	return {
		clicked,
		focused: focused.ok,
		info: focused.value,
		position,
		rect,
		waitedMs: focused.waitedMs,
	};
};
