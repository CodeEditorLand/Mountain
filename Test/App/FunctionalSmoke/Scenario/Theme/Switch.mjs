/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Theme/Switch.mjs: Scenario body for theme.switch: Color theme can be switched (toggle light/dark) and restored.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Theme/Switch
 */

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import sleep from "../../Helper/Timing/Sleep.mjs";
import pfThemeState from "../../Page/Workbench/ThemeState.mjs";

export default async () => {
	const before = await cdp.evalFn(pfThemeState);
	const themes = await repl.evalFn(() => {
		return globalThis.__CEL_SERVICES__.Theme.getColorThemes().then(
			(list) => ({
				count: Array.isArray(list)
					? list.length
					: (list && list.length) || 0,
			}),
		);
	});
	const toggle = await repl.ui(
		"workbench.action.toggleLightDarkThemes",
		undefined,
		12000,
	);
	await sleep(1500);
	const after = await cdp.evalFn(pfThemeState);
	let restored = null;
	if (after.id !== before.id || after.themeClass !== before.themeClass) {
		await repl.ui(
			"workbench.action.toggleLightDarkThemes",
			undefined,
			12000,
		);
		await sleep(1500);
		restored = await cdp.evalFn(pfThemeState);
	}
	const pass =
		toggle.ok &&
		themes.count > 0 &&
		after.id !== before.id &&
		after.themeClass !== before.themeClass &&
		(!restored ||
			(restored.id === before.id &&
				restored.themeClass === before.themeClass));
	return {
		dependsOn: [
			"color theme contributions registered in the theme service (Theme.getColorThemes)",
		],
		evidence: {
			after,
			before,
			restored,
			themesCount: themes.count,
			toggleReply: toggle,
		},
		owner: "theme / built-in theme contributions",
		pass,
	};
};
