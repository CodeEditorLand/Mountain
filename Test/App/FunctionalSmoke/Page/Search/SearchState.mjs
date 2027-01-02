/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Search/SearchState.mjs: Reads the search view input, rows and text.
 *
 * @module Test/App/FunctionalSmoke/Page/Search/SearchState
 */

export default () => {
	const view = document.querySelector(".search-view");
	const input = view ? view.querySelector("textarea.input") : null;
	const rows = view ? [...view.querySelectorAll(".monaco-list-row")] : [];
	const allRowTexts = rows.map((e) =>
		e.textContent.replace(/\s+/g, " ").trim().slice(0, 160),
	);
	return {
		allRowTexts,
		focused: !!input && document.activeElement === input,
		inputValue: input ? input.value : null,
		present: !!view,
		rowTexts: rows
			.slice(0, 8)
			.map((e) =>
				e.textContent.replace(/\s+/g, " ").trim().slice(0, 120),
			),
		rows: rows.length,
		viewText: view
			? (view.textContent || "").replace(/\s+/g, " ").slice(0, 400)
			: "",
	};
};
