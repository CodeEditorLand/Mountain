/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/View/StatusBar.mjs: Scenario body for statusbar: Status bar renders with editor cursor/language/indent items.
 *
 * @module Test/App/FunctionalSmoke/Scenario/View/StatusBar
 */

import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
	await sleep(700);
	const s = await cdp.evalFn(() => {
		const bar = document.querySelector(".statusbar");
		const b = bar ? bar.getBoundingClientRect() : null;
		return {
			count: document.querySelectorAll(".statusbar-item").length,
			exists: !!bar,
			items: [...document.querySelectorAll(".statusbar-item")]
				.map((e) => e.textContent.trim())
				.filter(Boolean)
				.slice(0, 25),
			rect: b
				? [b.left, b.top, b.width, b.height].map(Math.round)
				: null,
		};
	});
	const hasCursor = s.items.some((t) => /^Ln \d+, Col \d+/.test(t));
	const hasLang = s.items.some((t) => /Markdown|Plain Text/i.test(t));
	return {
		evidence: { ...s, hasCursor, hasLang },
		pass: s.exists && s.items.length >= 3 && hasCursor && hasLang,
	};
};
