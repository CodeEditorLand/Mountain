/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Theme/Applied.mjs: Scenario body for theme.applied: A color theme is applied to the workbench.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Theme/Applied
 */

import cdp from "../../Connection/CdpState.mjs";
import pfThemeState from "../../Page/Workbench/ThemeState.mjs";

export default async () => {
	const t = await cdp.evalFn(pfThemeState);
	return {
		evidence: t,
		pass:
			!!t.themeClass &&
			!!t.bg &&
			t.bg !== "rgba(0, 0, 0, 0)" &&
			!!t.cfg,
	};
};
