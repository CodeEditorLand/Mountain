/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/EditorTabs.mjs: Reads the editor tab list with active, dirty and label state.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/EditorTabs
 */

export default () => {
	return [...document.querySelectorAll(".tabs-container .tab")].map((e) => ({
		active: e.classList.contains("active"),
		dirty: e.classList.contains("dirty"),
		label: e.querySelector(".label-name")?.textContent ?? null,
	}));
};
