/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Explorer/ExplorerRows.mjs: Reads explorer rows including icon geometry and computed pseudo-element styles.
 *
 * @module Test/App/FunctionalSmoke/Page/Explorer/ExplorerRows
 */

export default () => {
	return [
		...document.querySelectorAll(".explorer-folders-view .monaco-list-row"),
	].map((row) => {
		const b = row.getBoundingClientRect();
		const label = row.querySelector(".monaco-icon-label");
		const icon = row.querySelector(
			".monaco-file-icon, .monaco-icon-label-iconpath",
		);
		const st = icon ? getComputedStyle(icon) : null;
		const ib = icon ? icon.getBoundingClientRect() : null;
		// Font-based file icon themes (Seti) paint the glyph on the label's ::before; the inner
		// .monaco-file-icon element is display:none in that mode. Image themes use the inner element.
		const before = label ? getComputedStyle(label, "::before") : null;
		const ls = label ? getComputedStyle(label) : null;
		return {
			ariaLevel: row.getAttribute("aria-level"),
			backgroundImage: st ? st.backgroundImage.slice(0, 120) : null,
			beforeContent: before ? before.content : null,
			beforeDisplay: before ? before.display : null,
			beforeFont: before ? before.fontFamily : null,
			beforeSize: before ? before.fontSize : null,
			beforeVisibility: before ? before.visibility : null,
			beforeWeight: before ? before.fontWeight : null,
			iconHeight: ib ? Math.round(ib.height) : 0,
			iconWidth: ib ? Math.round(ib.width) : 0,
			innerDisplay: st ? st.display : null,
			labelClass: label ? String(label.className) : null,
			labelDisplay: ls ? ls.display : null,
			labelHeight: Math.round(b.height),
			labelVisibility: ls ? ls.visibility : null,
			labelWidth: Math.round(b.width),
			maskImage: st
				? String(st.webkitMaskImage || st.maskImage || "none").slice(
						0,
						120,
					)
				: null,
			name: row.getAttribute("aria-label") || "",
			x: Math.round(b.left + b.width / 2),
			y: Math.round(b.top + b.height / 2),
		};
	});
};
