/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/FocusEditor.mjs: Focuses the active editor control and reports the focused element.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/FocusEditor
 */

export default () => {
	const c = globalThis.__CEL_SERVICES__.EditorService.activeTextEditorControl;
	if (!c) return { ok: false };
	c.focus();
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		ok: true,
	};
};
