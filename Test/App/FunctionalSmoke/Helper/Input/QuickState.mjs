/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/QuickState.mjs: Reads the quick input widget state through the CDP connection.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/QuickState
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	return cdp.evalFn(() => {
		const w = document.querySelector(".quick-input-widget");
		const input = document.querySelector(".quick-input-box input");
		const rows = [
			...document.querySelectorAll(".quick-input-list .monaco-list-row"),
		].filter((e) => e.offsetParent !== null);
		return {
			count: rows.length,
			display: w ? getComputedStyle(w).display : null,
			input: input ? input.value : null,
			placeholder: input ? input.getAttribute("placeholder") : null,
			rows: rows.slice(0, 15).map((e) => ({
				keys: [...e.querySelectorAll(".monaco-keybinding")].map((k) =>
					k.textContent.trim(),
				),
				label:
					e.getAttribute("aria-label") ||
					e.textContent.replace(/\s+/g, " ").trim().slice(0, 120),
			})),
			visible:
				!!w &&
				getComputedStyle(w).display !== "none" &&
				w.getBoundingClientRect().height > 0,
		};
	});
};
