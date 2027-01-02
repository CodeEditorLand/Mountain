/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/EnsureMenusClosed.mjs: Dismisses open menus through Escape and an outside click fallback.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/EnsureMenusClosed
 */

import cdp from "../../Connection/CdpState.mjs";
import sleep from "../Timing/Sleep.mjs";
import pressEscape from "./PressEscape.mjs";
import visibleMenuState from "./VisibleMenuState.mjs";

export default async () => {
	if (!cdp) return { closed: true, visibleCount: 0 };
	let attempts = 0;
	for (; attempts < 4; attempts++) {
		if ((await visibleMenuState()).visibleCount === 0)
			return { attempts, closed: true, visibleCount: 0 };
		await pressEscape();
		await sleep(220);
	}
	let st = await visibleMenuState();
	if (st.visibleCount > 0) {
		// DOM-level outside mousedown/mouseup closes menus that survive Escape without executing a command.
		try {
			await cdp.evalJs(
				"(() => { const t = document.elementFromPoint(2, 2) || document.body; for (const type of ['mousedown','mouseup','click']) t.dispatchEvent(new MouseEvent(type, { bubbles: true, cancelable: true, view: window, clientX: 2, clientY: 2, button: 0 })); return true; })()",
			);
		} catch {
			/* ignore */
		}
		await sleep(350);
		st = await visibleMenuState();
	}
	return {
		attempts,
		closed: st.visibleCount === 0,
		menus: st.menus,
		visibleCount: st.visibleCount,
	};
};
