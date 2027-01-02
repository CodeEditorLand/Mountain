/**
 * # Mountain/Test/App/FunctionalSmoke/Page/LSP/LSPState.mjs: Reads hover and suggest widget state plus the active editor language.
 *
 * @module Test/App/FunctionalSmoke/Page/LSP/LSPState
 */

export default () => {
	const lang =
		globalThis.__CEL_SERVICES__?.EditorService?.activeTextEditorControl
			?.getModel?.()
			?.getLanguageId?.() ?? null;
	const hovers = [...document.querySelectorAll(".monaco-hover")].map((h) => {
		const b = h.getBoundingClientRect();
		const cs = getComputedStyle(h);
		return {
			display: cs.display,
			h: Math.round(b.height),
			text: (h.textContent || "")
				.replace(/\s+/g, " ")
				.trim()
				.slice(0, 260),
			visibility: cs.visibility,
			w: Math.round(b.width),
		};
	});
	const suggests = [...document.querySelectorAll(".suggest-widget")].map(
		(w) => {
			const b = w.getBoundingClientRect();
			const cs = getComputedStyle(w);
			const rowEls = [...w.querySelectorAll(".monaco-list-row")].filter(
				(r) => r.offsetParent !== null,
			);
			const labels = rowEls
				.map((r) =>
					(
						r.querySelector(".label-name")?.textContent ||
						r.getAttribute("aria-label") ||
						r.textContent ||
						""
					)
						.replace(/\s+/g, " ")
						.trim()
						.slice(0, 80),
				)
				.filter(Boolean)
				.slice(0, 8);
			const visible =
				cs.display !== "none" &&
				cs.visibility !== "hidden" &&
				b.width > 0 &&
				b.height > 0;
			return {
				display: cs.display,
				h: Math.round(b.height),
				labels,
				rows: rowEls.length,
				text: (w.querySelector(".monaco-list")?.textContent || "")
					.replace(/\s+/g, " ")
					.trim()
					.slice(0, 160),
				visible,
				w: Math.round(b.width),
			};
		},
	);
	const visHovers = hovers.filter(
		(h) =>
			h.display !== "none" &&
			h.visibility !== "hidden" &&
			h.w > 0 &&
			h.h > 0 &&
			h.text.length > 0,
	);
	const visSuggests = suggests.filter(
		(s) => s.visible && s.rows > 0 && !/No suggestions/i.test(s.text),
	);
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		hoverCount: visHovers.length,
		hoverVisible: visHovers.length > 0,
		hovers: visHovers.slice(0, 2),
		lang,
		suggestCount: visSuggests.length,
		suggestLabels: visSuggests.flatMap((s) => s.labels || []).slice(0, 8),
		suggestVisible: visSuggests.length > 0,
		suggests: suggests.filter((s) => s.visible).slice(0, 2),
	};
};
