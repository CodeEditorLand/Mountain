/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Extension/BuiltinCount.mjs: Scenario body for extensions.builtin-count: Scanned built-in extensions count > 0.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Extension/BuiltinCount
 */

import fs from "node:fs";

import repl from "../../Connection/ReplInstance.mjs";

export default async () => {
	const ex = await repl.snap("extensions", 15000);
	if (!ex.ok)
		throw new Error(
			"extensions snapshot failed: " + JSON.stringify(ex.error),
		);
	const ids = Object.keys(ex.json.scanned || {});
	const builtin = ids.filter((id) => ex.json.scanned[id]?.isBuiltin);
	const missingBuiltinIDs = ["vscode.git", "vscode.npm"].filter(
		(id) => !builtin.includes(id),
	);
	const scan = (ex.json.scan_paths || []).map((p) => ({
		entries: fs.existsSync(p) ? fs.readdirSync(p).slice(0, 20) : [],
		exists: fs.existsSync(p),
		path: p,
	}));
	return {
		dependsOn: [
			"built-in extension directories/resources packaged under the Full package",
			"Mountain extension scan",
		],
		evidence: {
			builtinCount: builtin.length,
			builtinSample: builtin.slice(0, 15),
			count: ex.json.count,
			extensionIcons: (ex.json.extension_icons || []).length,
			missingBuiltinIDs,
			registeredCommandsCount: (ex.json.registered_commands || [])
				.length,
			scanPaths: scan,
			scannedIDs: ids.length,
		},
		owner: "built-in extensions / packaging",
		pass:
			ex.json.count > 0 &&
			builtin.length > 0 &&
			missingBuiltinIDs.length === 0,
	};
};
