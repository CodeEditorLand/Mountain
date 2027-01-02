/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/SettingsState.mjs: Reads the settings editor presence, rows, tabs and text.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/SettingsState
 */

export default () => {
	const ed = document.querySelector(".settings-editor");
	return {
		count: document.querySelectorAll(".settings-editor").length,
		exists: !!ed,
		rows: ed ? ed.querySelectorAll(".monaco-list-row").length : 0,
		tabs: [...document.querySelectorAll(".tabs-container .tab")].map(
			(e) => ({
				active: e.classList.contains("active"),
				label: e.querySelector(".label-name")?.textContent,
			}),
		),
		text: ed
			? (ed.textContent || "").replace(/\s+/g, " ").slice(0, 600)
			: "",
		title: document.title,
	};
};
