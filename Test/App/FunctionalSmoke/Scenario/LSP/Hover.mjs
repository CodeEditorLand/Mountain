/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/LSP/Hover.mjs: Scenario body for lsp.hover: Hover on src/index.ts shows TypeScript type information.
 *
 * @module Test/App/FunctionalSmoke/Scenario/LSP/Hover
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
	// Line 11 is `\tfor (let i = 0; i < n; i++) {`; column 11 is the loop variable `i` (column 10 was whitespace).
	const setup = await cdp.evalFn(pfSetCursor, 11, 11);
	await sleep(300);
	const reply = await repl.ui(
		"editor.action.showHover",
		undefined,
		12000,
	);
	const r = await poll(
		async () => cdp.evalFn(pfLSPState),
		(v) => v.hoverVisible,
		6000,
		350,
	);
	await pressEscape();
	await sleep(250);
	const v = r.value || {};
	return {
		dependsOn: [
			"TypeScript language service via built-in extensions / Cocoon LSP",
		],
		evidence: {
			activeElement: v.activeElement,
			hoverCount: v.hoverCount ?? 0,
			hoverVisible: !!v.hoverVisible,
			hovers: v.hovers || [],
			reply,
			setup,
		},
		owner: "LSP / built-in extensions",
		pass: setup.ok && reply.ok && r.ok && v.hoverCount === 1,
	};
};
