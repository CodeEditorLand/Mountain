/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/SidebarTitle.mjs: Reads the active sidebar composite title.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/SidebarTitle
 */

export default () => {
	const el = document.querySelector(
		".part.sidebar .composite.title, .pane-composite-part .composite.title",
	);
	return el ? el.textContent.trim().slice(0, 40) : null;
};
