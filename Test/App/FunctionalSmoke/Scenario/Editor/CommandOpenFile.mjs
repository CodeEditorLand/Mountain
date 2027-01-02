/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Editor/CommandOpenFile.mjs: Scenario body for commands.open-file: vscode.open via REPL `ui` opens src/index.ts with disk content.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Editor/CommandOpenFile
 */

import fs from "node:fs";
import path from "node:path";

import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import basenameOfURI from "../../Helper/Text/BasenameOfURI.mjs";
import normText from "../../Helper/Text/NormText.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const ts = path.join(S.scratchDir, "src", "index.ts");
	const r = await openFileViaCommand(ts, true);
	const disk = fs.readFileSync(ts, "utf8");
	const st = r.state;
	const pass =
		r.reply.ok &&
		r.waited.ok &&
		!!st.uri &&
		basenameOfURI(st.uri).toLowerCase() === "index.ts" &&
		normText(st.text) === normText(disk);
	return {
		evidence: {
			diskLines: normText(disk).split("\n").length,
			model: {
				chars: (st.text || "").length,
				lang: st.lang,
				lines: st.lines,
				matchesDisk: normText(st.text) === normText(disk),
				uri: st.uri,
			},
			reply: r.reply,
			waited: r.waited,
		},
		pass,
	};
};
