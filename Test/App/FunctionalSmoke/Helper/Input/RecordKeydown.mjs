/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/RecordKeydown.mjs: Installs a capturing keydown recorder on the page.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/RecordKeydown
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	await cdp.evalFn(() => {
		window.__landSmokeKeys = [];
		window.addEventListener(
			"keydown",
			(e) => {
				window.__landSmokeKeys.push({
					code: e.code,
					ctrl: e.ctrlKey,
					defaultPrevented: e.defaultPrevented,
					key: e.key,
					keyCode: e.keyCode,
					shift: e.shiftKey,
					target: String(
						e.target && (e.target.className || e.target.tagName),
					),
				});
			},
			true,
		);
		return true;
	});
};
