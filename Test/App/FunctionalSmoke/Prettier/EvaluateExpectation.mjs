/**
 * # Mountain/Test/App/FunctionalSmoke/Prettier/EvaluateExpectation.mjs: Discovers installed Prettier extension versions and evaluates the expectation.
 *
 * @module Test/App/FunctionalSmoke/Prettier/EvaluateExpectation
 */

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

import opts from "../Value/Options.mjs";
import effectivePrettierMode from "./EffectiveMode.mjs";
import PRETTIER_EXTENSION_DIRECTORY_PATTERN from "./ExtensionDirectoryPattern.mjs";

export default () => {
	const mode = effectivePrettierMode();
	const evidence = ((extensionsDirectory) => {
		const result = {
			candidates: [],
			directory: extensionsDirectory ?? null,
			exists: false,
			multipleValid: false,
			present: false,
			selected: null,
			valid: [],
		};
		if (!extensionsDirectory) return result;
		let entries;
		try {
			entries = fs.readdirSync(extensionsDirectory, {
				withFileTypes: true,
			});
			result.exists = true;
		} catch {
			return result;
		}
		for (const entry of entries) {
			if (!entry.isDirectory()) continue;
			const name = entry.name;
			const match = PRETTIER_EXTENSION_DIRECTORY_PATTERN.exec(name);
			if (!match) continue;
			const candidate = {
				directory: path.join(extensionsDirectory, name),
				directoryName: name,
				directoryVersion: match[1] ?? null,
				error: null,
				manifestName: null,
				manifestPublisher: null,
				valid: false,
				version: null,
			};
			try {
				const manifest = JSON.parse(
					fs.readFileSync(
						path.join(candidate.directory, "package.json"),
						"utf8",
					),
				);
				candidate.manifestName = manifest?.name ?? null;
				candidate.manifestPublisher = manifest?.publisher ?? null;
				candidate.version = manifest?.version ?? null;
				candidate.valid =
					candidate.manifestPublisher === "esbenp" &&
					candidate.manifestName === "prettier-vscode" &&
					typeof candidate.version === "string" &&
					candidate.version.length > 0;
				if (!candidate.valid) {
					candidate.error = "manifest is not esbenp.prettier-vscode";
				}
			} catch (error) {
				candidate.error = String(error?.message ?? error);
			}
			result.candidates.push(candidate);
			if (candidate.valid) result.valid.push(candidate);
		}
		result.multipleValid = result.valid.length > 1;
		if (result.valid.length > 0) {
			result.selected = [...result.valid].sort((left, right) =>
				String(right.version ?? "").localeCompare(
					String(left.version ?? ""),
					undefined,
					{
						numeric: true,
					},
				),
			)[0];
			result.present = true;
		}
		return result;
	})(
		(() => {
			return (
				opts.extensionRoot ||
				path.join(os.homedir(), ".fiddee", "extensions")
			);
		})(),
	);
	const present = evidence.present === true;
	if (mode === "required") {
		return {
			evidence,
			expectPrettier: true,
			failed: !present,
			mode,
			reason: present ? null : "missingPrettierExtension",
			skip: false,
		};
	}
	if (mode === "absent") {
		return {
			evidence,
			expectPrettier: false,
			failed: false,
			mode,
			reason: "isolatedProfileExplicitlyAbsent",
			skip: true,
		};
	}
	return {
		evidence,
		expectPrettier: present,
		failed: false,
		mode,
		reason: present ? null : "diagnosticAutoAbsent",
		skip: !present,
	};
};
