/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Editor/TypingUndoAndSave.mjs: Scenario body for editor.typing-undo-save: Typing, undo, and save work on a scratch temp file (cleaned up).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Editor/TypingUndoAndSave
 */

import fs from "node:fs";
import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import editorState from "../../Helper/Editor/EditorState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import typeMarkerRobust from "../../Helper/Input/TypeMarkerRobust.mjs";
import normText from "../../Helper/Text/NormText.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfUndoToBaseline from "../../Page/Editor/UndoToBaseline.mjs";
import countTextOccurrences from "../../Prettier/CountTextOccurrences.mjs";
import S from "../../State/Session.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	const file = path.join(S.scratchDir, `.land-smoke-${STAMP}.txt`);
	const baseline = "land functional smoke baseline\nsecond line\n";
	fs.writeFileSync(file, baseline, "utf8");
	S.tempFiles.add(file);
	const open = await openFileViaCommand(file, true);
	if (!open.waited.ok)
		return {
			evidence: {
				openReply: open.reply,
				state: { title: open.state.title, uri: open.state.uri },
				waited: open.waited,
			},
			pass: false,
		};
	const marker1 = `LAND_SMOKE_TYPED_${Date.now().toString(36)}`;
	const marker2 = `LAND_SMOKE_SAVED_${Date.now().toString(36)}`;
	const typed = await typeMarkerRobust(marker1);
	const typed1Text = normText((await editorState()).text);
	const typed1Occurrences = countTextOccurrences(typed1Text, marker1);
	const typed1Exact =
		typed1Text === normText(baseline) + marker1 ||
		typed1Text === marker1 + normText(baseline);
	// Input.insertText creates one undo element, but the Monaco type-handler fallback types character by
	// character (one undo element per character). Undo repeatedly until the baseline is restored (bounded).
	let undoCount = 0;
	let undoReply = null;
	let undone = { ok: false, value: null };
	let undoPath = "repl-ui-undo";
	for (let i = 0; i < Math.min(marker1.length + 6, 48); i++) {
		const reply = await repl.ui("undo", undefined, 10000);
		undoCount++;
		undoReply = reply;
		if (!reply.ok) break;
		await sleep(80);
		const st = await editorState();
		const val = {
			chars: (st.text || "").length,
			dirty: st.dirty,
			tail: normText(st.text).slice(-60),
			textMatchesBaseline: normText(st.text) === normText(baseline),
		};
		undone = { ok: val.textMatchesBaseline, value: val };
		if (val.textMatchesBaseline) break;
	}
	// Fallback (or if the global undo command did not move the model): undo through the editor's own
	// keyboard undo handler / ITextModel.undo(), which is what the per-character type fallback feeds.
	if (!undone.ok) {
		const mono = await cdp.evalFn(pfUndoToBaseline, baseline);
		await sleep(200);
		const st = await editorState();
		undone = {
			ok: !!mono.ok && normText(st.text) === normText(baseline),
			value: {
				chars: (st.text || "").length,
				dirty: st.dirty,
				tail: normText(st.text).slice(-60),
				textMatchesBaseline:
					normText(st.text) === normText(baseline),
			},
		};
		undoPath = mono.ok
			? "monaco-" + mono.path
			: undoPath + "+monaco-failed";
		undoReply = { monoUndo: mono, replUIUndoAttempts: undoCount };
	}
	const undoOk = undone.ok;
	const typed2 = await typeMarkerRobust(marker2);
	const typed2Text = normText((await editorState()).text);
	const typed2Occurrences = countTextOccurrences(typed2Text, marker2);
	const typed2Exact =
		typed2Text === normText(baseline) + marker2 ||
		typed2Text === marker2 + normText(baseline);
	const saveReply = await repl.ui(
		"workbench.action.files.save",
		undefined,
		15000,
	);
	const saved = await poll(
		async () => {
			const st = await editorState();
			const disk = fs.readFileSync(file, "utf8");
			return {
				dirty: st.dirty,
				diskHasMarker: disk.includes(marker2),
				diskMarkerOccurrences: countTextOccurrences(disk, marker2),
				diskMatchesModel: normText(disk) === normText(st.text),
				diskTail: disk.slice(-80),
			};
		},
		(v) => v.diskHasMarker && v.diskMatchesModel,
		5000,
		250,
	);
	const pass =
		typed.ok &&
		typed1Occurrences === 1 &&
		typed1Exact &&
		undoOk &&
		undone.ok &&
		typed2.ok &&
		typed2Occurrences === 1 &&
		typed2Exact &&
		saveReply.ok &&
		saved.ok &&
		saved.value.diskMarkerOccurrences === 1 &&
		saved.value.dirty !== true;
	const usedFallback =
		typed.path !== "cdp-keyboard" || typed2.path !== "cdp-keyboard";
	const note = usedFallback
		? 'CDP keyboard input did not modify the model; model typing verified through Monaco trigger("keyboard","type") fallback. The real keyboard path is asserted separately by editor.keyboard-input.'
		: undefined;
	const slim = (t) => ({
		cdpAttempt: {
			after: t.cdpAttempt.after,
			before: t.cdpAttempt.before,
			events: t.cdpAttempt.events,
			ok: t.cdpAttempt.ok,
			sendErr: t.cdpAttempt.sendErr,
		},
		fallback: t.fallback
			? {
					method: t.fallback.method,
					ok: t.fallback.ok,
					trigger: t.fallback.trigger,
					waitedMs: t.fallback.waitedMs,
				}
			: null,
		focus: {
			clicked: t.focus.clicked,
			focused: t.focus.focused,
			position: t.focus.position,
		},
		ok: t.ok,
		path: t.path,
	});
	return {
		evidence: {
			open: {
				lang: open.state.lang,
				ok: open.reply.ok,
				uri: open.state.uri,
			},
			saveReply,
			saved: saved.value,
			savedOk: saved.ok,
			typed: slim(typed),
			typed1Exact,
			typed1Occurrences,
			typed2: slim(typed2),
			typed2Exact,
			typed2Occurrences,
			undoCount,
			undoPath,
			undoReply,
			undone: undone.value,
			undoneOk: undone.ok,
		},
		note,
		pass,
		warn: usedFallback,
	};
};
