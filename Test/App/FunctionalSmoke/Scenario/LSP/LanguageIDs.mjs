/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/LSP/LanguageIDs.mjs: Scenario body for lsp.language-ids: Opened TS/JS/JSON files get their language ids (typescript/javascript/json).
 *
 * @module Test/App/FunctionalSmoke/Scenario/LSP/LanguageIDs
 */

import path from "node:path";

import editorState from "../../Helper/Editor/EditorState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	const targets = [
		["src/index.ts", "typescript"],
		["src/math.js", "javascript"],
		["data/sample.json", "json"],
	];
	const models = [];
	let allOk = true;
	for (const [rel, expected] of targets) {
		const r = await openFileViaCommand(
			path.join(S.scratchDir, ...rel.split("/")),
			true,
		);
		const lang =
			(
				await poll(
					async () => {
						const st = await editorState();
						return {
							lang: st.lang,
							lines: st.lines,
							uri: st.uri,
						};
					},
					(v) => v.lang === expected,
					3500,
					300,
				)
			).value?.lang ?? r.state.lang;
		models.push({
			actual: lang,
			expected,
			file: rel,
			lines: r.state.lines,
			openOk: r.reply.ok,
		});
		if (lang !== expected) allOk = false;
	}
	return {
		dependsOn: [
			"built-in language extensions (typescript-language-features / json-language-features) and language contribution registration",
		],
		evidence: {
			models,
			note: "plaintext means the language contribution/extension did not register for the file extension",
		},
		owner: "built-in extensions / language features",
		pass: allOk,
	};
};
