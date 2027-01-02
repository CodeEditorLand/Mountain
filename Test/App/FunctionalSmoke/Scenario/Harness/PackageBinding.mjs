/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Harness/PackageBinding.mjs: Scenario body for package.binding: Evidence is bound to the packaged executable SHA-256 and attached REPL PID when expectations are supplied.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Harness/PackageBinding
 */

import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";

import S from "../../State/Session.mjs";
import opts from "../../Value/Options.mjs";

export default async () => {
	const candidatePaths = [];
	if (opts.packageDirectory) {
		candidatePaths.push(
			path.join(opts.packageDirectory, "app", "Mountain.exe"),
			path.join(opts.packageDirectory, "Mountain.exe"),
		);
	}
	for (const key of [
		"executablePath",
		"exePath",
		"processPath",
		"exe",
		"executable",
	]) {
		if (typeof S.readyState?.[key] === "string")
			candidatePaths.push(S.readyState[key]);
	}
	const executablePath =
		candidatePaths.find(
			(candidate) => candidate && fs.existsSync(candidate),
		) ??
		candidatePaths[0] ??
		null;
	let executableSHA256 = null;
	let executableHashError = null;
	try {
		if (executablePath && fs.existsSync(executablePath)) {
			executableSHA256 = crypto
				.createHash("sha256")
				.update(fs.readFileSync(executablePath))
				.digest("hex")
				.toUpperCase();
		}
	} catch (error) {
		executableHashError = String(error?.message ?? error);
	}
	const processID = S.replPID ?? null;
	const problems = [];
	if (opts.expectPackageSHA256) {
		if (!executableSHA256) problems.push("executableSHA256Unavailable");
		else if (executableSHA256 !== opts.expectPackageSHA256) {
			problems.push(
				`executableSHA256Mismatch:${executableSHA256}!=${opts.expectPackageSHA256}`,
			);
		}
	}
	if (
		Number.isFinite(opts.expectProcessID) &&
		processID !== opts.expectProcessID
	) {
		problems.push(
			`processIDMismatch:${processID}!=${opts.expectProcessID}`,
		);
	}
	return {
		evidence: {
			adapterKind: "attached-diagnostic",
			executableHashError,
			executablePath,
			executableSHA256,
			expectPackageSHA256: opts.expectPackageSHA256,
			expectProcessID: Number.isFinite(opts.expectProcessID)
				? opts.expectProcessID
				: null,
			launchExecuted: false,
			problems,
			processID,
		},
		owner: "packaged verification harness",
		pass: problems.length === 0,
	};
};
