/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Search/View.mjs: Scenario body for search.view: Search view runs a workspace text search and returns results.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Search/View
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import keyChord from "../../Helper/Input/KeyChord.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfSearchState from "../../Page/Search/SearchState.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const open = await repl.ui(
		"workbench.action.findInFiles",
		undefined,
		10000,
	);
	const focused = await poll(
		async () => cdp.evalFn(pfSearchState),
		(s) => s.present && s.focused,
		5000,
		250,
	);
	if (!focused.ok)
		return {
			evidence: { openReply: open, state: focused.value },
			pass: false,
		};
	await cdp.send("Input.insertText", { text: "fibonacci" });
	await sleep(600);
	const typed = await poll(
		async () => cdp.evalFn(pfSearchState),
		(s) => s.inputValue === "fibonacci" && s.rows > 0,
		4000,
		250,
	);
	await (async () => {
		await keyChord("Enter", "Enter", 13, 0);
	})();
	const results = await poll(
		async () => cdp.evalFn(pfSearchState),
		(s) => s.rows > 0 && /results? in \d+ files?/i.test(s.viewText),
		7000,
		350,
	);
	const s = results.value || typed.value || {};
	const allRowTexts = s.allRowTexts || [];
	const duplicateRowTexts = [
		...new Set(
			allRowTexts.filter(
				(text, index) => allRowTexts.indexOf(text) !== index,
			),
		),
	];
	const fibonacciRowPresent = allRowTexts.some((text) =>
		/fibonacci/i.test(text),
	);
	const pass =
		open.ok &&
		focused.ok &&
		typed.ok &&
		results.ok &&
		/results? in \d+ files?/i.test(s.viewText || "") &&
		allRowTexts.length === s.rows &&
		duplicateRowTexts.length === 0 &&
		fibonacciRowPresent;
	return {
		evidence: {
			allRowTexts: allRowTexts.slice(0, 12),
			duplicateRowTexts,
			fibonacciRowPresent,
			inputValue: s.inputValue,
			openReply: open,
			resultsOk: results.ok,
			rowTexts: (s.rowTexts || []).slice(0, 6),
			rows: s.rows,
			summary:
				(s.viewText || "").match(
					/\d+ results? in \d+ files?/i,
				)?.[0] || null,
			typedOk: typed.ok,
		},
		pass,
	};
};
