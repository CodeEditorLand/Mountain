/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/LSP/Diagnostics.mjs: Scenario body for lsp.diagnostics: TypeScript and JSON syntax/type errors produce diagnostics.
 *
 * @module Test/App/FunctionalSmoke/Scenario/LSP/Diagnostics
 */

import fs from "node:fs";
import path from "node:path";

import cdp from "../../Connection/CdpState.mjs";
import openFileViaCommand from "../../Helper/Editor/OpenFileViaCommand.mjs";
import poll from "../../Helper/Timing/Poll.mjs";
import S from "../../State/Session.mjs";
import STAMP from "../../Value/Stamp.mjs";

export default async () => {
	const tsFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.ts`);
	const jsonFile = path.join(S.scratchDir, `.land-smoke-${STAMP}.json`);
	fs.writeFileSync(
		tsFile,
		'const smokeValue: number = "not a number";\nexport { smokeValue };\n',
		"utf8",
	);
	S.tempFiles.add(tsFile);
	fs.writeFileSync(jsonFile, '{\n  "a": 1,\n}\n', "utf8");
	S.tempFiles.add(jsonFile);
	const out = {};
	for (const [label, file, expected] of [
		["ts", tsFile, "typescript"],
		["json", jsonFile, "json"],
	]) {
		await openFileViaCommand(file, true);
		const r = await poll(
			async () =>
				cdp.evalFn(() => {
					const s = globalThis.__CEL_SERVICES__;
					const m =
						s.EditorService.activeTextEditorControl?.getModel();
					if (!m) return { noModel: true };
					let markers = [],
						readErr = null;
					try {
						markers = s.Markers.read({ resource: m.uri }).map(
							(x) => ({
								line: x.startLineNumber,
								message: String(x.message || "")
									.replace(/\s+/g, " ")
									.slice(0, 120),
								severity: x.severity,
								source: x.source || null,
							}),
						);
					} catch (e) {
						readErr = String(e.message || e);
					}
					const markerKeys = markers.map(
						(x) =>
							`${x.line}|${x.message}|${x.severity}|${x.source}`,
					);
					return {
						duplicateMarkerCount:
							markerKeys.length - new Set(markerKeys).size,
						lang: m.getLanguageId(),
						lines: m.getLineCount(),
						markers: markers.length,
						readErr,
						sample: markers.slice(0, 6),
						squiggles: document.querySelectorAll(
							".monaco-editor .squiggly-error, .monaco-editor .squiggly-warning, .monaco-editor .squiggly-info",
						).length,
						uniqueMarkerCount: new Set(markerKeys).size,
						uri: String(m.uri),
					};
				}),
			(v) => (v.markers || 0) > 0 || (v.squiggles || 0) > 0,
			8000,
			400,
		);
		const v = r.value || {};
		out[label] = {
			duplicateMarkerCount: v.duplicateMarkerCount ?? 0,
			expectedLang: expected,
			gotDiagnostics: r.ok,
			lang: v.lang,
			markers: v.markers || 0,
			readErr: v.readErr || null,
			sample: v.sample || [],
			squiggles: v.squiggles || 0,
			uniqueMarkerCount: v.uniqueMarkerCount ?? 0,
		};
	}
	return {
		dependsOn: [
			"TypeScript + JSON language services via built-in extensions / Cocoon LSP",
		],
		evidence: out,
		owner: "LSP / built-in extensions",
		pass:
			out.ts.gotDiagnostics &&
			out.json.gotDiagnostics &&
			out.ts.duplicateMarkerCount === 0 &&
			out.json.duplicateMarkerCount === 0,
	};
};
