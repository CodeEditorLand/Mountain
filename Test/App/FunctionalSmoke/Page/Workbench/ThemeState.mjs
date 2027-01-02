/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/ThemeState.mjs: Reads the applied color theme class, configuration and computed colors.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/ThemeState
 */

export default () => {
	const wb = document.querySelector(".monaco-workbench");
	const cls = wb ? String(wb.className).split(/\s+/) : [];
	const themeClass =
		cls.find(
			(c) =>
				c === "vs" ||
				c === "vs-dark" ||
				c === "hc-black" ||
				c === "hc-light",
		) || null;
	let cfg = null,
		id = null;
	try {
		cfg = globalThis.__CEL_SERVICES__.Configuration.getValue(
			"workbench.colorTheme",
		);
	} catch (e) {
		cfg = "ERR:" + e.message;
	}
	try {
		const cur = globalThis.__CEL_SERVICES__.Theme.getColorTheme();
		id = (cur && cur.id) || null;
	} catch (e) {
		id = "ERR:" + e.message;
	}
	return {
		bg: wb ? getComputedStyle(wb).backgroundColor : null,
		cfg,
		classes: cls.slice(0, 6),
		fg: wb ? getComputedStyle(wb).color : null,
		id,
		themeClass,
	};
};
