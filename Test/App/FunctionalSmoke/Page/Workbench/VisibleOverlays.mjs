/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/VisibleOverlays.mjs: Counts visible quick input, menu, find, suggest and hover overlays.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/VisibleOverlays
 */

export default () => {
	const q = document.querySelector(".quick-input-widget");
	const menus = [...document.querySelectorAll(".monaco-menu")].filter((m) => {
		const b = m.getBoundingClientRect();
		const cs = getComputedStyle(m);
		return (
			b.width > 0 &&
			b.height > 0 &&
			cs.display !== "none" &&
			cs.visibility !== "hidden" &&
			Number(cs.opacity) !== 0
		);
	}).length;
	const find = [
		...document.querySelectorAll(
			'[class*="find-widget"], .simple-find-part',
		),
	].filter(
		(e) =>
			e.classList.contains("visible") &&
			e.getBoundingClientRect().height > 0,
	).length;
	const suggest = [...document.querySelectorAll(".suggest-widget")].filter(
		(e) =>
			e.offsetParent !== null && getComputedStyle(e).display !== "none",
	).length;
	const hover = [...document.querySelectorAll(".monaco-hover")].filter(
		(e) => getComputedStyle(e).display !== "none",
	).length;
	return {
		find,
		hover,
		menus,
		quickInput: !!q && getComputedStyle(q).display !== "none",
		suggest,
	};
};
