/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Workbench/DiffEditorState.mjs: Reads the diff editor presence, sides and visibility.
 *
 * @module Test/App/FunctionalSmoke/Page/Workbench/DiffEditorState
 */

export default () => {
	const diff = document.querySelector(".monaco-diff-editor");
	const rect = diff ? diff.getBoundingClientRect() : null;
	return {
		modified: !!diff?.querySelector(".editor.modified .monaco-editor"),
		original: !!diff?.querySelector(".editor.original .monaco-editor"),
		present: !!diff,
		visible:
			!!diff &&
			!!rect &&
			rect.width > 0 &&
			rect.height > 0 &&
			diff.offsetParent !== null,
	};
};
