/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/ClickQuickRow.mjs: Clicks the first visible quick input row containing a match.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/ClickQuickRow
 */

import cdp from "../../Connection/CdpState.mjs";
import sleep from "../Timing/Sleep.mjs";
import clickAt from "./ClickAt.mjs";

export default async (match) => {
	const info = await cdp.evalFn((m) => {
		const r = [
			...document.querySelectorAll(".quick-input-list .monaco-list-row"),
		]
			.filter((e) => e.offsetParent !== null)
			.find((e) =>
				(e.getAttribute("aria-label") || e.textContent || "")
					.trim()
					.includes(m),
			);
		if (!r) return null;
		const b = r.getBoundingClientRect();
		return {
			label: r.getAttribute("aria-label"),
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	}, match);
	if (!info) return null;
	await clickAt(info.x, info.y);
	await sleep(700);
	return info;
};
