/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/MenuDump.mjs: Reads the largest visible menu action items, labels, keybindings and tick glyph state.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/MenuDump
 */

export default () => {
	// Pick the largest VISIBLE menu. offsetParent is unreliable for fixed-position/animating menus and
	// for hidden cached menus, so use a real rect + computed display/visibility/opacity predicate.
	const isVisible = (m) => {
		const b = m.getBoundingClientRect();
		const cs = getComputedStyle(m);
		return (
			b.width > 0 &&
			b.height > 0 &&
			cs.display !== "none" &&
			cs.visibility !== "hidden" &&
			Number(cs.opacity) !== 0
		);
	};
	const menu = [...document.querySelectorAll(".monaco-menu")]
		.filter(isVisible)
		.sort(
			(a, b) =>
				b.querySelectorAll(".action-item").length -
				a.querySelectorAll(".action-item").length,
		)[0];
	if (!menu) return null;
	return [...menu.querySelectorAll(".action-item")]
		.map((it) => {
			const a = it.querySelector("a.action-menu-item");
			const labelEl = it.querySelector(".action-label");
			const label = labelEl ? labelEl.textContent.trim() : "";
			if (!label) return null;
			// Count ONLY the real tick glyph span(s). Never use [class*="check"]: it also matches the item's
			// own `checked` state class on <a class="action-menu-item checked">, which is state, not a tick.
			const tickEls = [...it.querySelectorAll(".menu-item-check")];
			const ticks = tickEls.map((d) => {
				const b = d.getBoundingClientRect();
				const cs = getComputedStyle(d);
				return {
					cls: String(d.className),
					display: cs.display,
					h: Math.round(b.height),
					opacity: cs.opacity,
					visibility: cs.visibility,
					w: Math.round(b.width),
				};
			});
			const visibleTicks = ticks.filter(
				(t) =>
					t.display !== "none" &&
					t.visibility !== "hidden" &&
					Number(t.opacity) !== 0 &&
					t.w > 0 &&
					t.h > 0,
			).length;
			const kb = it.querySelector(".keybinding");
			return {
				ariaChecked: a ? a.getAttribute("aria-checked") : null,
				checkedClass: a ? a.classList.contains("checked") : null,
				keybinding: kb ? kb.textContent.trim() : null,
				label: label.slice(0, 48),
				role: a ? a.getAttribute("role") : null,
				tickClasses: ticks.map((t) => t.cls),
				tickElementCount: tickEls.length,
				visibleTicks,
			};
		})
		.filter(Boolean);
};
