/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/LSP/Completion.mjs: Scenario body for lsp.completion: Trigger Suggest on src/index.ts offers completions.
 *
 * @module Test/App/FunctionalSmoke/Scenario/LSP/Completion
 */

import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import pressEscape from "../../Helper/Input/PressEscape.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSetCursor from "../../Page/Editor/SetCursor.mjs";
import pfLSPState from "../../Page/LSP/LSPState.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await openFileViaCommand(
		path.join(S.scratchDir, "src", "index.ts"),
		true,
	);
	const setup = await cdp.evalFn(pfSetCursor, 11, 10);
	await sleep(300);
	const reply = await repl.ui(
		"editor.action.triggerSuggest",
		undefined,
		12000,
	);
	const r = await poll(
		async () => cdp.evalFn(pfLSPState),
		(v) => v.suggestVisible,
		6000,
		350,
	);
	const v = r.value || {};
	// Word-based suggestions can surface identifiers from other/closed models even when no language service is active
	// (observed: a leftover LAND_SMOKE_SAVED_* marker). A real LSP completion requires the language id to be typescript
	// and at least one suggestion label that is not one of this suite's temp markers.
	const labels = v.suggestLabels || [];
	const uniqueLabels = [...new Set(labels)];
	const realLSP =
		r.ok &&
		v.lang === "typescript" &&
		labels.length > 0 &&
		!labels.every((l) => /LAND_SMOKE/i.test(l)) &&
		v.suggestCount === 1 &&
		uniqueLabels.length === labels.length;
	await pressEscape();
	await sleep(250);
	return {
		dependsOn: [
			"TypeScript language service via built-in extensions / Cocoon LSP",
		],
		evidence: {
			activeElement: v.activeElement,
			lang: v.lang ?? null,
			realLSP,
			reply,
			setup,
			suggestCount: v.suggestCount ?? 0,
			suggestLabels: labels,
			suggestVisible: !!v.suggestVisible,
			suggests: v.suggests || [],
			uniqueLabelCount: uniqueLabels.length,
		},
		owner: "LSP / built-in extensions",
		pass: setup.ok && reply.ok && realLSP,
	};
};
