/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Editor/KeyboardInput.mjs: Scenario body for editor.keyboard-input: Real CDP keyboard input (EditContext or text area) updates the editor model.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Editor/KeyboardInput
 */

import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import closeActiveViaCommand from "../../Helper/Editor/CloseActiveViaCommand.mjs";
import editorState from "../../Helper/Editor/EditorState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import attemptCdpText from "../../Helper/Input/AttemptCdpText.mjs";
import focusEditorForTyping from "../../Helper/Input/FocusEditorForTyping.mjs";
import normText from "../../Helper/Text/NormText.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfEditorTabs from "../../Page/Editor/EditorTabs.mjs";
import countTextOccurrences from "../../Prettier/CountTextOccurrences.mjs";
import S from "../../State/Session.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	const file = path.join(S.scratchDir, `.land-smoke-${STAMP}-kbd.txt`);
	const baseline = "land keyboard input baseline\n";
	fs.writeFileSync(file, baseline, "utf8");
	S.tempFiles.add(file);
	const open = await openFileViaCommand(file, true);
	if (!open.waited.ok)
		return {
			evidence: { openReply: open.reply, waited: open.waited },
			pass: false,
		};
	const focus = await focusEditorForTyping();
	const marker = `LAND_SMOKE_KBD_${Date.now().toString(36)}`;
	const attempt = await attemptCdpText(marker);
	const afterText = normText((await editorState()).text);
	const baselineText = normText(baseline);
	const markerOccurrences = countTextOccurrences(afterText, marker);
	const exactText =
		afterText === baselineText + marker ||
		afterText === marker + baselineText;
	const versionDelta =
		attempt.after && attempt.before
			? Number(attempt.after.version) - Number(attempt.before.version)
			: null;
	const editOnceOk =
		markerOccurrences === 1 &&
		exactText &&
		(!Number.isFinite(versionDelta) || versionDelta === 1);
	const pass = focus.focused && attempt.ok && editOnceOk;
	let cleaned = false;
	try {
		await repl.ui("workbench.action.files.revert", undefined, 8000);
		await sleep(300);
		await closeActiveViaCommand();
		await sleep(200);
		cleaned = !(await cdp.evalFn(pfEditorTabs)).some(
			(t) => String(t.label || "") === path.basename(file),
		);
	} catch {
		/* leave to final cleanup */
	}
	if (cleaned) {
		try {
			fs.rmSync(file, { force: true });
		} catch {
			/* ignore */
		}
		S.tempFiles.delete(file);
		S.trackedURIs.delete(pathToFileURL(file).href);
	}
	return {
		dependsOn: [
			"EditContext textupdate -> Monaco type wiring working OR editContext disabled (Rest Configure::EditContext marker __LAND_FORCE_TEXTAREA_INPUT__) so textarea input is used",
		],
		evidence: {
			after: attempt.after
				? {
						dirty: attempt.after.dirty,
						info: attempt.after.info,
						textTail: attempt.after.textTail,
						version: attempt.after.version,
					}
				: null,
			before: attempt.before,
			cleaned,
			editOnceOk,
			exactText,
			focus,
			inputMethod: attempt.method,
			marker,
			markerOccurrences,
			modelUpdated: attempt.ok,
			observedEvents: attempt.events,
			sendErr: attempt.sendErr,
			versionDelta,
		},
		owner: "Sky/Rest editor input (EditContext) / Rest Configure::EditContext + packaging",
		pass,
	};
};
