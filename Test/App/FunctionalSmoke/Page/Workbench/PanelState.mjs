/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/PanelState.mjs: Reads the panel, Output view and markers DOM state.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/PanelState
 */

export default () => {
	const panel = document.querySelector(".part.panel");
	const pb = panel ? panel.getBoundingClientRect() : null;
	const out = document.querySelector(".output-view");
	const ob = out ? out.getBoundingClientRect() : null;
	const markers = document.querySelector(".markers-panel");
	const mb = markers ? markers.getBoundingClientRect() : null;
	return {
		markers: markers
			? {
					display: getComputedStyle(markers).display,
					h: Math.round(mb.height),
					rows: markers.querySelectorAll(".monaco-list-row").length,
					text: (markers.textContent || "")
						.replace(/\s+/g, " ")
						.slice(0, 220),
					w: Math.round(mb.width),
				}
			: null,
		output: out
			? {
					display: getComputedStyle(out).display,
					h: Math.round(ob.height),
					rows: out.querySelectorAll(".monaco-list-row").length,
					text: (out.textContent || "")
						.replace(/\s+/g, " ")
						.slice(0, 220),
					w: Math.round(ob.width),
				}
			: null,
		panelClass: panel ? String(panel.className) : null,
		panelRect: pb
			? [pb.left, pb.top, pb.width, pb.height].map(Math.round)
			: null,
		tabs: [
			...document.querySelectorAll(
				".part.panel .composite-bar .action-item",
			),
		].map((e) => ({
			active:
				/active|checked/.test(String(e.className)) ||
				e.getAttribute("aria-selected") === "true",
			label:
				e.getAttribute("aria-label") ||
				e.textContent.trim().slice(0, 30),
		})),
	};
};
