/**
 * # Mountain/Test/App/FunctionalSmoke/Helper/Editor/OpenFileViaCommand.mjs: Opens a file through the vscode.open command and waits for it to become active.
 *
 * @module Test/App/FunctionalSmoke/Helper/Editor/OpenFileViaCommand
 */

import path from "node:path";
import { pathToFileURL } from "node:url";

import repl from "../../Connection/ReplInstance.mjs";
import S from "../../State/Session.mjs";
import editorState from "./EditorState.mjs";
import waitForActiveFile from "./WaitForActiveFile.mjs";

export default async (filePath, track = true) => {
	const uri = pathToFileURL(filePath).href;
	if (track) S.trackedURIs.set(uri, path.basename(filePath));
	const reply = await repl.ui("vscode.open", [uri], 15000);
	const waited = await waitForActiveFile(filePath, 6000);
	return { reply, state: await editorState(), uri, waited };
};
