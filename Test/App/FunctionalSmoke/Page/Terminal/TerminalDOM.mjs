/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Terminal/TerminalDOM.mjs: Reads terminal panel DOM wrappers, rows, tabs and accessibility text.
 *
 * @module Test/App/FunctionalSmoke/Page/Terminal/TerminalDOM
 */

export default () => {
	const panel = document.querySelector(".part.panel");
	const wrappers = [...document.querySelectorAll(".terminal-wrapper")];
	return {
		aria: (
			document.querySelector(
				".terminal-wrapper .xterm-accessibility-tree",
			)?.textContent || ""
		)
			.replace(/\s+/g, " ")
			.trim()
			.slice(0, 500),
		panelClass: panel ? String(panel.className) : null,
		rows: [
			...document.querySelectorAll(".terminal-wrapper .xterm-rows > div"),
		]
			.map((e) => e.textContent)
			.filter((t) => t && t.trim())
			.slice(-15),
		tabs: [
			...document.querySelectorAll(
				".part.panel .composite-bar .action-item",
			),
		].map((e) => ({
			active:
				/active|checked/.test(String(e.className)) ||
				e.getAttribute("aria-selected") === "true",
			label:
				e.getAttribute("aria-label") ||
				e.textContent.trim().slice(0, 30),
		})),
		wrapperText: (wrappers[0]?.textContent || "")
			.replace(/\s+/g, " ")
			.trim()
			.slice(0, 500),
		wrappers: wrappers.length,
		xterms: document.querySelectorAll(".terminal-wrapper .xterm").length,
	};
};
