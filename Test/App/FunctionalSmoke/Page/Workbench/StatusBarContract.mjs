/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/StatusBarContract.mjs: Reads the status bar item contract including ids, duplicates and Prettier items.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/StatusBarContract
 */

export default () => {
	const bar = document.querySelector(
		".monaco-workbench .part.statusbar, .statusbar",
	);
	const barRect = bar ? bar.getBoundingClientRect() : null;
	const items = [...document.querySelectorAll(".statusbar-item")].map((e) => {
		const r = e.getBoundingClientRect();
		const cs = getComputedStyle(e);
		return {
			ariaLabel: e.getAttribute("aria-label"),
			codicon: !!e.querySelector(".codicon"),
			codiconClasses: [...e.querySelectorAll(".codicon")].flatMap(
				(icon) => [...(icon.classList || [])],
			),
			command:
				e.getAttribute("data-command") ||
				e
					.querySelector("[data-command]")
					?.getAttribute("data-command") ||
				null,
			id: e.id || null,
			rect: [r.x, r.y, r.width, r.height].map(Math.round),
			role: e.getAttribute("role"),
			text: (e.textContent || "").replace(/\s+/g, " ").trim(),
			title: e.getAttribute("title"),
			visible:
				cs.display !== "none" &&
				cs.visibility !== "hidden" &&
				r.width > 0 &&
				r.height > 0,
		};
	});
	const ids = items.map((i) => i.id).filter(Boolean);
	const idCounts = {};
	for (const id of ids) idCounts[id] = (idCounts[id] || 0) + 1;
	const duplicateIDs = Object.entries(idCounts)
		.filter(([, n]) => n > 1)
		.map(([id, count]) => ({ count, id }));
	const missingIDItems = items
		.filter((i) => !i.id)
		.map((i) => ({
			ariaLabel: i.ariaLabel,
			text: i.text.slice(0, 60),
		}));
	const nonEmpty = (v) => typeof v === "string" && v.trim().length > 0;
	const dupOf = (key) => {
		const seen = new Map();
		for (const it of items) {
			const v = it[key];
			if (!nonEmpty(v)) continue;
			if (!seen.has(v)) seen.set(v, []);
			seen.get(v).push(it.id || it.text.slice(0, 40));
		}
		return [...seen.entries()]
			.filter(([, arr]) => arr.length > 1)
			.map(([value, where]) => ({
				value: value.slice(0, 120),
				where,
			}));
	};
	const prettierItems = items.filter((i) =>
		/prettier/i.test(
			[i.id, i.ariaLabel, i.title, i.text].filter(Boolean).join(" "),
		),
	);
	return {
		barCount: document.querySelectorAll(".statusbar").length,
		barRect: barRect
			? [barRect.x, barRect.y, barRect.width, barRect.height].map(
					Math.round,
				)
			: null,
		duplicateAriaLabels: dupOf("ariaLabel"),
		duplicateIDs,
		duplicateTexts: dupOf("text"),
		duplicateTitles: dupOf("title"),
		exists: !!bar,
		idCounts,
		itemCount: items.length,
		items,
		missingIDItems,
		prettierItems: prettierItems.map((i) => ({
			ariaLabel: i.ariaLabel,
			codicon: i.codicon,
			codiconClasses: i.codiconClasses,
			command: i.command,
			hasCodicon: i.codicon,
			id: i.id,
			rect: i.rect,
			text: i.text,
			title: i.title,
			visible: i.visible,
		})),
		visibleItemCount: items.filter((i) => i.visible).length,
	};
};
