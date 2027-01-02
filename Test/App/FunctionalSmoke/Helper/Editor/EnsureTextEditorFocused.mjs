/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/EnsureTextEditorFocused.mjs: Opens the scratch README when needed and focuses the editor.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/EnsureTextEditorFocused
 */

import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import pfFocusEditor from "../../Page/Editor/FocusEditor.mjs";
import S from "../../State/Session.mjs";
import sleep from "../Timing/Sleep.mjs";
import editorState from "./EditorState.mjs";
import openFileViaCommand from "./OpenFileViaCommand.mjs";

export default async () => {
	const st = await editorState();
	if (!st.uri || /^untitled:/i.test(st.uri)) {
		await openFileViaCommand(path.join(S.scratchDir, "README.md"), true);
	}
	const f = await cdp.evalFn(pfFocusEditor);
	await sleep(200);
	return f;
};
