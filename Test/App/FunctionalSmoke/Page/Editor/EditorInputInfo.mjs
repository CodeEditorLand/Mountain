/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/EditorInputInfo.mjs: Reads focus, EditContext, position and dirty state from the page editor.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/EditorInputInfo
 */

export default () => {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	const m = c && typeof c.getModel === "function" ? c.getModel() : null;
	const el = document.activeElement;
	return {
		activeClass: el ? String(el.className || "") : null,
		activeTag: el ? el.tagName : null,
		dirty:
			es &&
			es.activeEditor &&
			typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null,
		docHasFocus: document.hasFocus(),
		editContext: !!(el && el.editContext),
		hasTextFocus:
			c && typeof c.hasTextFocus === "function" ? c.hasTextFocus() : null,
		hasWidgetFocus:
			c && typeof c.hasWidgetFocus === "function"
				? c.hasWidgetFocus()
				: null,
		position: c && c.getPosition ? c.getPosition() : null,
		role: el ? el.getAttribute("role") : null,
		uri: m ? String(m.uri) : null,
		version: m ? m.getVersionId() : null,
		visibility: document.visibilityState,
	};
};
