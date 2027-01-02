/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Editor/QuickOpenFile.mjs: Scenario body for quickopen.open-file: Quick Open (workbench.action.quickOpen) filters and opens README.md.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Editor/QuickOpenFile
 */

import path from "node:path";
import { pathToFileURL } from "node:url";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import editorState from "../../Helper/Editor/EditorState.mjs";
import waitForActiveFile from "../../Helper/Editor/WaitForActiveFile.mjs";
import clickQuickRow from "../../Helper/Input/ClickQuickRow.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import quickState from "../../Helper/Input/QuickState.mjs";
import basenameOfURI from "../../Helper/Text/BasenameOfURI.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const readme = path.join(S.scratchDir, "README.md");
	S.trackedURIs.set(pathToFileURL(readme).href, "README.md");
	const open = await repl.ui(
		"workbench.action.quickOpen",
		undefined,
		10000,
	);
	const vis = await poll(
		() => quickState(),
		(q) => q.visible,
		4000,
		200,
	);
	if (!vis.ok)
		return {
			evidence: { openReply: open, quick: vis.value },
			pass: false,
		};
	await cdp.send("Input.insertText", { text: "README" });
	await sleep(800);
	const list = await poll(
		() => quickState(),
		(q) => q.count > 0,
		4000,
		200,
	);
	const clicked = await clickQuickRow("README.md");
	const w = await waitForActiveFile(readme, 6000);
	const st = await editorState();
	const pass =
		!!clicked &&
		w.ok &&
		!!st.uri &&
		basenameOfURI(st.uri).toLowerCase() === "readme.md" &&
		(st.lines || 0) > 5;
	if ((await quickState()).visible) {
		await pressEscape();
		await sleep(250);
	}
	return {
		evidence: {
			clicked,
			filtered: list.value,
			model: { lang: st.lang, lines: st.lines, uri: st.uri },
			openReply: open,
			quickAfterOpen: vis.value,
			waited: w,
		},
		pass,
	};
};
