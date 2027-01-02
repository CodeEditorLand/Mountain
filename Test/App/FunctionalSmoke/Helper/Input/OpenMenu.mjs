/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/OpenMenu.mjs: Opens a menu bar menu and waits for its visible items.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/OpenMenu
 */

import cdp from "../../Connection/CdpState.mjs";
import pfMenuDump from "../../Page/Workbench/MenuDump.mjs";
import poll from "../Timing/Poll.mjs";
import sleep from "../Timing/Sleep.mjs";
import clickAt from "./ClickAt.mjs";
import ensureMenusClosed from "./EnsureMenusClosed.mjs";
import ensureQuickClosed from "./EnsureQuickClosed.mjs";
import visibleMenuState from "./VisibleMenuState.mjs";

export default async (name, expectedItems = []) => {
	if (!cdp) return false;
	await ensureQuickClosed();
	await ensureMenusClosed();
	const rect = await cdp.evalFn((n) => {
		const e = [...document.querySelectorAll(".menubar-menu-button")].find(
			(x) => (x.getAttribute("aria-label") || "") === n,
		);
		if (!e) return null;
		const b = e.getBoundingClientRect();
		if (b.width < 2 || b.height < 2) return null;
		return {
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	}, name);
	if (!rect) return false;
	for (let attempt = 0; attempt < 3; attempt++) {
		await cdp.send("Input.dispatchMouseEvent", {
			type: "mouseMoved",
			x: rect.x,
			y: rect.y,
		});
		await sleep(100);
		await clickAt(rect.x, rect.y);
		// Wait for a genuinely visible menu with rendered action items (and expected labels when given).
		const wait = await poll(
			async () => {
				const st = await visibleMenuState();
				const items =
					st.visibleCount > 0
						? (await cdp.evalFn(pfMenuDump)) || []
						: [];
				return { items, visibleCount: st.visibleCount };
			},
			(v) =>
				v.visibleCount > 0 &&
				v.items.length >= 3 &&
				(expectedItems.length === 0 ||
					expectedItems.some((l) =>
						v.items.some((i) => i.label === l),
					)),
			2500,
			150,
		);
		if (wait.ok) return true;
		await ensureMenusClosed();
		await sleep(180);
	}
	return false;
};
