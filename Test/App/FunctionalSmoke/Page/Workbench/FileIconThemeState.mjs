/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/FileIconThemeState.mjs: Reads the active file icon theme, loaded fonts and contributed style state.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/FileIconThemeState
 */

export default () => {
	const t = globalThis.__CEL_SERVICES__ && globalThis.__CEL_SERVICES__.Theme;
	let theme = null;
	try {
		const fit =
			t && typeof t.getFileIconTheme === "function"
				? t.getFileIconTheme()
				: null;
		theme = fit
			? {
					hasFileIcons: fit.hasFileIcons ?? null,
					hasFolderIcons: fit.hasFolderIcons ?? null,
					hidesExplorerArrows: fit.hidesExplorerArrows ?? null,
					id: fit.id,
					isLoaded: fit.isLoaded ?? null,
					label: fit.label,
					settingsID: fit.settingsId,
				}
			: null;
	} catch (e) {
		theme = { error: String(e.message || e) };
	}
	const wb = document.querySelector(".monaco-workbench");
	const wbClasses = wb ? String(wb.className).split(/\s+/) : [];
	const styleEl = document.querySelector("style.contributedFileIconTheme");
	return {
		contributedThemeStyle: styleEl
			? {
					bytes: (styleEl.textContent || "").length,
					cls: String(styleEl.className),
				}
			: null,
		fileIconsEnabledClass: wbClasses.includes("file-icons-enabled"),
		fonts: [...document.fonts].map((f) => ({
			family: f.family,
			status: f.status,
		})),
		theme,
	};
};
