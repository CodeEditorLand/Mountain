/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Workspace/Snapshot.mjs: Scenario body for workspace.snapshot: Workspace snapshot is the scratch folder with the stock workspace-trust state (untrusted on a fresh profile).
 *
 * @module Test/App/FunctionalSmoke/Scenario/Workspace/Snapshot
 */

import fs from "node:fs";
import path from "node:path";

import repl from "../../Connection/ReplInstance.mjs";
import uriPath from "../../Helper/Text/URIPath.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const ws = await repl.snap("workspace", 10000);
	if (!ws.ok) throw new Error("workspace snapshot failed: " + ws.error);
	const w = ws.json;
	const folder = (w.folders || [])[0] || null;
	const folderPath = folder ? uriPath(folder.uri) : "";
	if (!S.scratchDir && folderPath && fs.existsSync(folderPath))
		S.scratchDir = path.resolve(folderPath);
	const pass =
		w.folder_count >= 1 &&
		!!folder &&
		(folder.name === "scratch" || /scratch/i.test(folderPath)) &&
		typeof w.trusted === "boolean" &&
		!!S.scratchDir &&
		fs.existsSync(S.scratchDir);
	return {
		evidence: {
			active_document: w.active_document,
			configuration_path: w.configuration_path,
			folder_count: w.folder_count,
			folders: w.folders,
			identifier: w.identifier,
			open_document_count: w.open_document_count,
			scratchDir: S.scratchDir,
			scratchExists: !!S.scratchDir && fs.existsSync(S.scratchDir),
			trusted: w.trusted,
		},
		pass,
	};
};
