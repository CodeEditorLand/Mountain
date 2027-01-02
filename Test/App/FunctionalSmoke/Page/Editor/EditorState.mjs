/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/EditorState.mjs: Reads the active editor, model and tab state from the page.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/EditorState
 */

export default () => {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	const m = c && typeof c.getModel === "function" ? c.getModel() : null;
	let dirty = null;
	try {
		dirty =
			es &&
			es.activeEditor &&
			typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null;
	} catch (e) {
		dirty = "ERR:" + e.message;
	}
	return {
		activeElement: document.activeElement
			? String(
					document.activeElement.className ||
						document.activeElement.tagName,
				)
			: null,
		dirty,
		docHasFocus: document.hasFocus(),
		editContext: !!(
			document.activeElement && document.activeElement.editContext
		),
		hasTextFocus:
			c && typeof c.hasTextFocus === "function" ? c.hasTextFocus() : null,
		hasWidgetFocus:
			c && typeof c.hasWidgetFocus === "function"
				? c.hasWidgetFocus()
				: null,
		lang: m ? m.getLanguageId() : null,
		lines: m ? m.getLineCount() : null,
		position: c && c.getPosition ? c.getPosition() : null,
		tabs: [...document.querySelectorAll(".tabs-container .tab")].map(
			(e) => ({
				active: e.classList.contains("active"),
				dirty: e.classList.contains("dirty"),
				label: e.querySelector(".label-name")?.textContent ?? null,
			}),
		),
		text: m ? m.getValue() : null,
		title: document.title,
		uri: m ? String(m.uri) : null,
		version: m ? m.getVersionId() : null,
	};
};
