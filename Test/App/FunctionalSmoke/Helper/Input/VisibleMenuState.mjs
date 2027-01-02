/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Input/VisibleMenuState.mjs: Reads visible menu geometry and item counts through the CDP connection.
 *
 * @module Test/App/FunctionalSmoke/Helper/Input/VisibleMenuState
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	return cdp.evalFn(() => {
		const menus = [...document.querySelectorAll(".monaco-menu")].map(
			(m) => {
				const b = m.getBoundingClientRect();
				const cs = getComputedStyle(m);
				const visible =
					b.width > 0 &&
					b.height > 0 &&
					cs.display !== "none" &&
					cs.visibility !== "hidden" &&
					Number(cs.opacity) !== 0;
				return {
					cls: String(m.className),
					display: cs.display,
					items: m.querySelectorAll(".action-item").length,
					offsetParent: !!m.offsetParent,
					opacity: cs.opacity,
					rect: [b.left, b.top, b.width, b.height].map(Math.round),
					visibility: cs.visibility,
					visible,
				};
			},
		);
		return { menus, visibleCount: menus.filter((m) => m.visible).length };
	});
};
