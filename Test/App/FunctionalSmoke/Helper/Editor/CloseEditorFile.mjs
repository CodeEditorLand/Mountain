/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/CloseEditorFile.mjs: Closes a file tab, reverting dirty changes and retrying once.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/CloseEditorFile
 */

import path from "node:path";
import { pathToFileURL } from "node:url";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import pfEditorTabs from "../../Page/Editor/EditorTabs.mjs";
import basenameOfURI from "../Text/BasenameOfURI.mjs";
import sleep from "../Timing/Sleep.mjs";
import closeActiveViaCommand from "./CloseActiveViaCommand.mjs";
import editorState from "./EditorState.mjs";

export default async (filePath) => {
	const base = path.basename(filePath).toLowerCase();
	for (let attempt = 0; attempt < 2; attempt++) {
		const st = await editorState();
		if ((st.uri ? basenameOfURI(st.uri).toLowerCase() : "") === base) {
			if (st.dirty === true) {
				try {
					await repl.ui(
						"workbench.action.files.revert",
						undefined,
						8000,
					);
				} catch {}
				await sleep(250);
			}
			await closeActiveViaCommand();
		} else {
			try {
				await repl.ui(
					"vscode.open",
					[pathToFileURL(filePath).href],
					10000,
				);
				await sleep(300);
			} catch {}
			const st2 = await editorState();
			if (st2.uri && basenameOfURI(st2.uri).toLowerCase() === base) {
				if (st2.dirty === true) {
					try {
						await repl.ui(
							"workbench.action.files.revert",
							undefined,
							8000,
						);
					} catch {}
					await sleep(250);
				}
				await closeActiveViaCommand();
			}
		}
		if (
			!(await cdp.evalFn(pfEditorTabs)).some(
				(t) => String(t.label || "").toLowerCase() === base,
			)
		)
			return true;
	}
	return false;
};
