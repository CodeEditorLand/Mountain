/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Workspace/Files.mjs: Scenario body for workspace.files: Scratch folder on disk contains the expected sample files.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Workspace/Files
 */

import fs from "node:fs";
import path from "node:path";

import S from "../../State/Session.mjs";
import SCRATCH_FILES from "../../Value/ScratchFiles.mjs";

export default async () => {
	if (!S.scratchDir) throw new Error("scratch dir unknown");
	const files = SCRATCH_FILES.map((f) => ({
		bytes: fs.existsSync(path.join(S.scratchDir, f))
			? fs.statSync(path.join(S.scratchDir, f)).size
			: 0,
		exists: fs.existsSync(path.join(S.scratchDir, f)),
		file: f,
	}));
	const top = fs
		.readdirSync(S.scratchDir, { withFileTypes: true })
		.map((e) => e.name)
		.sort();
	return {
		evidence: {
			files,
			scratchDir: S.scratchDir,
			tasksJSON: fs.existsSync(
				path.join(S.scratchDir, ".vscode", "tasks.json"),
			),
			topLevel: top.slice(0, 30),
		},
		pass: files.every((f) => f.exists),
	};
};
