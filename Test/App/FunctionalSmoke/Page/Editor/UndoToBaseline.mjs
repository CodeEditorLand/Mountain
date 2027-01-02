/**
 * # Mountain/Test/App/FunctionalSmoke/Page/Editor/UndoToBaseline.mjs: Undoes editor changes back to the baseline text through keyboard or model undo.
 *
 * @module Test/App/FunctionalSmoke/Page/Editor/UndoToBaseline
 */

export default (baseline) => {
	const es =
		globalThis.__CEL_SERVICES__ &&
		globalThis.__CEL_SERVICES__.EditorService;
	const c = es && es.activeTextEditorControl;
	if (!c) return { ok: false, reason: "no active text editor control" };
	const m = c.getModel();
	const norm = (s) => String(s ?? "").replace(/\r\n/g, "\n");
	const target = norm(baseline);
	const dirtyNow = () => {
		try {
			return es.activeEditor &&
				typeof es.activeEditor.isDirty === "function"
				? es.activeEditor.isDirty()
				: null;
		} catch (e) {
			return null;
		}
	};
	if (norm(m.getValue()) === target)
		return {
			already: true,
			count: 0,
			dirty: dirtyNow(),
			ok: true,
			path: "none",
		};
	// The Monaco type-handler fallback types character by character (one undo element per character),
	// so undo until the baseline is restored. Try the editor's undo command first, then ITextModel.undo().
	let count = 0;
	for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) {
		try {
			c.trigger("keyboard", "undo", {});
		} catch (e) {
			break;
		}
		count++;
	}
	let path = "keyboard.undo";
	if (norm(m.getValue()) !== target) {
		count = 0;
		path = "model.undo";
		for (let i = 0; i < 96 && norm(m.getValue()) !== target; i++) {
			try {
				if (typeof m.undo === "function") m.undo();
				else break;
			} catch (e) {
				break;
			}
			count++;
		}
	}
	return {
		chars: m.getValue().length,
		count,
		dirty: dirtyNow(),
		ok: norm(m.getValue()) === target,
		path,
		tail: m.getValue().slice(-60),
		version: m.getVersionId(),
	};
};
