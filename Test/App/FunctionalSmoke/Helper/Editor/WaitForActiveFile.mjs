/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/WaitForActiveFile.mjs: Polls editor state until the basename of a file is active.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/WaitForActiveFile
 */

import path from "node:path";

import basenameOfURI from "../Text/BasenameOfURI.mjs";
import poll from "../Timing/Poll.mjs";
import editorState from "./EditorState.mjs";

export default async (filePath, timeoutMs = 6000) => {
	const base = path.basename(filePath).toLowerCase();
	return poll(
		async () => {
			const st = await editorState();
			return {
				base: st.uri ? basenameOfURI(st.uri).toLowerCase() : "",
				dirty: st.dirty,
				lang: st.lang,
				lines: st.lines,
				title: st.title,
				uri: st.uri,
			};
		},
		(v) => v.base === base,
		timeoutMs,
		200,
	);
};
