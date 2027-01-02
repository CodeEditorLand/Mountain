/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/SetCursor.mjs: Focuses the editor and places the cursor at a line and column.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/SetCursor
 */

export default (lineNumber, column) => {
	const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
	if (!c) return { ok: false, reason: "no active text editor control" };
	c.focus();
	c.setPosition({ column, lineNumber });
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		ok: true,
		position: c.getPosition(),
		title: document.title,
	};
};
