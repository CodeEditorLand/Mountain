/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Editor/ExplorerOpenFile.mjs: Scenario body for explorer.open-file: Clicking README.md in Explorer opens the editor with disk content.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Editor/ExplorerOpenFile
 */

import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

import cdp from "../../Connection/CdpState.mjs";
import repl from "../../Connection/ReplInstance.mjs";
import editorState from "../../Helper/Editor/EditorState.mjs";
import waitForActiveFile from "../../Helper/Editor/WaitForActiveFile.mjs";
import clickAt from "../../Helper/Input/ClickAt.mjs";
import ensureMenusClosed from "../../Helper/Input/EnsureMenusClosed.mjs";
import ensureQuickClosed from "../../Helper/Input/EnsureQuickClosed.mjs";
import basenameOfURI from "../../Helper/Text/BasenameOfURI.mjs";
import normText from "../../Helper/Text/NormText.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import pfExplorerRows from "../../Page/Explorer/ExplorerRows.mjs";
import S from "../../State/Session.mjs";

export default async () => {
	await ensureQuickClosed();
	await ensureMenusClosed();
	const readme = path.join(S.scratchDir, "README.md");
	await repl.ui("workbench.view.explorer", undefined, 10000);
	const rows =
		(
			await poll(
				async () => cdp.evalFn(pfExplorerRows),
				(rows) => rows.length >= 5,
				6000,
				300,
			)
		).value || [];
	// The scratch folder has several README.md files (root, benchmarks/, tests/, land/). Pick the root-level one:
	// its label carries the workspace-folder scope class `scratch-name-dir-icon` (and aria-level=1).
	const row =
		rows.find(
			(x) =>
				x.name === "README.md" &&
				/scratch-name-dir-icon/.test(x.labelClass || ""),
		) ||
		rows.find((x) => x.name === "README.md" && x.ariaLevel === "1") ||
		rows.find(
			(x) =>
				/README\.md/i.test(x.name) &&
				!/benchmarks-name-dir-icon|tests-name-dir-icon|land-name-dir-icon|docs-name-dir-icon/.test(
					x.labelClass || "",
				),
		);
	if (!row)
		return {
			evidence: { rows: rows.map((x) => x.name).slice(0, 20) },
			note: "README.md row not found in Explorer",
			pass: false,
		};
	S.trackedURIs.set(pathToFileURL(readme).href, "README.md");
	await clickAt(row.x, row.y);
	const w = await waitForActiveFile(readme, 6000);
	const st = await editorState();
	const disk = fs.readFileSync(readme, "utf8");
	const viewText = await cdp.evalFn(() =>
		[
			...document.querySelectorAll(
				".editor-group-container .view-lines",
			),
		]
			.map((e) => e.textContent)
			.join("")
			.replace(/\u00a0/g, " ")
			.slice(0, 400),
	);
	const pass =
		w.ok &&
		!!st.uri &&
		basenameOfURI(st.uri).toLowerCase() === "readme.md" &&
		normText(st.text) === normText(disk) &&
		viewText.length > 20;
	return {
		evidence: {
			clicked: row,
			domViewText: viewText.slice(0, 120),
			model: {
				chars: (st.text || "").length,
				lang: st.lang,
				lines: st.lines,
				matchesDisk: normText(st.text) === normText(disk),
				uri: st.uri,
			},
			waited: w,
		},
		pass,
	};
};
