/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Extension/UserDiscovery.mjs: Scenario body for extensions.user-discovery: User extension dir ~/.fiddee/extensions is scanned and its extensions discovered.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Extension/UserDiscovery
 */

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import repl from "../../Connection/ReplInstance.mjs";
import evaluatePrettierExpectation from "../../Prettier/EvaluateExpectation.mjs";

export default async () => {
	const ex = await repl.snap("extensions", 15000);
	if (!ex.ok)
		throw new Error(
			"extensions snapshot failed: " + JSON.stringify(ex.error),
		);
	const userDir = path.join(os.homedir(), ".fiddee", "extensions");
	const listed = (ex.json.scan_paths || []).some((p) =>
		((a, b) => {
			return (
				path.resolve(a).toLowerCase() ===
				path.resolve(b).toLowerCase()
			);
		})(p, userDir),
	);
	const exists = fs.existsSync(userDir);
	const entries = exists
		? fs
				.readdirSync(userDir, { withFileTypes: true })
				.filter((e) => e.isDirectory())
				.map((e) => e.name)
		: [];
	const userScanned = Object.values(ex.json.scanned || {}).filter(
		(x) => !x.isBuiltin,
	);
	const prettierExpectation = evaluatePrettierExpectation();
	const prettierMode = prettierExpectation.mode;
	const scannedPrettier = userScanned.some((x) =>
		/esbenp\.prettier-vscode/i.test(
			String(x?.identifier?.value ?? x?.identifier ?? ""),
		),
	);
	let pass,
		warn = false,
		note;
	if (prettierExpectation.failed) {
		pass = false;
		note = `Prettier extension expectation failed (${prettierExpectation.reason}); mode=${prettierMode}`;
	} else if (prettierMode === "required") {
		pass = listed && exists && scannedPrettier;
		if (!pass)
			note = `real Prettier extension was not discovered in the user scan (present=${prettierExpectation.evidence.present}, selected=${prettierExpectation.evidence.selected?.directoryName ?? "none"})`;
	} else if (entries.length === 0) {
		pass = listed && exists;
		warn = prettierMode === "auto";
		note =
			prettierMode === "absent"
				? "explicit isolated profile: Prettier absence is an explicit skip"
				: "user extensions directory is empty on this machine; scan path presence verified, discovery of installed user extensions and VSIX install flow could not be exercised (ExtensionManagementService.getInstalled() timed out)";
	} else {
		pass = listed && exists && userScanned.length > 0;
	}
	return {
		evidence: {
			directoryEntries: entries.slice(0, 20),
			exists,
			listedInScanPaths: listed,
			prettierExpectation: {
				failed: prettierExpectation.failed,
				mode: prettierMode,
				present: prettierExpectation.evidence.present,
				reason: prettierExpectation.reason,
				selected:
					prettierExpectation.evidence.selected?.directoryName ??
					null,
				skip: prettierExpectation.skip,
			},
			scannedNonBuiltin: userScanned
				.slice(0, 10)
				.map((x) => x.identifier?.value || x.identifier),
			scannedNonBuiltinCount: userScanned.length,
			scannedPrettier,
			userDir,
		},
		note,
		pass,
		warn,
	};
};
